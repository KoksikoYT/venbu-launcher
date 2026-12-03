use crate::App;
use crate::i18n::tr;
use eframe::egui;
pub const GOLD:egui::Color32=egui::Color32::from_rgb(255,204,0);
pub const MUTED:egui::Color32=egui::Color32::from_rgb(170,178,191);
pub const GREEN:egui::Color32=egui::Color32::from_rgb(132,207,157);
const SURFACE:egui::Color32=egui::Color32::from_rgb(25,28,34);
const BORDER:egui::Color32=egui::Color32::from_rgb(48,53,62);
pub fn panel(ui:&mut egui::Ui,body:impl FnOnce(&mut egui::Ui)){
 egui::Frame::new().fill(SURFACE).stroke(egui::Stroke::new(1.0_f32,BORDER)).corner_radius(12).inner_margin(10).show(ui,|ui|{ui.set_min_width(ui.available_width());body(ui);});
}
pub fn navigation(app:&mut App,ctx:&egui::Context){
 egui::TopBottomPanel::top("nav").resizable(false).frame(egui::Frame::new().fill(egui::Color32::from_rgb(20,21,24)).inner_margin(8)).show(ctx,|ui|{
  // Reserve the right-hand action first: translated tab names and zoom cannot
  // push PLAY out of the window. The same action is available on every page.
  ui.horizontal(|ui|{
   ui.image((app.logo.id(),egui::vec2(32.,32.)));
   ui.label(egui::RichText::new("VENBU").size(19.).strong().color(GOLD));
   ui.label(egui::RichText::new(concat!("v",env!("CARGO_PKG_VERSION"))).size(10.).color(MUTED));
   ui.with_layout(egui::Layout::right_to_left(egui::Align::Center),|ui|{
    let ready=app.can_play();
    let btn=egui::Button::new(egui::RichText::new(tr("GRAJ")).size(17.).strong().color(if ready{egui::Color32::from_rgb(14,14,12)}else{MUTED})).fill(if ready{GOLD}else{egui::Color32::from_rgb(45,46,49)}).min_size(egui::vec2(104.,36.));
    if ui.add_enabled(ready,btn).on_disabled_hover_text(if app.account.is_none(){tr("Zaloguj się do Microsoft, aby zagrać.")}else{tr("W TOKU")}).clicked(){app.play();}
    let nick=app.account.as_ref().map(|a|a.name.as_str()).unwrap_or(tr("Nie zalogowano"));
    ui.add_sized([108.,30.],egui::Label::new(egui::RichText::new(nick).size(13.).strong().color(if app.account.is_some(){GREEN}else{MUTED})).truncate()).on_hover_text(nick);
    ui.separator();
    let width=((ui.available_width()-4.*ui.spacing().item_spacing.x)/5.).clamp(34.,100.);
    let compact=width<76.;
    ui.with_layout(egui::Layout::left_to_right(egui::Align::Center),|ui|{
     for(i,name)in [tr("Graj"),tr("Mody"),tr("Ustawienia"),tr("Narzędzia"),tr("Aktualizacje")].iter().enumerate(){
      let active=app.tab==i;let amount=ctx.animate_bool(egui::Id::new(("nav-highlight",i)),active);
      let fill=egui::Color32::from_rgb((25.+230.*amount) as u8,(28.+176.*amount) as u8,(34.*(1.-amount)) as u8);
      let label=if compact{["⌂","M","⚙","T","↻"][i]}else{*name};
      let button=egui::Button::new(egui::RichText::new(label).size(13.).strong().color(if active{egui::Color32::from_rgb(14,14,12)}else{egui::Color32::from_rgb(230,232,236)})).fill(fill);
      if ui.add_sized([width,36.],button).on_hover_text(*name).clicked(){app.tab=i;}
     }
    });
   });
  });
 });
}
pub fn subnav(ui:&mut egui::Ui,page:&mut usize,labels:&[&str]){
 ui.horizontal_wrapped(|ui|{for (i,label) in labels.iter().enumerate(){if ui.selectable_label(*page==i,*label).clicked(){*page=i;}}});ui.separator();ui.add_space(4.);
}
pub fn page_range(ui:&mut egui::Ui,page:&mut usize,len:usize,per:usize)->(usize,usize){
 let per=per.max(1);let pages=len.div_ceil(per).max(1);*page=(*page).min(pages-1);
 if pages>1{ui.horizontal(|ui|{if ui.add_enabled(*page>0,egui::Button::new("◀")).clicked(){*page-=1;}ui.label(format!("{} / {}",*page+1,pages));if ui.add_enabled(*page+1<pages,egui::Button::new("▶")).clicked(){*page+=1;}});}
 let first=*page*per;(first,(first+per).min(len))
}
pub fn status(app:&mut App,ctx:&egui::Context){
 egui::TopBottomPanel::bottom("status").frame(egui::Frame::new().fill(SURFACE).inner_margin(10)).show(ctx,|ui|{ui.horizontal(|ui|{
 let busy=app.work.is_some()||app.rx.is_some()||app.mod_scan.is_some()||app.update_check_rx.is_some()||app.catalog_rx.is_some();if busy{ui.spinner();}ui.label(egui::RichText::new(if busy{tr("W TOKU")}else{tr("STATUS")}).size(11.).strong().color(if busy{GOLD}else{MUTED}));
 if let Some((done,total))=app.status.strip_prefix("VENBU_ASSETS ").and_then(|s|s.split_once('/')).and_then(|(a,b)|Some((a.parse::<u64>().ok()?,b.parse::<u64>().ok()?))){if total>0{ui.add(egui::ProgressBar::new((done as f32/total as f32).clamp(0.,1.)).desired_width(200.).show_percentage());ui.label(format!("{done} / {total} · zasoby gry"));}}else{
 let summary=if app.status.is_empty(){tr("Gotowy").to_owned()}else{tr(app.status.lines().next().unwrap_or("")).chars().take(100).collect()};
 ui.label(&summary).on_hover_text(tr(&app.status));
 if !app.status.is_empty()&&ui.small_button(tr("Szczegóły")).clicked(){app.status_open=true;}
 }
 });
 if let Some(error) = &app.settings_error {
     ui.colored_label(GOLD,tr(error));
 }
 });
 if app.status_open{
  let mut open=app.status_open;
  egui::Window::new(tr("Szczegóły operacji")).open(&mut open).default_width(560.).resizable(true).show(ctx,|ui|{
   let text=tr(&app.status);let mut lines=Vec::new();for line in text.lines(){let chars=line.chars().collect::<Vec<_>>();if chars.is_empty(){lines.push(String::new());}else{for part in chars.chunks(74){lines.push(part.iter().collect::<String>());}}}let (first,end)=page_range(ui,&mut app.status_page,lines.len(),12);for line in &lines[first..end]{ui.label(line);}
   if ui.button(tr("Kopiuj tekst")).clicked(){ctx.copy_text(app.status.clone());}
  });
  app.status_open=open;
 }
}
pub fn page_header(ui:&mut egui::Ui,tab:usize){let (title,sub)=match tab{0=>(tr("Graj"),"Minecraft Java Edition"),1=>(tr("Mody"),tr("Biblioteka modów")),2=>(tr("Ustawienia"),tr("Dostosuj launcher do siebie")),3=>(tr("Narzędzia"),tr("Kopie zapasowe i naprawa gry")),_=>(tr("Aktualizacje"),tr("Zarządzaj wersją Venbu"))};ui.horizontal(|ui|{ui.label(egui::RichText::new(title).size(23.).strong());ui.label(egui::RichText::new(sub).size(12.).color(MUTED));});ui.add_space(4.);}
pub fn hero(ui:&mut egui::Ui,logo:&egui::TextureHandle,mc:&str,loader:&str,mapped:bool){
 egui::Frame::new().fill(egui::Color32::from_rgb(34,30,20)).stroke(egui::Stroke::new(1.0_f32,egui::Color32::from_rgb(87,69,20))).corner_radius(14).inner_margin(9).show(ui,|ui|{
 ui.set_min_width(ui.available_width());ui.horizontal(|ui|{ui.image((logo.id(),egui::vec2(48.,48.)));ui.add_space(8.);ui.vertical(|ui|{ui.label(egui::RichText::new("MINECRAFT").size(22.).strong());ui.label(egui::RichText::new(format!("Java Edition  •  {mc}  •  {loader}")).size(14.).color(GOLD));ui.label(egui::RichText::new(tr("Wybierz wersję i zacznij grać.")).size(12.).color(MUTED));});ui.with_layout(egui::Layout::right_to_left(egui::Align::Center),|ui|{ui.vertical(|ui|{ui.label(egui::RichText::new(if mapped{"VENBU CORE"}else{"UNIVERSAL CORE"}).strong().color(if mapped{GREEN}else{GOLD}));ui.label(egui::RichText::new(if mapped{"Adaptacja + metryki FPS"}else{"Diagnostyka JVM · Java 8+"}).size(12.).color(MUTED));});});});
 });
}
pub fn open_folder(path:&std::path::Path)->Result<String,String>{
 std::fs::create_dir_all(path).map_err(|e|e.to_string())?;
 std::process::Command::new("explorer.exe").arg(path).spawn().map_err(|e|e.to_string())?;
 Ok("Otwarto folder.".into())
}

