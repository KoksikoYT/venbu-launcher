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
 merge_all:bool,
 excluded_sources:std::collections::BTreeSet<usize>,
 pub(crate) selection:super::migration::ImportSelection,
 supplement_existing:bool,
 server_page:usize,
 // Cached read-only status. Do not query the filesystem at frame rate.
 stats:Option<(PathBuf,Instant,Stats)>,
 stats_rx:Option<mpsc::Receiver<(PathBuf,Stats)>>,
 activity:Vec<String>,
}
impl State{
 pub(crate) fn mod_count_label(&self,active:&std::path::Path)->String{self.stats.as_ref().filter(|(p,_,_)|p==active).map(|(_,_,s)|s.mods.to_string()).unwrap_or("—".into())}
 pub(crate) fn import_label(&self,mc:&str)->String{let name=self.selected_launcher.map(|l|l.label()).unwrap_or("Import");format!("{name} · {mc}")}
}
struct Stats{mods:usize,report:Option<super::benchmark::Report>}
fn primary(text:&str)->egui::Button<'_>{egui::Button::new(RichText::new(tr(text)).strong().color(Color32::from_rgb(15,15,12))).fill(GOLD).min_size(egui::vec2(144.,34.))}
fn heading(ui:&mut egui::Ui,name:&str,description:&str){
 ui.label(RichText::new(tr(name)).size(20.).strong());ui.label(RichText::new(tr(description)).size(13.).color(MUTED));ui.add_space(7.);
}
fn tab(ui:&mut egui::Ui,selected:bool,label:&str)->egui::Response{
 let accent=super::theme::accent(ui.ctx());let button=egui::Button::new(RichText::new(label).size(14.).strong().color(if selected{super::theme::ink(accent)}else{Color32::from_rgb(224,226,231)})).fill(if selected{accent}else{ui.visuals().widgets.inactive.bg_fill}).stroke(egui::Stroke::new(1.,if selected{accent}else{ui.visuals().widgets.inactive.bg_stroke.color})).min_size(egui::vec2(110.,34.));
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
   self.dashboard.scan=None;self.dashboard.choice=0;self.dashboard.candidate_page=0;self.dashboard.merge_all=false;self.dashboard.excluded_sources.clear();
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
  self.dashboard.selected_launcher=Some(launcher);self.dashboard.result=None;self.dashboard.error=None;self.dashboard.choice=0;self.dashboard.candidate_page=0;self.dashboard.merge_all=false;self.dashboard.excluded_sources.clear();
  let(tx,rx)=mpsc::channel();self.dashboard.scan=Some(rx);let ctx=ctx.clone();
  std::thread::spawn(move||{let result=match source{Some(p)=>discovery::manual(p),None=>Ok(discovery::discover(launcher))};let _=tx.send(result);ctx.request_repaint();});
 }
 pub(crate) fn dashboard(&mut self,ui:&mut egui::Ui,ctx:&egui::Context){
  let loader=if self.cfg.neo{"NeoForge"}else if self.cfg.forge{"Forge"}else if self.cfg.quilt{"Quilt"}else if self.cfg.fabric{"Fabric"}else{"Vanilla"};
  let mapped=super::performance::core_supported(&self.cfg.mc,self.cfg.fabric);
  if self.dashboard.page==0{
   ui_shell::hero(ui,self,loader,mapped);
  }else{
   // Keep the full artwork on the overview; reserve vertical space for working pages.
   ui_shell::panel(ui,|ui|{
    ui.horizontal(|ui|{
     ui.image((self.grass_art.id(),egui::vec2(48.,48.)));
     ui.vertical(|ui|{
      let title=format!("Minecraft {} · {loader}",self.cfg.mc);
      ui.add(egui::Label::new(RichText::new(&title).size(23.).strong()).truncate()).on_hover_text(title);
      let active=self.cfg.active();ui.add(egui::Label::new(RichText::new(self.cfg.label(&active)).size(13.).color(MUTED)).truncate()).on_hover_text(active.display().to_string());
     });
    });
   });
  }
  ui.add_space(8.);
  ui_shell::subnav(ui,&mut self.dashboard.page,&[tr("Przegląd"),tr("Instancje"),tr("Wersje i konto"),tr("Import"),"Serwery"]);
  ui.add_space(6.);
  match self.dashboard.page{
   1=>self.instances_page(ui),
   2=>self.version_account_page(ui,ctx),
   3=>self.import_layout(ui,ctx),
   4=>self.servers_page(ui,ctx),
   _=>self.overview_page(ui,ctx)
  }
 }
 fn servers_page(&mut self,ui:&mut egui::Ui,ctx:&egui::Context){
  ui_shell::panel(ui,|ui|{
   heading(ui,"Server Manager","Ulubione serwery Java i bezpośrednie uruchamianie gry.");
   ui.horizontal_wrapped(|ui|{
    ui.add(egui::TextEdit::singleline(&mut self.server_name).hint_text("Nazwa serwera").desired_width(150.));
    ui.add(egui::TextEdit::singleline(&mut self.server_address).hint_text("Adres lub adres:port").desired_width(240.));
    if ui.add_enabled(self.import_idle()&&self.cfg.servers.len()<128,egui::Button::new("Dodaj serwer")).clicked(){
     let address=self.server_address.trim().to_owned();let name=self.server_name.trim().chars().take(80).collect::<String>();
     match super::servers::parse_address(&address){
      Ok(_) if !self.cfg.servers.iter().any(|s|s.address.eq_ignore_ascii_case(&address))=>{self.cfg.servers.push(super::servers::Server{name:if name.is_empty(){address.clone()}else{name},address,favorite:false});self.server_name.clear();self.server_address.clear();self.save();}
      Ok(_)=>{self.status="Serwer już istnieje na liście.".into();}
      Err(e)=>self.status=e,
     }
    }
   });
   ui.separator();
   let mut rows=self.cfg.servers.iter().cloned().enumerate().collect::<Vec<_>>();rows.sort_by_key(|(_,s)|(!s.favorite,s.name.to_lowercase()));
   let(first,end)=ui_shell::page_range(ui,&mut self.dashboard.server_page,rows.len(),5);
   for (index,server) in rows.into_iter().skip(first).take(end-first){
    ui.horizontal_wrapped(|ui|{
     if ui.button(if server.favorite{"★"}else{"☆"}).clicked(){self.cfg.servers[index].favorite=!server.favorite;self.save();}
     ui.add(egui::Label::new(RichText::new(format!("{} · {}",server.name,server.address)).strong()).truncate()).on_hover_text(&server.address);
    });
    ui.horizontal_wrapped(|ui|{
     if ui.add_enabled(self.import_idle(),egui::Button::new("Sprawdź ping")).clicked(){let address=server.address.clone();self.operation(ctx,"Sprawdzanie statusu serwera…",move||super::servers::ping(&address).map(|s|format!("{address}: {s}")));}
     if ui.add_enabled(self.can_play()&&super::servers::supports_quickplay(&self.cfg.mc),egui::Button::new("Quick Play").fill(GOLD)).clicked(){self.play_server(Some(server.address.clone()));}
     if ui.add_enabled(self.import_idle(),egui::Button::new("Usuń z listy")).clicked(){if index<self.cfg.servers.len()&&self.cfg.servers[index].address==server.address{self.cfg.servers.remove(index);self.save();}}
    });ui.separator();
   }
   ui.label(RichText::new("Quick Play: Minecraft 1.20+; ping jest pomiarem protokołu statusu, nie gwarancją opóźnienia w grze.").size(12.).color(MUTED));
  });
 }
 fn overview_page(&mut self,ui:&mut egui::Ui,ctx:&egui::Context){
  let active=self.cfg.active();
  if self.dashboard.stats_rx.is_none()&&self.dashboard.stats.as_ref().is_none_or(|(p,t,_)|p!=&active||t.elapsed()>=Duration::from_secs(10)){
   let path=active.clone();let(tx,rx)=mpsc::channel();self.dashboard.stats_rx=Some(rx);let ctx=ctx.clone();
   std::thread::spawn(move||{let stats=Stats{mods:super::performance::mod_count(&path),report:super::benchmark::report(&path).ok()};let _=tx.send((path,stats));ctx.request_repaint();});
  }
  ctx.request_repaint_after(Duration::from_secs(10));
  ui_shell::panel(ui,|ui|{
   ui.horizontal_wrapped(|ui|{ui.heading(tr("Szybkie akcje"));ui.separator();ui.label(if self.can_play(){"Gotowy do gry"}else{"Sprawdź konto i stan instancji"});if self.pending_update.is_some(){ui.colored_label(super::theme::accent(ctx),"Dostępna aktualizacja");}});ui.add_space(5.);
   let w=(ui.available_width()-ui.spacing().item_spacing.x*2.)/3.;
   ui.horizontal(|ui|{
    if ui_shell::button(ui,tr("Import z launchera"),6,w,49.,false,self.import_idle()).clicked(){self.dashboard.page=3;}
    if ui_shell::button(ui,tr("Otwórz folder gry"),5,w,49.,false,true).clicked(){self.status=ui_shell::open_folder(&active).unwrap_or_else(|e|e);}
    if ui_shell::button(ui,tr("Sprawdź aktualizacje"),4,w,49.,false,self.update_idle()).clicked(){self.tab=4;self.check_updates(ctx);}
   });
  });
  ui.add_space(12.);
  ui.columns(3,|cols|{
   ui_shell::panel(&mut cols[0],|ui|{
    ui.set_min_height(228.);ui.heading(tr("Wydajność"));ui.separator();
    if let Some(report)=self.dashboard.stats.as_ref().filter(|(p,_,_)|p==&active).and_then(|(_,_,s)|s.report.as_ref()){
     if let Some((fps,p95))=report.current.last(){ui.horizontal(|ui|{ui.label(RichText::new(format!("{fps:.0}")).size(34.).strong().color(super::theme::accent(ctx)));ui.vertical(|ui|{ui.label("FPS · ostatnia próbka");ui.label(RichText::new(format!("p95 {p95:.1} ms")).size(12.).color(MUTED));});});}
     super::performance_chart(ui,"FPS",&report.current,&[],0);
    }else{
     ui.label(RichText::new("— FPS").size(34.).strong().color(MUTED));ui.label("Brak pomiarów z gry.");
    }
    ui.separator();ui.label(if self.cfg.smart_ram{"RAM · dobór automatyczny".to_owned()}else{format!("RAM · {} GB",self.cfg.ram)});
    if ui.button(tr("Centrum wydajności")).clicked(){self.tab=3;self.tools_page=0;}
   });
   ui_shell::panel(&mut cols[1],|ui|{
    ui.set_min_height(228.);ui.heading(tr("Ostatnia aktywność"));ui.separator();
    if self.dashboard.activity.is_empty(){ui.label(RichText::new("Brak zakończonych operacji").color(MUTED));}
    else{for event in self.dashboard.activity.iter().take(4){ui.horizontal(|ui|{
     let (r,_)=ui.allocate_exact_size(egui::vec2(18.,24.),egui::Sense::hover());ui_shell::draw_icon(&ui.painter_at(r),r.center(),7,GOLD,16.);
     ui.add(egui::Label::new(RichText::new(event).size(14.)).truncate()).on_hover_text(event);
    });ui.separator();}}
    if ui.button("Centrum powiadomień").clicked(){self.notifications.open=true;}
   });
   ui_shell::panel(&mut cols[2],|ui|{
    ui.set_min_height(228.);ui.heading(tr("Profil gry"));ui.separator();
    ui.horizontal(|ui|{ui.image((self.grass_art.id(),egui::vec2(48.,48.)));ui.vertical(|ui|{ui.add(egui::Label::new(RichText::new(self.cfg.label(&active)).strong()).truncate()).on_hover_text(active.display().to_string());ui.label(RichText::new(&self.cfg.mc).size(13.).color(MUTED));});});
    ui.label(RichText::new(format!("{} aktywnych plików JAR",self.dashboard.mod_count_label(&active))).color(super::theme::accent(ctx)));
    let w=ui.available_width();
    if ui_shell::button(ui,tr("Zmień instancję"),1,w,38.,false,true).clicked(){self.dashboard.page=1;}
    if ui_shell::button(ui,tr("Wersje i konto"),8,w,38.,false,true).clicked(){self.dashboard.page=2;}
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
   let per=((ui.available_height()-150.).max(68.)/68.).floor() as usize;
   let(first,end)=ui_shell::page_range(ui,&mut self.folder_page,paths.len(),per.clamp(1,5));
   for p in &paths[first..end]{
    let selected=Config::same_folder(p,&active);let exists=p.is_dir();
    egui::Frame::new().fill(if selected{Color32::from_rgb(43,38,22)}else{Color32::from_rgb(23,25,30)}).stroke(egui::Stroke::new(1.,if selected{GOLD}else{Color32::from_rgb(48,51,59)})).corner_radius(8).inner_margin(7).show(ui,|ui|{
     ui.horizontal(|ui|{
      ui.image((self.grass_art.id(),egui::vec2(34.,34.)));let label=self.cfg.label(p);let width=(ui.available_width()-330.).max(90.);
      if ui.add_enabled_ui(idle&&(exists||selected),|ui|ui.add_sized([width,30.],egui::Button::new(RichText::new(label).strong().color(if selected{GOLD}else{Color32::WHITE})).truncate().fill(Color32::TRANSPARENT))).inner.on_hover_text(p.display().to_string()).clicked(){self.cfg.set_active(p.clone());self.reset_mods();self.save();}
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
  if width<980.{self.import_page(ui,ctx);return}
  let gap=ui.spacing().item_spacing.x;let left=(width-gap)*0.66;let right=width-left-gap;
  ui.horizontal_top(|ui|{
   ui.allocate_ui_with_layout(egui::vec2(left,0.),egui::Layout::top_down(egui::Align::Min),|ui|{ui.set_max_width(left);ui.spacing_mut().item_spacing.y=5.;self.import_page(ui,ctx);});
   ui.allocate_ui_with_layout(egui::vec2(right,0.),egui::Layout::top_down(egui::Align::Min),|ui|{
    ui.set_max_width(right);ui.spacing_mut().item_spacing.y=5.;
    ui_shell::panel(ui,|ui|{
     ui.heading(tr("Instancje"));let paths=self.instance_paths();let active=self.cfg.active();
     for p in paths.into_iter().take(3){let selected=Config::same_folder(&p,&active);egui::Frame::new().fill(if selected{Color32::from_rgb(46,39,23)}else{Color32::from_rgb(31,32,35)}).stroke(egui::Stroke::new(1.,if selected{GOLD}else{Color32::from_rgb(54,56,60)})).corner_radius(8).inner_margin(7).show(ui,|ui|{ui.horizontal(|ui|{ui.image((self.grass_art.id(),egui::vec2(36.,36.)));ui.vertical(|ui|{ui.add(egui::Label::new(RichText::new(self.cfg.label(&p)).strong().color(if selected{GOLD}else{Color32::WHITE})).truncate()).on_hover_text(p.display().to_string());ui.label(RichText::new(if selected{"Aktywna"}else if p.is_dir(){"Gotowa"}else{"Brak folderu"}).size(12.).color(if selected{GOLD}else{MUTED}));});});});}
     if ui.button("Zarządzaj instancjami").clicked(){self.dashboard.page=1;}
    });
    ui.add_space(6.);
    ui_shell::panel(ui,|ui|{
     ui.heading(tr("Ostatnia aktywność"));if self.dashboard.activity.is_empty(){short_status(ui,"Brak zakończonych operacji");}else{for event in self.dashboard.activity.iter().take(2){short_status(ui,event);}}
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
   ui.heading(tr("Import z launchera"));ui.label(RichText::new("Przenieś mody, paczki, światy i ustawienia.").size(13.).color(MUTED));
   let idle=self.import_idle()&&self.dashboard.scan.is_none();
   let step=if self.rx.is_some(){3}else if self.dashboard.scan.is_some(){2}else if self.dashboard.result.is_some(){3}else{1};
   let gap=ui.spacing().item_spacing.x;let w=(ui.available_width()-gap*2.)/3.;ui.horizontal(|ui|{for (i,label) in ["Wybierz launcher","Skanowanie","Wynik"].iter().enumerate(){let (rect,_)=ui.allocate_exact_size(egui::vec2(w,32.),egui::Sense::hover());let p=ui.painter_at(rect);p.circle_filled(egui::pos2(rect.left()+15.,rect.center().y),12.,if step==i+1{GOLD}else{Color32::from_rgb(50,52,55)});p.text(egui::pos2(rect.left()+15.,rect.center().y),egui::Align2::CENTER_CENTER,(i+1).to_string(),egui::FontId::proportional(13.),if step==i+1{Color32::BLACK}else{MUTED});p.text(egui::pos2(rect.left()+35.,rect.center().y),egui::Align2::LEFT_CENTER,*label,egui::FontId::proportional(13.),if step==i+1{GOLD}else{MUTED});}});
   ui.add_space(4.);let w=(ui.available_width()-gap*3.)/4.;
   for group in discovery::Launcher::ALL.chunks(4){ui.horizontal(|ui|{for &launcher in group{let selected=self.dashboard.selected_launcher==Some(launcher);let (rect,res)=ui.allocate_exact_size(egui::vec2(w,56.),if idle{egui::Sense::click()}else{egui::Sense::hover()});let p=ui.painter_at(rect);p.rect_filled(rect,9.,if selected{Color32::from_rgb(46,39,23)}else{Color32::from_rgb(31,32,35)});p.rect_stroke(rect,9.,egui::Stroke::new(if selected{1.8}else{1.},if selected{GOLD}else{Color32::from_rgb(57,59,64)}),egui::StrokeKind::Inside);ui_shell::draw_icon(&p,egui::pos2(rect.center().x,rect.top()+17.),if launcher==discovery::Launcher::Custom{5}else{1},if selected{GOLD}else{Color32::WHITE},20.);p.text(egui::pos2(rect.center().x,rect.bottom()-12.),egui::Align2::CENTER_CENTER,tr(launcher.label()),egui::FontId::proportional(13.),if selected{GOLD}else{Color32::WHITE});if res.clicked(){self.scan_launcher(launcher,ctx);}}});}
   ui.add_space(6.);
   if self.dashboard.scan.is_some(){
    ui.horizontal(|ui|{ui.spinner();ui.label(RichText::new("Wyszukiwanie folderów gry…").color(GOLD).strong());});
    ui.label("Sprawdzamy typowe lokalizacje i lokalne dyski. Nie odczytujemy danych kont.");ui.label(RichText::new("Skanowanie w toku · liczba plików nie jest jeszcze znana").size(12.).color(MUTED));
   }else if self.rx.is_some(){ui.horizontal(|ui|{ui.spinner();ui.label("Trwa kopiowanie wybranej instancji…");});}
   else if let Some(error)=&self.dashboard.error{ui.colored_label(GOLD,error);}
   else if self.dashboard.result.is_none(){ui.label(RichText::new("Wybierz launcher. Venbu sam wyszuka jego foldery.").color(MUTED));}
   if let Some(result)=&self.dashboard.result{
    let count=result.candidates.len();let limited=result.limited;let candidates=result.candidates.clone();
    if count==0{ui.colored_label(GOLD,"Nie znaleziono danych tego launchera. Wybierz Własny folder.");}
    else{
     ui.horizontal(|ui|{ui.label(RichText::new(format!("Wykryte instancje: {count}")).strong().color(GREEN));if limited{ui.label(RichText::new("Ograniczony zakres skanowania").size(11.).color(MUTED));}});
     self.dashboard.choice=self.dashboard.choice.min(count-1);
     if count<2{self.dashboard.merge_all=false;self.dashboard.excluded_sources.clear();}else{ui.add_enabled(idle,egui::Checkbox::new(&mut self.dashboard.merge_all,"Połącz wszystkie instancje w jedną")).on_hover_text("Mody, paczki, światy i konfiguracje z wszystkich wykrytych instancji. Wybrana instancja ma priorytet w konfliktach.");}
     let merge=self.dashboard.merge_all&&count>1;
     let choice_name=|i:usize|{let v=&candidates[i];format!("{} · {} JAR · {} paczek",v.source.file_name().unwrap_or_default().to_string_lossy(),v.mods,v.packs)};
     let combo_width=(ui.available_width()-12.).max(80.);
     if merge{ui.horizontal(|ui|{ui.label(RichText::new("Instancja główna").size(12.).color(MUTED));ui.add_enabled_ui(idle,|ui|{ui.menu_button("Wybierz źródła",|ui|{if ui.button("Zaznacz wszystkie").clicked(){self.dashboard.excluded_sources.clear();}egui::ScrollArea::vertical().max_height(240.).show(ui,|ui|{for i in 0..count{let primary=i==self.dashboard.choice;let mut selected=primary||!self.dashboard.excluded_sources.contains(&i);if ui.add_enabled(!primary,egui::Checkbox::new(&mut selected,choice_name(i))).on_hover_text(candidates[i].source.display().to_string()).changed(){if selected{self.dashboard.excluded_sources.remove(&i);}else{self.dashboard.excluded_sources.insert(i);}}}});});});});}
     ui.add_enabled_ui(idle,|ui|{
      egui::ComboBox::from_id_salt("import-candidate").width(combo_width).height(230.).selected_text(choice_name(self.dashboard.choice)).show_ui(ui,|ui|{
       for (i,candidate) in candidates.iter().enumerate(){if ui.selectable_label(self.dashboard.choice==i,choice_name(i)).on_hover_text(candidate.source.display().to_string()).clicked(){self.dashboard.choice=i;}}
      });
     });
     let chosen=candidates[self.dashboard.choice].clone();
     self.dashboard.excluded_sources.remove(&self.dashboard.choice);
     let included=candidates.iter().enumerate().filter(|(i,_)|!self.dashboard.excluded_sources.contains(i)).map(|(_,x)|x).collect::<Vec<_>>();
     let selected_count=included.len();
     ui.separator();
     let source_text=if merge{format!("Scalanie {selected_count}/{count} instancji · przed usunięciem duplikatów")}else{chosen.source.display().to_string()};
     ui.add(egui::Label::new(RichText::new(&source_text).size(12.).color(MUTED)).truncate()).on_hover_text(&source_text);
     let (mods,packs,worlds,settings)=if merge{(included.iter().map(|x|x.mods).sum::<usize>(),included.iter().map(|x|x.packs).sum::<usize>(),included.iter().map(|x|x.worlds).sum::<usize>(),included.iter().any(|x|x.settings))}else{(chosen.mods,chosen.packs,chosen.worlds,chosen.settings)};
     let (rect,_)=ui.allocate_exact_size(egui::vec2(ui.available_width(),45.),egui::Sense::hover());let p=ui.painter_at(rect);
     p.rect_filled(rect,egui::CornerRadius::same(8),Color32::from_rgb(32,33,36));
     let w=rect.width()/4.;
     for(i,(label,value))in [("Mody",mods.to_string()),("Paczki",packs.to_string()),("Światy",worlds.to_string()),("Ustawienia",if settings{"Tak".into()}else{"—".into()})].into_iter().enumerate(){
      let x=rect.left()+w*(i as f32+0.5);if i>0{let a=rect.left()+w*i as f32;p.line_segment([egui::pos2(a,rect.top()+7.),egui::pos2(a,rect.bottom()-7.)],egui::Stroke::new(1.,Color32::from_rgb(60,61,65)));}
      p.text(egui::pos2(x,rect.top()+13.),egui::Align2::CENTER_CENTER,value,egui::FontId::proportional(19.),GOLD);
      p.text(egui::pos2(x,rect.bottom()-10.),egui::Align2::CENTER_CENTER,label,egui::FontId::proportional(12.),MUTED);
     }
     ui.label(RichText::new(format!("Wersja {} · zamknij poprzednią grę.",self.cfg.mc)).size(12.).color(MUTED));
     ui.horizontal_wrapped(|ui|{let mut sources=vec![chosen.source.clone()];if merge{sources.extend(candidates.iter().enumerate().filter(|(i,_)|*i!=self.dashboard.choice&&!self.dashboard.excluded_sources.contains(i)).map(|(_,x)|x.source.clone()));}
      ui.add_enabled_ui(idle,|ui|{ui.menu_button("Zakres i podgląd",|ui|{
       let sel=&mut self.dashboard.selection;ui.checkbox(&mut sel.mods,"Mody");ui.checkbox(&mut sel.packs,"Paczki i shadery");ui.checkbox(&mut sel.worlds,"Światy");ui.checkbox(&mut sel.settings,"Konfiguracje i bindy");ui.checkbox(&mut sel.servers,"Serwery");ui.checkbox(&mut sel.other,"Pozostałe dane");ui.label("Pomiń konkretne pozycje (jedna na linię, kategoria/nazwa)");ui.add(egui::TextEdit::multiline(&mut sel.exclusions).desired_rows(3).desired_width(230.).hint_text("mods/example.jar\nresourcepacks/Pack.zip\nsaves/World"));ui.checkbox(&mut self.dashboard.supplement_existing,"Uzupełnij aktywną instancję (bez nadpisywania)");
       if ui.add_enabled(sel.any(),egui::Button::new("Analizuj konflikty przed importem")).clicked(){self.preview_import(sources.clone(),ctx);ui.close_menu();}
      });});
      let label=if self.dashboard.supplement_existing{"Uzupełnij instancję"}else if merge{"Scal i importuj"}else{tr("Importuj do Venbu")};if ui_shell::button(ui,label,6,225.,42.,true,idle&&self.dashboard.selection.any()&&(!merge||selected_count>=2)).clicked(){if self.dashboard.supplement_existing{self.supplement_import(sources,ctx);}else if merge{self.begin_merge_import(sources,ctx);}else{self.begin_import(chosen.source,ctx);}}if ui.button("Zmień wersję").clicked(){self.dashboard.page=2;}});
    }
   }
  });
 }
}


#[cfg(test)]mod gui_tests{
 use super::*;
 #[test]fn render_every_main_page_at_supported_layout_sizes(){
  let dir=tempfile::tempdir().unwrap();
  let instance=dir.path().join("test-game");std::fs::create_dir_all(instance.join("mods")).unwrap();
  let ctx=egui::Context::default();super::super::configure_theme(&ctx,0);
  let mut cfg=Config::default();cfg.language=super::super::i18n::Language::Pl;cfg.instance=instance.clone();cfg.onboarding_done=true;
  let mut app=super::super::create_app(&ctx,cfg,vec![],String::new(),None,None);
  app.folder_cache=Some((Instant::now(),vec![instance.clone(),dir.path().join("very-long-example-import-folder-name")]));
  app.dashboard.result=Some(discovery::Discovery{candidates:vec![discovery::Candidate{source:instance.clone(),mods:12,packs:2,worlds:1,settings:true},discovery::Candidate{source:dir.path().join("very-long-example-import-folder-name"),mods:2,packs:0,worlds:0,settings:false}],limited:false});
  app.dashboard.selected_launcher=Some(discovery::Launcher::Ogulniega);
  app.dashboard.stats=Some((instance.clone(),Instant::now(),Stats{mods:84,report:None}));
  app.mod_context=Some(instance.clone());app.mod_cache=Some((instance,Instant::now(),std::sync::Arc::new(vec![])));
  for(width,height)in [(1480.,900.),(1580.,960.),(1920.,1080.)]{
   for(tab,sub,merge)in [(0,0,false),(0,1,false),(0,2,false),(0,3,false),(0,3,true),(0,4,false),(1,0,false),(2,0,false),(2,1,false),(2,2,false),(3,0,false),(3,1,false),(3,2,false),(4,0,false)]{
    app.tab=tab;app.dashboard.page=sub;app.settings_page=sub;app.tools_page=sub;app.dashboard.merge_all=merge;
    let input=egui::RawInput{screen_rect:Some(egui::Rect::from_min_size(egui::Pos2::ZERO,egui::vec2(width,height))),..Default::default()};
    let output=ctx.run(input,|ctx|{
     super::super::i18n::set(app.cfg.language);
     ui_shell::navigation(&mut app,ctx);ui_shell::status(&mut app,ctx);ui_shell::sidebar(&mut app,ctx);
     egui::CentralPanel::default().frame(egui::Frame::new().inner_margin(18)).show(ctx,|ui|{
      let limit=ui.max_rect();
      app.render_page(ui,ctx,false,Duration::from_secs(1));
      let used=ui.min_rect();
      assert!(used.right()<=limit.right()+3.,"tab {tab} / {sub}: horizontal overflow at {width}x{height}: {:?} vs {:?}",used,limit);
      assert!(used.bottom()<=limit.bottom()+3.,"tab {tab} / {sub}: vertical overflow at {width}x{height}: {:?} vs {:?}",used,limit);
     });
    });
    assert!(!output.shapes.is_empty(),"tab {tab}/{sub}");
    assert!(ctx.style().visuals.dark_mode);
   }
  }
 }
}
