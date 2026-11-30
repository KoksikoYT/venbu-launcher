use crate::App;
use eframe::egui;
pub const GOLD:egui::Color32=egui::Color32::from_rgb(255,204,0);
pub const MUTED:egui::Color32=egui::Color32::from_rgb(164,164,154);
pub const GREEN:egui::Color32=egui::Color32::from_rgb(132,207,157);
const SURFACE:egui::Color32=egui::Color32::from_rgb(24,24,22);
const BORDER:egui::Color32=egui::Color32::from_rgb(46,46,41);
pub fn panel(ui:&mut egui::Ui,body:impl FnOnce(&mut egui::Ui)){
 egui::Frame::new().fill(SURFACE).stroke(egui::Stroke::new(1.0_f32,BORDER)).corner_radius(12).inner_margin(16).show(ui,|ui|{ui.set_min_width(ui.available_width());body(ui);});
}
pub fn navigation(app:&mut App,ctx:&egui::Context){
 egui::SidePanel::left("nav").resizable(false).exact_width(206.).frame(egui::Frame::new().fill(egui::Color32::from_rgb(19,19,17)).inner_margin(14)).show(ctx,|ui|{
 ui.horizontal(|ui|{ui.image((app.logo.id(),egui::vec2(48.,48.)));ui.vertical(|ui|{ui.label(egui::RichText::new("VENBU").size(23.).strong().color(GOLD));ui.label(egui::RichText::new("LAUNCHER").size(10.).color(MUTED));});});
 ui.add_space(24.);ui.label(egui::RichText::new("MENU").size(11.).color(MUTED).strong());
 for(i,name)in ["Graj","Mody","Ustawienia","Narzędzia","Aktualizacje"].iter().enumerate(){ui.add_space(4.);let active=app.tab==i;let b=egui::Button::new(egui::RichText::new(*name).strong().size(15.).color(if active{egui::Color32::from_rgb(14,14,12)}else{egui::Color32::from_rgb(230,229,219)})).fill(if active{GOLD}else{SURFACE});if ui.add_sized([ui.available_width(),44.],b).clicked(){if i==1&&app.tab!=1&&app.mod_scan.is_none(){app.reset_mods();}app.tab=i;}}
 ui.with_layout(egui::Layout::bottom_up(egui::Align::Min),|ui|{ui.label(egui::RichText::new(concat!("v",env!("CARGO_PKG_VERSION")," · testowa")).size(11.).color(MUTED));ui.separator();ui.label(egui::RichText::new(app.account.as_ref().map(|a|a.name.as_str()).unwrap_or("Nie zalogowano")).strong().color(if app.account.is_some(){GREEN}else{MUTED}));ui.label(egui::RichText::new("KONTO").size(10.).color(MUTED));});
 });
}
pub fn status(app:&mut App,ctx:&egui::Context){
 egui::TopBottomPanel::bottom("status").frame(egui::Frame::new().fill(SURFACE).inner_margin(10)).show(ctx,|ui|{ui.horizontal(|ui|{
 let busy=app.work.is_some()||app.rx.is_some();if busy{ui.spinner();}ui.label(egui::RichText::new(if busy{"W TOKU"}else{"STATUS"}).size(11.).strong().color(if busy{GOLD}else{MUTED}));
 let summary=if app.status.is_empty(){"Gotowy".to_owned()}else{app.status.lines().next().unwrap_or("").chars().take(78).collect()};
 ui.label(&summary).on_hover_text(&app.status);
 if !app.status.is_empty()&&ui.small_button("Szczegóły").clicked(){app.status_open=true;}
 });});
 if app.status_open{
  let mut open=app.status_open;
  egui::Window::new("Szczegóły operacji").open(&mut open).default_width(560.).resizable(true).show(ctx,|ui|{
   egui::ScrollArea::vertical().max_height(320.).show(ui,|ui|{ui.label(&app.status);});
   if ui.button("Kopiuj tekst").clicked(){ctx.copy_text(app.status.clone());}
  });
  app.status_open=open;
 }
}
pub fn page_header(ui:&mut egui::Ui,tab:usize){let (title,sub)=match tab{0=>("Graj","Minecraft Java Edition"),1=>("Mody","Biblioteka modów"),2=>("Ustawienia","Dostosuj launcher do siebie"),3=>("Narzędzia","Kopie zapasowe i naprawa gry"),_=>("Aktualizacje","Zarządzaj wersją Venbu")};ui.label(egui::RichText::new(title).size(30.).strong());ui.label(egui::RichText::new(sub).color(MUTED));ui.add_space(16.);}
pub fn hero(ui:&mut egui::Ui,logo:&egui::TextureHandle,mc:&str){
 egui::Frame::new().fill(egui::Color32::from_rgb(32,28,14)).stroke(egui::Stroke::new(1.0_f32,egui::Color32::from_rgb(87,69,20))).corner_radius(14).inner_margin(16).show(ui,|ui|{
 ui.set_min_width(ui.available_width());ui.horizontal(|ui|{ui.image((logo.id(),egui::vec2(88.,88.)));ui.add_space(8.);ui.vertical(|ui|{ui.label(egui::RichText::new("MINECRAFT").size(26.).strong());ui.label(egui::RichText::new(format!("Java Edition  •  {mc}")).size(14.).color(GOLD));ui.label(egui::RichText::new("Wybierz wersję i zacznij grać.").size(12.).color(MUTED));});});
 });
}
pub fn stat(ui:&mut egui::Ui,label:&str,n:usize){panel(ui,|ui|{ui.label(egui::RichText::new(label).size(12.).color(MUTED));ui.label(egui::RichText::new(n.to_string()).size(30.).strong().color(GOLD));});}
pub fn open_folder(path:&std::path::Path)->Result<String,String>{
 std::fs::create_dir_all(path).map_err(|e|e.to_string())?;
 std::process::Command::new("explorer.exe").arg(path).spawn().map_err(|e|e.to_string())?;
 Ok("Otwarto folder.".into())
}