pub fn login_panel(app:&mut App,ctx:&egui::Context){
 let Some(cancel)=app.login_cancel.clone()else{return};
 egui::TopBottomPanel::top("microsoft-sign-in").resizable(false).frame(egui::Frame::new().fill(egui::Color32::from_rgb(34,30,21)).inner_margin(12)).show(ctx,|ui|{
  ui.horizontal_wrapped(|ui|{
   ui.spinner();
   let cancelled=cancel.load(std::sync::atomic::Ordering::Relaxed);
   ui.label(egui::RichText::new(if cancelled{tr("Anulowanie…")}else if app.login_device.is_some(){tr("Kontynuuj logowanie w przeglądarce")}else{tr(&app.status)}).size(17.).strong().color(GOLD));
   if !cancelled{
    if let Some(device)=&app.login_device{
     ui.label(tr("Wklej ten kod na stronie Microsoft."));ui.label(tr("Kod logowania"));
     ui.label(egui::RichText::new(&device.code).monospace().size(19.).strong());
     if ui.button(tr("Kopiuj kod")).clicked(){ctx.copy_text(device.code.clone());}
     if ui.button(tr("Otwórz przeglądarkę")).clicked(){ctx.open_url(egui::OpenUrl::new_tab(device.url.clone()));}
    }
    if ui.button(tr("Anuluj")).clicked(){cancel.store(true,std::sync::atomic::Ordering::Relaxed);app.login_device=None;}
   }
  });
 });
}
