use crate::App;
use eframe::egui;
pub const GOLD:egui::Color32=egui::Color32::from_rgb(226,184,99);
pub const BG:egui::Color32=egui::Color32::from_rgb(16,16,20);
pub const MUTED:egui::Color32=egui::Color32::from_rgb(166,166,177);
pub const GREEN:egui::Color32=egui::Color32::from_rgb(132,207,157);
const SURFACE:egui::Color32=egui::Color32::from_rgb(25,25,30);
const BORDER:egui::Color32=egui::Color32::from_rgb(49,49,56);
pub fn panel(ui:&mut egui::Ui,body:impl FnOnce(&mut egui::Ui)){
 egui::Frame::new().fill(SURFACE).stroke(egui::Stroke::new(1.0_f32,BORDER)).corner_radius(12).inner_margin(10).show(ui,|ui|{ui.set_min_width(ui.available_width());body(ui);});
}
pub fn navigation(app:&mut App,ctx:&egui::Context){
 egui::TopBottomPanel::top("venbu_topbar").frame(egui::Frame::new().fill(SURFACE).inner_margin(12)).show(ctx,|ui|{
  ui.horizontal(|ui|{
   if app.tab==1{
    if ui.button("‹ Powrót").clicked(){app.tab=0;}
    ui.separator();ui.label(egui::RichText::new("VENBU / MODS").size(18.).strong().color(GOLD));
   }else{
    ui.image((app.logo.id(),egui::vec2(32.,32.)));
    ui.label(egui::RichText::new("VENBU").size(22.).strong().color(GOLD));
    ui.separator();
    for(i,name)in ["Start","Mody","Ustawienia","Narzędzia","Aktualizacje"].iter().enumerate(){
     let active=app.tab==i;
     if ui.add(egui::Button::new(egui::RichText::new(*name).strong().color(if active{GOLD}else{MUTED})).fill(if active{egui::Color32::from_rgb(48,40,28)}else{SURFACE})).clicked(){app.tab=i;}
    }
   }
   ui.with_layout(egui::Layout::right_to_left(egui::Align::Center),|ui|{ui.label(egui::RichText::new(concat!("v",env!("CARGO_PKG_VERSION"))).size(12.).color(MUTED));});
  });
 });
}
pub fn field(ui:&mut egui::Ui,name:&str){ui.label(egui::RichText::new(name).size(11.).strong().color(MUTED));}
pub fn subnav(ui:&mut egui::Ui,page:&mut usize,names:&[&str]){
 ui.horizontal(|ui|{for(i,name)in names.iter().enumerate(){if ui.selectable_label(*page==i,*name).clicked(){*page=i;}}});ui.add_space(10.);
}
pub fn status(app:&mut App,ctx:&egui::Context){
 egui::TopBottomPanel::bottom("status").frame(egui::Frame::new().fill(SURFACE).inner_margin(10)).show(ctx,|ui|{ui.horizontal(|ui|{
 let busy=app.work.is_some()||app.rx.is_some();if busy{ui.spinner();}ui.label(egui::RichText::new(if busy{"W TOKU"}else{"STATUS"}).size(11.).strong().color(if busy{GOLD}else{MUTED}));
 let summary=if app.status.is_empty(){"Gotowy".to_owned()}else{app.status.lines().next().unwrap_or("").chars().take(78).collect()};
 ui.label(&summary).on_hover_text(&app.status);
 if !app.status.is_empty()&&ui.small_button("Szczegóły").clicked(){app.status_open=true;}
 });
 if let Some(error) = &app.settings_error {
     ui.colored_label(GOLD, error);
 }
 });
 if app.status_open{
  let mut open=app.status_open;
  egui::Window::new("Szczegóły operacji").open(&mut open).default_width(560.).resizable(true).show(ctx,|ui|{
   let short=app.status.chars().take(900).collect::<String>();ui.label(short);if app.status.chars().count()>900{ui.label("Pełny tekst dostępny po skopiowaniu.");}
   if ui.button("Kopiuj tekst").clicked(){ctx.copy_text(app.status.clone());}
  });
  app.status_open=open;
 }
}
pub fn page_header(ui:&mut egui::Ui,tab:usize){let (title,sub)=match tab{0=>("Start","Minecraft Java Edition"),1=>("Biblioteka modów","Zarządzaj modami bez opuszczania tego widoku"),2=>("Ustawienia","Dostosuj launcher do siebie"),3=>("Narzędzia","Kopie zapasowe i naprawa gry"),_=>("Aktualizacje","Zarządzaj wersją Venbu")};ui.horizontal(|ui|{ui.label(egui::RichText::new(title).size(26.).strong());ui.label(egui::RichText::new(sub).size(12.).color(MUTED));});ui.add_space(8.);}
pub fn hero(ui:&mut egui::Ui,logo:&egui::TextureHandle,mc:&str){
 let (rect,_)=ui.allocate_exact_size(egui::vec2(ui.available_width(),150.),egui::Sense::hover());
 let p=ui.painter_at(rect);
 p.rect_filled(rect,14.,egui::Color32::from_rgb(29,29,35));
 p.rect_filled(egui::Rect::from_min_size(rect.left_top(),egui::vec2(4.,rect.height())),2.,GOLD);
 p.text(rect.left_top()+egui::vec2(23.,23.),egui::Align2::LEFT_TOP,"JAVA EDITION",egui::FontId::proportional(12.),GOLD);
 p.text(rect.left_top()+egui::vec2(22.,44.),egui::Align2::LEFT_TOP,"Minecraft",egui::FontId::proportional(34.),egui::Color32::from_rgb(241,241,245));
 p.text(rect.left_top()+egui::vec2(24.,98.),egui::Align2::LEFT_TOP,format!("{mc}  /  Venbu Core 1.0.0"),egui::FontId::proportional(14.),MUTED);
 let image=egui::Rect::from_center_size(rect.right_center()-egui::vec2(85.,0.),egui::vec2(112.,112.));
 p.image(logo.id(),image,egui::Rect::from_min_max(egui::pos2(0.,0.),egui::pos2(1.,1.)),egui::Color32::WHITE);
}
pub fn open_folder(path:&std::path::Path)->Result<String,String>{
 std::fs::create_dir_all(path).map_err(|e|e.to_string())?;
 std::process::Command::new("explorer.exe").arg(path).spawn().map_err(|e|e.to_string())?;
 Ok("Otwarto folder.".into())
}
