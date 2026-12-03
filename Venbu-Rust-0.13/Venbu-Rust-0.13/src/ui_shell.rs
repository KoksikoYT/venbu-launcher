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
 egui::TopBottomPanel::top("nav").resizable(false).frame(egui::Frame::new().fill(egui::Color32::from_rgb(19,20,23)).stroke(egui::Stroke::new(1.,BORDER)).inner_margin(10)).show(ctx,|ui|{
  ui.horizontal(|ui|{
   ui.image((app.logo.id(),egui::vec2(38.,38.)));
   ui.label(egui::RichText::new("VENBU").size(23.).strong().color(egui::Color32::WHITE));
   ui.separator();ui.label(egui::RichText::new(concat!("v",env!("CARGO_PKG_VERSION"))).size(12.).color(MUTED));
   ui.with_layout(egui::Layout::right_to_left(egui::Align::Center),|ui|{
    let ready=app.can_play();
    let btn=egui::Button::new(egui::RichText::new(format!("▶  {}",tr("GRAJ"))).size(18.).strong().color(if ready{egui::Color32::from_rgb(14,14,12)}else{MUTED})).fill(if ready{GOLD}else{egui::Color32::from_rgb(45,46,49)}).min_size(egui::vec2(140.,40.));
    if ui.add_enabled(ready,btn).on_disabled_hover_text(if app.account.is_none(){tr("Zaloguj się do Microsoft, aby zagrać.")}else{tr("W TOKU")}).clicked(){app.play();}
    let nick=app.account.as_ref().map(|a|a.name.as_str()).unwrap_or(tr("Nie zalogowano")).to_owned();
    if ui.add_sized([155.,36.],egui::Button::new(egui::RichText::new(&nick).size(14.).strong().color(if app.account.is_some(){GREEN}else{MUTED}))).on_hover_text(tr("Twoje konto")).clicked(){app.tab=0;app.dashboard.page=2;}
   });
  });
 });
}
pub fn sidebar(app:&mut App,ctx:&egui::Context){
 egui::SidePanel::left("venbu-sidebar").resizable(false).exact_width(176.).frame(egui::Frame::new().fill(egui::Color32::from_rgb(19,20,23)).inner_margin(10).stroke(egui::Stroke::new(1.,BORDER))).show(ctx,|ui|{
  ui.add_space(6.);
  for(i,(symbol,name))in [("▶",tr("Graj")),("▦",tr("Mody")),("⚙",tr("Ustawienia")),("◇",tr("Narzędzia")),("↻",tr("Aktualizacje"))].iter().enumerate(){
   let active=app.tab==i;let fill=if active{GOLD}else{egui::Color32::TRANSPARENT};
   let text=if active{egui::Color32::from_rgb(18,18,14)}else{egui::Color32::from_rgb(225,229,234)};
   if ui.add_sized([ui.available_width(),42.],egui::Button::new(egui::RichText::new(format!("{symbol}   {name}")).size(15.).strong().color(text)).fill(fill).stroke(egui::Stroke::NONE)).clicked(){app.tab=i;}
   ui.add_space(3.);
  }
  ui.separator();
  ui.label(egui::RichText::new("MINECRAFT JAVA").size(10.).strong().color(MUTED));
  let name=app.cfg.label(&app.cfg.active());
  ui.add(egui::Label::new(egui::RichText::new(name).size(14.).strong()).truncate());
  if ui.add_sized([ui.available_width(),32.],egui::Button::new(tr("Zmień instancję"))).clicked(){app.tab=0;app.dashboard.page=1;}
  ui.with_layout(egui::Layout::bottom_up(egui::Align::LEFT),|ui|{
   ui.label(egui::RichText::new("VENBU  /  JAVA EDITION").size(10.).color(MUTED));
   let(rect,_)=ui.allocate_exact_size(egui::vec2(ui.available_width(),74.),egui::Sense::hover());
   let p=ui.painter_at(rect);let x=rect.center().x;let y=rect.top();
   p.line_segment([egui::pos2(x-54.,y+6.),egui::pos2(x,y+64.)],egui::Stroke::new(10.,egui::Color32::from_rgb(49,42,19)));
   p.line_segment([egui::pos2(x,y+64.),egui::pos2(x+54.,y+6.)],egui::Stroke::new(10.,egui::Color32::from_rgb(49,42,19)));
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
 let width=ui.available_width();let (rect,_)=ui.allocate_exact_size(egui::vec2(width,120.),egui::Sense::hover());
 let p=ui.painter_at(rect);p.rect_filled(rect,12.,egui::Color32::from_rgb(26,27,31));
 // Original, low-detail block landscape. No external image or screenshot of a GUI.
 let landscape=egui::Rect::from_min_max(egui::pos2(rect.left()+rect.width()*0.57,rect.top()+1.),egui::pos2(rect.right()-1.,rect.bottom()-1.));
 let paint=ui.painter().with_clip_rect(landscape);
 let color=|r,g,b|egui::Color32::from_rgb(r,g,b);
 for i in 0..24{
  let t=i as f32/24.;let c=color((44.+40.*t)as u8,(39.+23.*t)as u8,(50.+5.*t)as u8);
  let y=landscape.top()+landscape.height()*t;
  paint.rect_filled(egui::Rect::from_min_size(egui::pos2(landscape.left(),y),egui::vec2(landscape.width(),landscape.height()/24.+1.)),0.,c);
 }
 let sun=egui::Rect::from_center_size(egui::pos2(landscape.left()+landscape.width()*0.71,landscape.top()+35.),egui::vec2(26.,26.));
 paint.rect_filled(sun,2.,color(239,185,87));
 for layer in 0..3{
  for col in 0..18{
   let step=landscape.width()/18.;let base=landscape.top()+48.+layer as f32*22.;
   let height=((col*7+layer*11)%8)as f32*4.;
   let r=egui::Rect::from_min_max(egui::pos2(landscape.left()+step*col as f32,base-height),egui::pos2(landscape.left()+step*(col+1)as f32+1.,landscape.bottom()));
   paint.rect_filled(r,0.,[color(65,62,69),color(43,54,49),color(29,38,33)][layer]);
  }
 }
 for i in 0..15{
  let x=landscape.left()+landscape.width()*i as f32/15.;
  paint.rect_filled(egui::Rect::from_min_max(egui::pos2(x,landscape.top()),egui::pos2(x+landscape.width()/15.+1.,landscape.bottom())),0.,egui::Color32::from_black_alpha((165.*(1.-i as f32/15.))as u8));
 }
 let image_rect=egui::Rect::from_min_size(rect.left_top()+egui::vec2(17.,19.),egui::vec2(62.,62.));
 p.image(logo.id(),image_rect,egui::Rect::from_min_max(egui::pos2(0.,0.),egui::pos2(1.,1.)),egui::Color32::WHITE);
 let x=rect.left()+94.;
 p.text(egui::pos2(x,rect.top()+14.),egui::Align2::LEFT_TOP,format!("Minecraft {mc}"),egui::FontId::proportional(27.),egui::Color32::WHITE);
 p.text(egui::pos2(x,rect.top()+51.),egui::Align2::LEFT_TOP,format!("Java Edition  ·  {loader}"),egui::FontId::proportional(15.),MUTED);
 p.text(egui::pos2(x,rect.top()+79.),egui::Align2::LEFT_TOP,if mapped{"VENBU CORE  /  Obsługiwana wersja"}else{"UNIVERSAL CORE  /  Diagnostyka JVM"},egui::FontId::proportional(13.),GOLD);
 p.rect_stroke(rect,12.,egui::Stroke::new(1.,BORDER),egui::StrokeKind::Inside);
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
