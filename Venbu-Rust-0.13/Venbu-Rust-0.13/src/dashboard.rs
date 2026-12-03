//! Dashboard, instance management and guided launcher import.
use super::{App,Config,base,egui,tr,ui_shell,import_discovery as discovery};
use std::{path::PathBuf,sync::mpsc,time::{Duration,Instant}};
use ui_shell::{GOLD,GREEN,MUTED};
use egui::{Color32,RichText};
#[derive(Default)]
pub struct State{
 pub page:usize,
 selected_launcher:Option<discovery::Launcher>,
 scan:Option<mpsc::Receiver<Result<discovery::Discovery,String>>>,
 result:Option<discovery::Discovery>,
 error:Option<String>,
 choice:usize,
 candidate_page:usize,
 // Cached read-only status. Do not query the filesystem at frame rate.
 stats:Option<(PathBuf,Instant,Stats)>,
 stats_rx:Option<mpsc::Receiver<(PathBuf,Stats)>>,
 activity:Vec<String>,
}
impl State{
 pub(crate) fn import_label(&self,mc:&str)->String{let name=self.selected_launcher.map(|l|l.label()).unwrap_or("Import");format!("{name} · {mc}")}
}
struct Stats{mods:usize,report:Option<super::benchmark::Report>}
fn primary(text:&str)->egui::Button<'_>{egui::Button::new(RichText::new(tr(text)).strong().color(Color32::from_rgb(15,15,12))).fill(GOLD).min_size(egui::vec2(144.,34.))}
fn heading(ui:&mut egui::Ui,name:&str,description:&str){
 ui.label(RichText::new(tr(name)).size(20.).strong());ui.label(RichText::new(tr(description)).size(13.).color(MUTED));ui.add_space(7.);
}
fn tab(ui:&mut egui::Ui,selected:bool,label:&str)->egui::Response{
 let button=egui::Button::new(RichText::new(label).size(14.).strong().color(if selected{GOLD}else{Color32::from_rgb(224,226,231)})).fill(if selected{Color32::from_rgb(48,40,18)}else{Color32::from_rgb(28,30,35)}).stroke(egui::Stroke::new(1.,if selected{GOLD}else{Color32::from_rgb(51,53,59)})).min_size(egui::vec2(110.,34.));
 ui.add(button)
}
fn short_status(ui:&mut egui::Ui,value:&str){
 let line=value.lines().next().unwrap_or("");
 ui.add(egui::Label::new(RichText::new(line).size(13.).color(MUTED)).truncate()).on_hover_text(value);
}
impl App{
 pub(crate) fn poll_discovery(&mut self,ctx:&egui::Context){
  let ready=self.dashboard.scan.as_ref().and_then(|rx|match rx.try_recv(){
   Ok(r)=>Some(r),Err(mpsc::TryRecvError::Disconnected)=>Some(Err("Przerwano wyszukiwanie folderów.".into())),Err(_)=>None});
  if let Some(result)=ready{
   self.dashboard.scan=None;self.dashboard.choice=0;self.dashboard.candidate_page=0;
   match result{Ok(result)=>{self.dashboard.result=Some(result);self.dashboard.error=None;},Err(e)=>{self.dashboard.error=Some(e);self.dashboard.result=None;}}
  }
  if self.dashboard.scan.is_some(){ctx.request_repaint_after(Duration::from_millis(150));}
  let finished=self.dashboard.stats_rx.as_ref().and_then(|rx|match rx.try_recv(){Ok(r)=>Some(Some(r)),Err(mpsc::TryRecvError::Disconnected)=>Some(None),Err(_)=>None});
  if let Some(result)=finished{self.dashboard.stats_rx=None;if let Some((path,stats))=result{self.dashboard.stats=Some((path,Instant::now(),stats));}}
  if self.dashboard.stats_rx.is_some(){ctx.request_repaint_after(Duration::from_millis(250));}
  if self.work.is_none()&&self.rx.is_none()&&!self.status.is_empty(){
   let line=self.status.lines().next().unwrap_or("").chars().take(180).collect::<String>();
   if self.dashboard.activity.first()!=Some(&line){self.dashboard.activity.retain(|s|s!=&line);self.dashboard.activity.insert(0,line);self.dashboard.activity.truncate(6);}
  }
 }
 fn scan_launcher(&mut self,launcher:discovery::Launcher,ctx:&egui::Context){
  if self.dashboard.scan.is_some()||!self.import_idle(){return}
  let source=if launcher==discovery::Launcher::Custom{match rfd::FileDialog::new().set_title("Wybierz folder danych gry").pick_folder(){Some(p)=>Some(p),None=>return}}else{None};
  self.dashboard.selected_launcher=Some(launcher);self.dashboard.result=None;self.dashboard.error=None;self.dashboard.choice=0;self.dashboard.candidate_page=0;
  let(tx,rx)=mpsc::channel();self.dashboard.scan=Some(rx);let ctx=ctx.clone();
  std::thread::spawn(move||{let result=match source{Some(p)=>discovery::manual(p),None=>Ok(discovery::discover(launcher))};let _=tx.send(result);ctx.request_repaint();});
 }
 pub(crate) fn dashboard(&mut self,ui:&mut egui::Ui,ctx:&egui::Context){
  let loader=if self.cfg.neo{"NeoForge"}else if self.cfg.forge{"Forge"}else if self.cfg.quilt{"Quilt"}else if self.cfg.fabric{"Fabric"}else{"Vanilla"};
  let mapped=super::performance::core_supported(&self.cfg.mc,self.cfg.fabric);
  ui_shell::hero(ui,&self.logo,&self.cfg.mc,loader,mapped);
  ui.add_space(8.);
  ui.horizontal_wrapped(|ui|{
   for (i,label) in ["Przegląd","Instancje","Wersje i konto","Import"].iter().enumerate(){if tab(ui,self.dashboard.page==i,tr(label)).clicked(){self.dashboard.page=i;}}
  });
  ui.add_space(6.);
  match self.dashboard.page{
   1=>self.instances_page(ui),
   2=>self.version_account_page(ui,ctx),
   3=>self.import_layout(ui,ctx),
   _=>self.overview_page(ui,ctx)
  }
 }
 fn overview_page(&mut self,ui:&mut egui::Ui,ctx:&egui::Context){
  let active=self.cfg.active();
  if self.dashboard.stats_rx.is_none()&&self.dashboard.stats.as_ref().is_none_or(|(p,t,_)|p!=&active||t.elapsed()>=Duration::from_secs(10)){
   let path=active.clone();let(tx,rx)=mpsc::channel();self.dashboard.stats_rx=Some(rx);let ctx=ctx.clone();
   std::thread::spawn(move||{let stats=Stats{mods:super::performance::mod_count(&path),report:super::benchmark::report(&path).ok()};let _=tx.send((path,stats));ctx.request_repaint();});
  }
  ctx.request_repaint_after(Duration::from_secs(10));
  ui_shell::panel(ui,|ui|{
   heading(ui,"Szybkie akcje","Wszystko, czego potrzebujesz przed uruchomieniem Minecrafta.");
   ui.columns(3,|cols|{
    let w=cols[0].available_width();if cols[0].add_sized([w,40.],primary("Import z launchera")).clicked(){self.dashboard.page=3;}
    let w=cols[1].available_width();if cols[1].add_sized([w,40.],egui::Button::new(tr("Otwórz folder gry"))).clicked(){self.status=ui_shell::open_folder(&active).unwrap_or_else(|e|e);}
    let w=cols[2].available_width();if cols[2].add_sized([w,40.],egui::Button::new(tr("Sprawdź aktualizacje"))).clicked(){self.tab=4;self.check_updates(ctx);}
   });
  });
  ui.add_space(8.);
  ui.columns(2,|cols|{
   ui_shell::panel(&mut cols[0],|ui|{
    heading(ui,"Wydajność","Ostatnie rzeczywiste pomiary z wybranej instancji.");
    if let Some(report)=self.dashboard.stats.as_ref().filter(|(p,_,_)|p==&active).and_then(|(_,_,s)|s.report.as_ref()){
     if let Some((fps,p95))=report.current.last(){ui.horizontal(|ui|{ui.label(RichText::new(format!("{fps:.0}")).size(34.).strong().color(GOLD));ui.vertical(|ui|{ui.label("FPS · ostatnia próbka");ui.label(RichText::new(format!("p95 {p95:.1} ms")).size(12.).color(MUTED));});});}
     super::performance_chart(ui,"FPS",&report.current,&[],0);
    }else{
     ui.label(RichText::new("— FPS").size(30.).strong().color(MUTED));
     ui.label("Brak pomiarów. Zagraj w Minecraft z obsługiwanym Venbu Core.");
    }
    ui.separator();
    ui.label(if self.cfg.smart_ram{"RAM · dobór automatyczny".to_owned()}else{format!("RAM · {} GB",self.cfg.ram)});
    if ui.button("Centrum wydajności").clicked(){self.tab=3;self.tools_page=0;}
   });
   ui_shell::panel(&mut cols[1],|ui|{
    heading(ui,"Profil gry","Aktualnie wybrana instancja.");
    ui.add(egui::Label::new(RichText::new(self.cfg.label(&active)).size(20.).strong()).truncate()).on_hover_text(active.display().to_string());
    let mods=self.dashboard.stats.as_ref().filter(|(p,_,_)|p==&active).map(|(_,_,s)|s.mods.to_string()).unwrap_or("—".into());
    ui.label(format!("{} · {} aktywnych plików JAR",self.cfg.mc,mods));
    ui.label(if self.cfg.fabric||self.cfg.quilt||self.cfg.forge||self.cfg.neo{"FPS Pack · weryfikacja przy starcie"}else{"Vanilla · bez paczki FPS"});
    ui.label(if self.cfg.auto_prepare_updates{"Auto Update · przygotowanie włączone"}else{"Auto Update · ręczna instalacja"});
    ui.horizontal_wrapped(|ui|{if ui.button("Zmień instancję").clicked(){self.dashboard.page=1;}if ui.button("Wersje i konto").clicked(){self.dashboard.page=2;}});
    ui.separator();ui.label(RichText::new("Ostatnia aktywność").strong());if self.dashboard.activity.is_empty(){short_status(ui,"Brak zakończonych operacji");}else{for event in self.dashboard.activity.iter().take(3){short_status(ui,event);}}
    if ui.button("Szczegóły").clicked(){self.status_open=true;}
   });
  });
 }
 fn instance_paths(&mut self)->Vec<PathBuf>{
  if self.folder_cache.as_ref().is_none_or(|(t,_)|t.elapsed()>=Duration::from_secs(3)){self.folder_cache=Some((Instant::now(),self.cfg.remembered()));}
  let mut paths=self.folder_cache.as_ref().map(|(_,p)|p.clone()).unwrap_or_default();
  let active=Config::folder_key(&self.cfg.active());paths.retain(|p|!Config::same_folder(p,&active));paths.insert(0,active);paths
 }
 fn instances_page(&mut self,ui:&mut egui::Ui){
  let active=self.cfg.active();let paths=self.instance_paths();let idle=self.import_idle();
  ui_shell::panel(ui,|ui|{
   ui.horizontal(|ui|{ui.heading(tr("Instancje gry"));ui.with_layout(egui::Layout::right_to_left(egui::Align::Center),|ui|{
    if ui.add_enabled(idle,primary("+ Nowa instancja")).clicked(){
     let result=(||->std::io::Result<PathBuf>{let root=base().join("instances");std::fs::create_dir_all(&root)?;if !super::mod_library::plain(&root).is_ok_and(|m|m.is_dir()){return Err(std::io::Error::other("Nieprawidłowy folder instancji"))}let dir=tempfile::Builder::new().prefix("custom-").tempdir_in(root)?;Ok(dir.keep())})();
     match result{Ok(p)=>{self.cfg.set_active(p.clone());let _=self.cfg.rename_folder(&p,"Nowa instancja");self.reset_mods();self.save();self.folder_edit=Some((p,"Nowa instancja".into()));self.status="Utworzono niezależną instancję.".into();},Err(e)=>self.status=format!("Tworzenie instancji: {e}")}
    }
   });});
   ui.label(RichText::new("Wybierz instancję lub zarządzaj jej nazwą i folderem. Usuwanie z listy nie usuwa plików.").color(MUTED).size(13.));
   ui.horizontal_wrapped(|ui|{
    if ui.add_enabled(idle,egui::Button::new(tr("Import z launchera"))).clicked(){self.dashboard.page=3;}
    if ui.add_enabled(idle,egui::Button::new(tr("Domyślna dla wersji"))).clicked(){self.cfg.select_default();self.reset_mods();self.save();}
    if ui.add_enabled(idle,egui::Button::new(tr("Dodaj istniejący folder"))).clicked(){if let Some(p)=rfd::FileDialog::new().pick_folder(){self.cfg.set_active(p);self.reset_mods();self.save();}}
   });
   let per=((ui.available_height()-105.).max(60.)/48.).floor() as usize;
   let(first,end)=ui_shell::page_range(ui,&mut self.folder_page,paths.len(),per.clamp(1,5));
   for p in &paths[first..end]{
    let selected=Config::same_folder(p,&active);let exists=p.is_dir();
    egui::Frame::new().fill(if selected{Color32::from_rgb(43,38,22)}else{Color32::from_rgb(23,25,30)}).stroke(egui::Stroke::new(1.,if selected{GOLD}else{Color32::from_rgb(48,51,59)})).corner_radius(8).inner_margin(7).show(ui,|ui|{
     ui.horizontal(|ui|{
      let label=self.cfg.label(p);let width=(ui.available_width()-255.).max(90.);
      if ui.add_enabled_ui(idle&&(exists||selected),|ui|ui.add_sized([width,30.],egui::Button::new(RichText::new(label).strong().color(if selected{GOLD}else{Color32::WHITE})).fill(Color32::TRANSPARENT))).inner.on_hover_text(p.display().to_string()).clicked(){self.cfg.set_active(p.clone());self.reset_mods();self.save();}
      ui.label(RichText::new(if selected{"AKTYWNA"}else if exists{"GOTOWA"}else{"BRAK FOLDERU"}).size(10.).strong().color(if selected{GOLD}else if exists{GREEN}else{MUTED}));
      if ui.add_enabled(idle,egui::Button::new(tr("Nazwa")).small()).clicked(){self.folder_edit=Some((p.clone(),self.cfg.label(p)));self.folder_remove=None;}
      if ui.add_enabled(exists,egui::Button::new(tr("Folder")).small()).clicked(){self.status=ui_shell::open_folder(p).unwrap_or_else(|e|e);}
      if ui.add_enabled(idle,egui::Button::new(tr("Usuń")).small()).clicked(){self.folder_remove=Some(p.clone());self.folder_edit=None;}
     });
    });
   }
   if let Some((p,mut name))=self.folder_edit.take(){
    ui.horizontal(|ui|{ui.label("Nazwa");ui.add(egui::TextEdit::singleline(&mut name).desired_width(200.).char_limit(80));let mut keep=true;if ui.button("Zapisz").clicked(){match self.cfg.rename_folder(&p,&name){Ok(())=>{self.folder_cache=None;self.save();keep=false;},Err(e)=>self.status=e}}if ui.button("Anuluj").clicked(){keep=false;}if keep{self.folder_edit=Some((p,name));}});
   }
   if let Some(p)=self.folder_remove.clone(){ui.horizontal_wrapped(|ui|{ui.label(format!("Usunąć wpis {}? Pliki pozostaną na dysku.",self.cfg.label(&p)));if ui.button("Potwierdź").clicked(){self.cfg.forget_folder(&p);self.reset_mods();self.folder_remove=None;self.save();}if ui.button("Anuluj").clicked(){self.folder_remove=None;}});}
  });
 }
 fn import_layout(&mut self,ui:&mut egui::Ui,ctx:&egui::Context){
  let width=ui.available_width();
  if width<850.{self.import_page(ui,ctx);return}
  let left=(width-12.)*0.68;let right=width-left-12.;
  ui.horizontal_top(|ui|{
   ui.allocate_ui_with_layout(egui::vec2(left,0.),egui::Layout::top_down(egui::Align::Min),|ui|{ui.set_max_width(left);self.import_page(ui,ctx);});
   ui.add_space(3.);
   ui.allocate_ui_with_layout(egui::vec2(right,0.),egui::Layout::top_down(egui::Align::Min),|ui|{
    ui.set_max_width(right);
    ui_shell::panel(ui,|ui|{
     ui.heading(tr("Instancje"));let paths=self.instance_paths();let active=self.cfg.active();
     for p in paths.into_iter().take(3){let selected=Config::same_folder(&p,&active);ui.add(egui::Label::new(RichText::new(self.cfg.label(&p)).strong().color(if selected{GOLD}else{Color32::WHITE})).truncate()).on_hover_text(p.display().to_string());ui.label(RichText::new(if selected{"Aktywna"}else if p.is_dir(){"Gotowa"}else{"Brak folderu"}).size(12.).color(if selected{GOLD}else{MUTED}));ui.separator();}
     if ui.button("Zarządzaj instancjami").clicked(){self.dashboard.page=1;}
    });
    ui.add_space(6.);
    ui_shell::panel(ui,|ui|{
     ui.heading(tr("Ostatnia aktywność"));if self.dashboard.activity.is_empty(){short_status(ui,"Brak zakończonych operacji");}else{for event in self.dashboard.activity.iter().take(3){short_status(ui,event);}}
     if ui.button("Szczegóły").clicked(){self.status_open=true;}
    });
    ui.add_space(6.);
    ui_shell::panel(ui,|ui|{
     ui.heading(tr("Profil gracza"));let nick=self.account.as_ref().map(|a|a.name.as_str()).unwrap_or("Nie zalogowano");
     ui.add(egui::Label::new(RichText::new(nick).strong().color(if self.account.is_some(){GREEN}else{MUTED})).truncate());
     if ui.button("Zarządzaj kontem").clicked(){self.dashboard.page=2;}
    });
   });
  });
 }
 fn import_page(&mut self,ui:&mut egui::Ui,ctx:&egui::Context){
  ui_shell::panel(ui,|ui|{
   heading(ui,"Import z launchera","1. Wybierz launcher  ·  2. Wyszukaj dane  ·  3. Zatwierdź import");
   let idle=self.import_idle()&&self.dashboard.scan.is_none();
   ui.horizontal_wrapped(|ui|{
    for launcher in discovery::Launcher::ALL{let selected=self.dashboard.selected_launcher==Some(launcher);if ui.add_enabled_ui(idle,|ui|tab(ui,selected,tr(launcher.label()))).inner.clicked(){self.scan_launcher(launcher,ctx);}}
   });
   ui.add_space(6.);
   if self.dashboard.scan.is_some(){
    ui.horizontal(|ui|{ui.spinner();ui.label(RichText::new("Wyszukiwanie folderów gry…").color(GOLD).strong());});
    ui.label("Sprawdzamy typowe lokalizacje i lokalne dyski. Nie odczytujemy danych kont.");
   }else if self.rx.is_some(){ui.horizontal(|ui|{ui.spinner();ui.label("Trwa kopiowanie wybranej instancji…");});}
   else if let Some(error)=&self.dashboard.error{ui.colored_label(GOLD,error);}
   else if self.dashboard.result.is_none(){ui.label(RichText::new("Wybierz launcher. Venbu sam wyszuka jego foldery.").color(MUTED));}
   if let Some(result)=&self.dashboard.result{
    let count=result.candidates.len();let limited=result.limited;let candidates=result.candidates.clone();
    if count==0{ui.colored_label(GOLD,"Nie znaleziono danych tego launchera. Wybierz Własny folder.");}
    else{
     ui.horizontal(|ui|{ui.label(RichText::new(format!("Wykryte instancje: {count}")).strong().color(GREEN));if limited{ui.label(RichText::new("Ograniczony zakres skanowania").size(11.).color(MUTED));}});
     let(first,end)=ui_shell::page_range(ui,&mut self.dashboard.candidate_page,count,2);
     self.dashboard.choice=self.dashboard.choice.min(count-1);
     for i in first..end{
      let candidate=&candidates[i];let selected=self.dashboard.choice==i;let name=candidate.source.file_name().unwrap_or_default().to_string_lossy();
      ui.horizontal(|ui|{if ui.add_enabled(idle,egui::Button::new(if selected{"●"}else{"○"}).fill(if selected{Color32::from_rgb(71,61,22)}else{Color32::from_rgb(30,33,38)})).clicked(){self.dashboard.choice=i;}if ui.add(egui::Label::new(RichText::new(format!("{name} · {} JAR · {} paczek · {} światów",candidate.mods,candidate.packs,candidate.worlds)).color(if selected{GOLD}else{Color32::WHITE})).truncate().sense(egui::Sense::click())).on_hover_text(candidate.source.display().to_string()).clicked()&&idle{self.dashboard.choice=i;}});
     }
     let chosen=candidates[self.dashboard.choice].clone();
     ui.separator();
     ui.add(egui::Label::new(RichText::new(chosen.source.display().to_string()).size(12.).color(MUTED)).truncate()).on_hover_text(chosen.source.display().to_string());
     ui.columns(4,|cols|{for (col,(label,value)) in cols.iter_mut().zip([("Mody",chosen.mods.to_string()),("Paczki",chosen.packs.to_string()),("Światy",chosen.worlds.to_string()),("Ustawienia",if chosen.settings{"Tak".into()}else{"—".into()})]){col.label(RichText::new(value).size(22.).strong().color(GOLD));col.label(RichText::new(label).size(12.).color(MUTED));}});
     ui.label(RichText::new(format!("Podgląd plików · docelowa wersja {} · zamknij poprzednią grę przed importem.",self.cfg.mc)).size(12.).color(MUTED));
     ui.horizontal_wrapped(|ui|{if ui.add_enabled(idle,primary("Importuj do Venbu")).clicked(){self.begin_import(chosen.source,ctx);}if ui.button("Zmień wersję").clicked(){self.dashboard.page=2;}});
    }
   }
  });
 }
}

#[cfg(test)]mod gui_tests{
 use super::*;
 #[test]fn render_dashboard_and_import_pages_at_supported_layout_sizes(){
  let dir=tempfile::tempdir().unwrap();
  let instance=dir.path().join("test-game");std::fs::create_dir_all(instance.join("mods")).unwrap();
  let ctx=egui::Context::default();super::super::configure_theme(&ctx);
  let mut cfg=Config::default();cfg.language=super::super::i18n::Language::Pl;cfg.instance=instance.clone();cfg.onboarding_done=true;
  let mut app=super::super::create_app(&ctx,cfg,vec![],String::new(),None,None);
  app.dashboard.result=Some(discovery::Discovery{candidates:vec![discovery::Candidate{source:instance.clone(),mods:12,packs:2,worlds:1,settings:true},discovery::Candidate{source:dir.path().join("very-long-example-import-folder-name"),mods:2,packs:0,worlds:0,settings:false}],limited:false});
  app.dashboard.selected_launcher=Some(discovery::Launcher::Ogulniega);
  for(width,height)in [(1280.,800.),(1440.,900.)]{
   for page in 0..4{
    app.dashboard.page=page;
    let input=egui::RawInput{screen_rect:Some(egui::Rect::from_min_size(egui::Pos2::ZERO,egui::vec2(width,height))),..Default::default()};
    let output=ctx.run(input,|ctx|{
     super::super::i18n::set(app.cfg.language);
     ui_shell::navigation(&mut app,ctx);ui_shell::status(&mut app,ctx);ui_shell::sidebar(&mut app,ctx);
     egui::CentralPanel::default().show(ctx,|ui|{app.dashboard(ui,ctx);});
    });
    assert!(!output.shapes.is_empty(),"page {page}");
    assert!(ctx.style().visuals.dark_mode);
   }
  }
 }
}
