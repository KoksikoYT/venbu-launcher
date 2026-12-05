use crate::App;
use crate::i18n::tr;
use eframe::egui;
pub const GOLD:egui::Color32=egui::Color32::from_rgb(255,195,22);
pub const MUTED:egui::Color32=egui::Color32::from_rgb(172,174,181);
pub const GREEN:egui::Color32=egui::Color32::from_rgb(125,206,141);
const SURFACE:egui::Color32=egui::Color32::from_rgb(25,26,29);
const BORDER:egui::Color32=egui::Color32::from_rgb(56,58,63);
pub fn panel(ui:&mut egui::Ui,body:impl FnOnce(&mut egui::Ui)){
 let width=(ui.available_width()-30.).max(1.);
 egui::Frame::new().fill(ui.visuals().window_fill).stroke(egui::Stroke::new(1.0_f32,BORDER)).corner_radius(12).inner_margin(14).show(ui,|ui|{ui.set_width(width);body(ui);});
}
pub fn artwork(ctx:&egui::Context,label:&str,encoded:&str,format:image::ImageFormat)->egui::TextureHandle{
 use base64::Engine;
 let bytes=base64::engine::general_purpose::STANDARD.decode(encoded.trim()).expect("Embedded UI artwork must be valid base64");
 let decoded=image::load_from_memory_with_format(&bytes,format).expect("Embedded UI artwork must decode").to_rgba8();
 ctx.load_texture(label,egui::ColorImage::from_rgba_unmultiplied([decoded.width() as usize,decoded.height() as usize],decoded.as_raw()),egui::TextureOptions::LINEAR)
}
// Constrain text to actual allocated pixels; never paint over an adjacent control.
pub fn fit_text(p:&egui::Painter,rect:egui::Rect,label:&str,size:f32,color:egui::Color32,left:bool){
 let mut text=label.to_owned();
 let mut font=size;
 let mut galley=p.layout_no_wrap(text.clone(),egui::FontId::proportional(font),color);
 while galley.size().x>rect.width()&&font>12.{font=(font-0.5).max(12.);galley=p.layout_no_wrap(text.clone(),egui::FontId::proportional(font),color);}
 if galley.size().x>rect.width(){
  let boundaries=std::iter::once(0).chain(text.char_indices().skip(1).map(|(i,_)|i)).chain(std::iter::once(text.len())).collect::<Vec<_>>();
  let mut lo=0;let mut hi=boundaries.len().saturating_sub(1);
  while lo<hi{let mid=(lo+hi+1)/2;let candidate=format!("{}…",&text[..boundaries[mid]]);let measured=p.layout_no_wrap(candidate,egui::FontId::proportional(font),color);if measured.size().x<=rect.width(){lo=mid}else{hi=mid-1}}
  galley=p.layout_no_wrap(format!("{}…",&text[..boundaries[lo]]),egui::FontId::proportional(font),color);
 }
 let at=egui::pos2(if left{rect.left()}else{rect.center().x-galley.size().x/2.},rect.center().y-galley.size().y/2.);
 p.with_clip_rect(rect).galley(at,galley,color);
}
pub fn button(ui:&mut egui::Ui,label:&str,icon:usize,width:f32,height:f32,selected:bool,enabled:bool)->egui::Response{
 let (rect,response)=ui.allocate_exact_size(egui::vec2(width.max(24.),height),if enabled{egui::Sense::click()}else{egui::Sense::hover()});
 let p=ui.painter_at(rect);
 let accent=crate::theme::accent(ui.ctx());
 let hover=if crate::theme::motion(ui.ctx()){ui.ctx().animate_bool_with_time(response.id.with("venbu-hover"),enabled&&response.hovered(),0.10)}else if enabled&&response.hovered(){1.0}else{0.0};
 let base=if !enabled{egui::Color32::from_rgb(39,40,43)}else if selected{accent}else{egui::Color32::from_rgb(32,33,36)};
 let target=if !enabled{base}else if selected{accent.gamma_multiply(1.12)}else{egui::Color32::from_rgb(48,49,53)};
 let mix=|a:u8,b:u8|((a as f32+(b as f32-a as f32)*hover).round())as u8;
 let fill=egui::Color32::from_rgb(mix(base.r(),target.r()),mix(base.g(),target.g()),mix(base.b(),target.b()));
 let ink=if !enabled{MUTED}else if selected{crate::theme::ink(accent)}else{egui::Color32::from_rgb(239,240,243)};
 p.rect_filled(rect,8.,fill);p.rect_stroke(rect,8.,egui::Stroke::new(1.,if selected&&enabled{accent}else{BORDER}),egui::StrokeKind::Inside);
 if enabled&&response.has_focus(){p.rect_stroke(rect.shrink(2.),6.,egui::Stroke::new(2.,ink),egui::StrokeKind::Inside);}
 if icon!=usize::MAX&&rect.width()>=55.{draw_icon(&p,egui::pos2(rect.left()+22.,rect.center().y),icon,if selected&&enabled{ink}else{accent},18.);}
 let text=egui::Rect::from_min_max(egui::pos2(rect.left()+if icon==usize::MAX||rect.width()<55.{8.}else{38.},rect.top()+2.),rect.right_bottom()-egui::vec2(8.,2.));
 fit_text(&p,text,label,15.,ink,false);response.on_hover_text(label)
}
pub fn draw_icon(p:&egui::Painter,c:egui::Pos2,kind:usize,color:egui::Color32,size:f32){
 let s=size/20.;let q=|x:f32,y:f32|c+egui::vec2(x*s,y*s);
 let stroke=egui::Stroke::new(1.7,color);
 let line=|pts:&[(f32,f32)]|{p.add(egui::Shape::line(pts.iter().map(|(x,y)|q(*x,*y)).collect(),stroke));};
 match kind{
  0=>{p.add(egui::Shape::convex_polygon(vec![q(-6.,-9.),q(9.,0.),q(-6.,9.)],color,egui::Stroke::NONE));},
  1=>{line(&[(-8.,-6.),(0.,-10.),(8.,-6.),(8.,5.),(0.,10.),(-8.,5.),(-8.,-6.),(0.,-2.),(8.,-6.)]);line(&[(0.,-2.),(0.,10.)]);},
  2=>{p.circle_stroke(c,5.5*s,stroke);for i in 0..8{let a=i as f32*std::f32::consts::TAU/8.;line(&[(a.cos()*7.,a.sin()*7.),(a.cos()*10.,a.sin()*10.)]);}},
  3=>{line(&[(-8.,-8.),(8.,8.)]);line(&[(-8.,8.),(5.,-5.),(3.,-9.),(9.,-9.),(9.,-3.),(5.,-5.)]);},
  4=>{p.circle_stroke(c,8.*s,stroke);line(&[(3.,-9.),(9.,-9.),(9.,-3.)]);line(&[(-3.,9.),(-9.,9.),(-9.,3.)]);},
  5=>{line(&[(-8.,7.),(-8.,-5.),(-2.,-5.),(0.,-8.),(8.,-8.),(8.,7.),(-8.,7.)]);},
  6=>{line(&[(0.,-9.),(0.,4.),(-5.,-1.)]);line(&[(0.,4.),(5.,-1.)]);line(&[(-9.,3.),(-9.,9.),(9.,9.),(9.,3.)]);},
  7=>{p.circle_stroke(c,8.*s,stroke);line(&[(0.,0.),(0.,-5.)]);line(&[(0.,0.),(4.,2.)]);},
  8=>{p.circle_stroke(q(0.,-5.),4.*s,stroke);line(&[(-8.,9.),(-8.,5.),(-4.,2.),(4.,2.),(8.,5.),(8.,9.)]);},
  _=>{line(&[(-8.,7.),(-8.,2.),(-4.,2.),(-4.,7.)]);line(&[(-2.,7.),(-2.,-3.),(2.,-3.),(2.,7.)]);line(&[(4.,7.),(4.,-8.),(8.,-8.),(8.,7.)]);}
 }
}
// Window controls share the existing Venbu header; no secondary title bar.
// Drag hit testing is restricted to unused header space, never to buttons.
fn window_control(ui:&mut egui::Ui,kind:usize,maximized:bool)->egui::Response{
 let (rect,response)=ui.allocate_exact_size(egui::vec2(34.,36.),egui::Sense::click());
 let p=ui.painter_at(rect);
 let hovered=response.hovered();let pressed=response.is_pointer_button_down_on();
 let fill=if kind==2&&hovered{if pressed{egui::Color32::from_rgb(151,37,43)}else{egui::Color32::from_rgb(190,44,53)}}else if pressed{egui::Color32::from_rgb(53,54,59)}else if hovered{egui::Color32::from_rgb(39,40,44)}else{egui::Color32::TRANSPARENT};
 p.rect_filled(rect.shrink(1.),7.,fill);
 let center=rect.center();let color=if hovered{egui::Color32::WHITE}else{egui::Color32::from_rgb(166,169,177)};
 let stroke=egui::Stroke::new(1.55,color);
 match kind{
  0=>{p.line_segment([center+egui::vec2(-5.5,2.),center+egui::vec2(5.5,2.)],stroke);},
  1 if maximized=>{
   let back=egui::Rect::from_center_size(center+egui::vec2(2.,-2.),egui::vec2(9.,9.));
   p.line_segment([back.left_top(),back.right_top()],stroke);
   p.line_segment([back.right_top(),back.right_bottom()],stroke);
   let front=egui::Rect::from_center_size(center+egui::vec2(-2.,2.),egui::vec2(9.,9.));
   p.rect_stroke(front,1.,stroke,egui::StrokeKind::Inside);
  },
  1=>{p.rect_stroke(egui::Rect::from_center_size(center,egui::vec2(11.,11.)),1.,stroke,egui::StrokeKind::Inside);},
  _=>{p.line_segment([center+egui::vec2(-4.5,-4.5),center+egui::vec2(4.5,4.5)],stroke);p.line_segment([center+egui::vec2(-4.5,4.5),center+egui::vec2(4.5,-4.5)],stroke);}
 }
 let tip=match kind{0=>"Minimalizuj",1 if maximized=>"Przywróć",1=>"Maksymalizuj",_=>"Zamknij"};
 response.on_hover_text(tr(tip))
}
pub fn navigation(app:&mut App,ctx:&egui::Context){
 let maximized=ctx.input(|i|i.viewport().maximized.unwrap_or(false));
 egui::TopBottomPanel::top("nav").resizable(false).frame(egui::Frame::new().fill(ctx.style().visuals.panel_fill).inner_margin(14).stroke(egui::Stroke::new(1.,BORDER))).show(ctx,|ui|{
  ui.horizontal(|ui|{
   ui.image((app.logo.id(),egui::vec2(46.,46.)));
   ui.label(egui::RichText::new("VENBU").size(30.).strong().color(egui::Color32::WHITE));
   ui.add_space(8.);ui.separator();ui.label(egui::RichText::new(concat!("v",env!("CARGO_PKG_VERSION"))).size(13.).color(MUTED));
   if ui.small_button(tr("Co nowego?")).on_hover_text(tr("Historia aktualizacji")).clicked(){app.changelog_open=true;app.changelog_all=true;}
   ui.with_layout(egui::Layout::right_to_left(egui::Align::Center),|ui|{
    ui.spacing_mut().item_spacing.x=4.;
    if window_control(ui,2,maximized).clicked(){ctx.send_viewport_cmd(egui::ViewportCommand::Close);}
    if window_control(ui,1,maximized).clicked(){ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(!maximized));}
    if window_control(ui,0,maximized).clicked(){ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(true));}
    ui.add_space(7.);ui.separator();ui.add_space(7.);
    let ready=app.can_play();
    if button(ui,tr("GRAJ"),0,164.,48.,true,ready).on_hover_text(if ready{tr("GRAJ")}else{tr("Zaloguj się do Microsoft, aby zagrać.")}).clicked(){app.play();}
    let nick=app.account.as_ref().map(|a|a.name.as_str()).unwrap_or(tr("Nie zalogowano")).to_owned();
    let nick_short=nick.chars().take(24).collect::<String>();
    if button(ui,&nick_short,8,194.,44.,false,true).on_hover_text(nick).clicked(){app.tab=0;app.dashboard.page=2;}
    let width=ui.available_width().max(0.);
    if width>0.{
     let (_,drag)=ui.allocate_exact_size(egui::vec2(width,48.),egui::Sense::click_and_drag());
     if drag.double_clicked(){ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(!maximized));}
     else if drag.drag_started(){ctx.send_viewport_cmd(egui::ViewportCommand::StartDrag);}
    }
   });
  });
 });
}
pub fn sidebar(app:&mut App,ctx:&egui::Context){
 egui::SidePanel::left("venbu-sidebar").resizable(false).exact_width(212.).frame(egui::Frame::new().fill(ctx.style().visuals.panel_fill).inner_margin(12).stroke(egui::Stroke::new(1.,BORDER))).show(ctx,|ui|{
  ui.add_space(12.);
  for(i,name)in [tr("Graj"),tr("Mody"),tr("Ustawienia"),tr("Narzędzia"),tr("Aktualizacje")].iter().enumerate(){
   let (rect,response)=ui.allocate_exact_size(egui::vec2(ui.available_width(),49.),egui::Sense::click());let p=ui.painter_at(rect);
   let active=app.tab==i;let accent=crate::theme::accent(ctx);let color=if active{crate::theme::ink(accent)}else{egui::Color32::from_rgb(224,225,230)};
   let hovered=response.hovered()&&!active;let alpha=if crate::theme::motion(ctx){ctx.animate_bool_with_time(response.id.with("nav-hover"),hovered,0.12)}else if hovered{1.0}else{0.0};
   if active{p.rect_filled(rect,9.,accent);}else if alpha>0.0{p.rect_filled(rect,9.,ui.visuals().widgets.hovered.bg_fill.gamma_multiply(alpha));}
   draw_icon(&p,egui::pos2(rect.left()+25.,rect.center().y),i,color,22.);
   fit_text(&p,egui::Rect::from_min_max(egui::pos2(rect.left()+48.,rect.top()),rect.right_bottom()-egui::vec2(8.,0.)),name,17.,color,true);
   if response.clicked(){app.tab=i;}
   ui.add_space(5.);
  }
  ui.with_layout(egui::Layout::bottom_up(egui::Align::LEFT),|ui|{
   ui.label(egui::RichText::new("VENBU / JAVA EDITION").size(11.).color(MUTED));
   let(rect,_)=ui.allocate_exact_size(egui::vec2(ui.available_width(),180.),egui::Sense::hover());let p=ui.painter_at(rect);let x=rect.center().x;let y=rect.top();
   let shape=vec![egui::pos2(x-105.,y+18.),egui::pos2(x-53.,y+18.),egui::pos2(x,y+113.),egui::pos2(x+60.,y+1.),egui::pos2(x+105.,y+1.),egui::pos2(x,y+177.)];
   p.add(egui::Shape::convex_polygon(vec![shape[0],shape[1],shape[2],shape[5]],egui::Color32::from_rgb(37,34,25),egui::Stroke::NONE));
   p.add(egui::Shape::convex_polygon(vec![shape[2],shape[3],shape[4],shape[5]],egui::Color32::from_rgb(49,40,20),egui::Stroke::new(0.7,egui::Color32::from_rgb(100,77,25))));
  });
 });
}
pub fn subnav(ui:&mut egui::Ui,page:&mut usize,labels:&[&str]){
 let width=((ui.available_width()-ui.spacing().item_spacing.x*labels.len().saturating_sub(1) as f32)/labels.len().max(1) as f32).clamp(24.,245.);
 ui.horizontal(|ui|{for (i,label) in labels.iter().enumerate(){if button(ui,label,usize::MAX,width,40.,*page==i,true).clicked(){*page=i;}}});ui.add_space(9.);
}
pub fn page_range(ui:&mut egui::Ui,page:&mut usize,len:usize,per:usize)->(usize,usize){
 let per=per.max(1);let pages=len.div_ceil(per).max(1);*page=(*page).min(pages-1);
 if pages>1{ui.horizontal(|ui|{if ui.add_enabled(*page>0,egui::Button::new("◀")).clicked(){*page-=1;}ui.label(format!("{} / {}",*page+1,pages));if ui.add_enabled(*page+1<pages,egui::Button::new("▶")).clicked(){*page+=1;}});}
 let first=page.saturating_mul(per);(first,first.saturating_add(per).min(len))
}
pub fn status(app:&mut App,ctx:&egui::Context){
 egui::TopBottomPanel::bottom("status").frame(egui::Frame::new().fill(ctx.style().visuals.window_fill).inner_margin(10)).show(ctx,|ui|{ui.horizontal(|ui|{
 let busy=app.work.is_some()||app.rx.is_some()||app.mod_scan.is_some()||app.update_check_rx.is_some()||app.catalog_rx.is_some()||app.update_busy;if busy{ui.spinner();}ui.label(egui::RichText::new(if busy{tr("W TOKU")}else{tr("STATUS")}).size(11.).strong().color(if busy{GOLD}else{MUTED}));
 if let Some((done,total))=app.status.strip_prefix("VENBU_ASSETS ").and_then(|s|s.split_once('/')).and_then(|(a,b)|Some((a.parse::<u64>().ok()?,b.parse::<u64>().ok()?))){if total>0{ui.add(egui::ProgressBar::new((done.min(total) as f32/total as f32).clamp(0.,1.)).desired_width(ui.available_width().min(200.)).show_percentage());ui.label(format!("{} / {total} · {}",done.min(total),tr("Zasoby gry")));}}else{
 let summary=if app.status.is_empty(){tr("Gotowy").to_owned()}else{tr(app.status.lines().next().unwrap_or("")).chars().take(160).collect()};
 if !app.status.is_empty()&&ui.small_button(tr("Szczegóły")).clicked(){app.status_open=true;}
 ui.add(egui::Label::new(&summary).truncate()).on_hover_text(tr(&app.status));
 }
 });
 if let Some(error) = &app.settings_error {
     ui.add(egui::Label::new(egui::RichText::new(tr(error)).color(GOLD)).truncate()).on_hover_text(error);
 }
 });
 if app.status_open{
  let mut open=app.status_open;
  egui::Window::new(tr("Szczegóły operacji")).open(&mut open).default_width(560.).resizable(true).show(ctx,|ui|{
   let text=tr(&app.status);let mut lines=Vec::new();for line in text.lines(){let chars=line.chars().collect::<Vec<_>>();if chars.is_empty(){lines.push(String::new());}else{for part in chars.chunks(74){lines.push(part.iter().collect::<String>());}}}let (first,end)=page_range(ui,&mut app.status_page,lines.len(),12);for line in &lines[first..end]{ui.label(line);}
   if let Some(dir)=app.foreign_repair.clone().filter(|_|app.status.contains(crate::mod_library::FOREIGN_LAUNCHER_MESSAGE)){
    ui.separator();
    ui.label(egui::RichText::new(super::tr("Co zrobić?")).strong().size(18.).color(GOLD));
    ui.label("1. Zamknij Minecraft i poprzedni launcher.\n2. Wyłącz wykryte mody lub otwórz folder mods i dopisz .disabled do wymienionych plików JAR.\n3. Kliknij GRAJ ponownie.");
    ui.label(egui::RichText::new("Wyłączenie zmienia nazwy plików w tym folderze. Jeżeli korzystasz z niego także w innym launcherze, wybierz import do nowej instancji, aby nie zmieniać oryginału.").size(13.).color(MUTED));
    ui.horizontal_wrapped(|ui|{
     if ui.button(super::tr("Otwórz folder mods")).clicked(){
      let folder=dir.join("mods");if folder.is_dir(){let _=std::process::Command::new("explorer.exe").arg(folder).spawn();}
     }
     if ui.add_enabled(app.import_idle(),egui::Button::new(super::tr("Wyłącz wykryte mody")).fill(GOLD).stroke(egui::Stroke::NONE)).clicked(){app.repair_foreign_integration(dir.clone(),ctx);}
     if ui.button("Importuj do Venbu").clicked(){app.tab=0;app.dashboard.page=3;}
    });
   }
   if let Some(dir)=app.launch_diagnostic.clone(){
    ui.separator();
    ui.horizontal_wrapped(|ui|{
     if ui.add_enabled(app.import_idle(),egui::Button::new(super::tr("Analizuj problem · Smart Repair"))).clicked(){app.diagnose_failed_launch(dir.clone(),ctx);}
     if ui.button(super::tr("Otwórz folder mods")).clicked(){let _=open_folder(&dir.join("mods"));}
     if ui.button(super::tr("Przejdź do modów")).clicked(){app.tab=1;}
    });
   }
   if ui.button(tr("Kopiuj tekst")).clicked(){ctx.copy_text(app.status.clone());}
  });
  app.status_open=open;
 }
}
pub fn page_header(ui:&mut egui::Ui,tab:usize){let (title,sub)=match tab{0=>(tr("Graj"),"Minecraft Java Edition"),1=>(tr("Mody"),tr("Biblioteka modów")),2=>(tr("Ustawienia"),tr("Dostosuj launcher do siebie")),3=>(tr("Narzędzia"),tr("Kopie zapasowe i naprawa gry")),_=>(tr("Aktualizacje"),tr("Zarządzaj wersją Venbu"))};ui.horizontal(|ui|{ui.label(egui::RichText::new(title).size(23.).strong());ui.label(egui::RichText::new(sub).size(12.).color(MUTED));});ui.add_space(4.);}
pub fn hero(ui:&mut egui::Ui,app:&App,loader:&str,mapped:bool){
 let width=ui.available_width();let (rect,_)=ui.allocate_exact_size(egui::vec2(width,207.),egui::Sense::hover());
 let p=ui.painter_at(rect);p.rect_filled(rect,12.,ui.visuals().window_fill);
 let landscape=egui::Rect::from_min_max(egui::pos2(rect.left()+rect.width()*0.43,rect.top()+1.),egui::pos2(rect.right()-1.,rect.bottom()-1.));
 let paint=ui.painter().with_clip_rect(landscape);
 let texture=app.custom_hero.as_ref().unwrap_or(&app.hero_art);let size=texture.size();let image_aspect=size[0] as f32/size[1].max(1) as f32;
 let visible=landscape.width()/landscape.height()/image_aspect;
 let uv=if visible<=1.{egui::Rect::from_min_max(egui::pos2((1.-visible)*0.5,0.),egui::pos2((1.+visible)*0.5,1.))}else{egui::Rect::from_min_max(egui::pos2(0.,(1.-1./visible)*0.5),egui::pos2(1.,(1.+1./visible)*0.5))};
 paint.image(texture.id(),landscape,uv,egui::Color32::WHITE);
 for i in 0..44{
  let t=i as f32/44.;let x=landscape.left()+landscape.width()*t*0.68;
  paint.rect_filled(egui::Rect::from_min_max(egui::pos2(x,landscape.top()),egui::pos2(x+landscape.width()*0.68/44.+1.,landscape.bottom())),0.,egui::Color32::from_rgba_unmultiplied(26,27,30,(255.*(1.-t).powf(1.2))as u8));
 }
 let image_rect=egui::Rect::from_min_size(rect.left_top()+egui::vec2(23.,23.),egui::vec2(94.,94.));
 p.image(app.grass_art.id(),image_rect,egui::Rect::from_min_max(egui::pos2(0.,0.),egui::pos2(1.,1.)),egui::Color32::WHITE);
 p.line_segment([egui::pos2(rect.left()+132.,rect.top()+25.),egui::pos2(rect.left()+132.,rect.top()+113.)],egui::Stroke::new(1.,BORDER));
 let title=format!("Minecraft {}",app.cfg.mc);
 let x=rect.left()+150.;let font=if title.len()>35{24.}else{36.};
 fit_text(&p,egui::Rect::from_min_max(egui::pos2(x,rect.top()+15.),egui::pos2(rect.left()+rect.width()*0.78,rect.top()+77.)),&title,font,egui::Color32::WHITE,true);
 let loader_rect=egui::Rect::from_min_size(egui::pos2(x,rect.top()+85.),egui::vec2(116.,30.));
 p.rect_filled(loader_rect,13.,egui::Color32::from_rgb(37,38,42));p.rect_stroke(loader_rect,13.,egui::Stroke::new(1.,BORDER),egui::StrokeKind::Inside);p.text(loader_rect.center(),egui::Align2::CENTER_CENTER,loader,egui::FontId::proportional(14.),egui::Color32::WHITE);
 let core_rect=egui::Rect::from_min_size(egui::pos2(x+126.,rect.top()+85.),egui::vec2(203.,30.));
 p.rect_filled(core_rect,13.,egui::Color32::from_rgba_unmultiplied(20,20,20,230));p.rect_stroke(core_rect,13.,egui::Stroke::new(1.,GOLD),egui::StrokeKind::Inside);
 p.text(core_rect.center(),egui::Align2::CENTER_CENTER,if mapped{"Venbu Core · obsługiwany"}else{"Universal Core · JVM"},egui::FontId::proportional(13.),GOLD);
 let gap=12.;let w=(rect.width()-36.-gap)/2.;
 let values=[("FPS Pack",if loader=="Vanilla"{"Vanilla"}else{"Przy starcie"}.to_owned(),9),("Auto Update",if app.cfg.auto_prepare_updates{"Auto"}else{"Ręcznie"}.to_owned(),4)];
 for(i,(key,value,icon))in values.into_iter().enumerate(){
  let chip=egui::Rect::from_min_size(egui::pos2(rect.left()+18.+i as f32*(w+gap),rect.bottom()-59.),egui::vec2(w,42.));
  p.rect_filled(chip,9.,egui::Color32::from_rgba_unmultiplied(29,30,33,239));p.rect_stroke(chip,9.,egui::Stroke::new(1.,BORDER),egui::StrokeKind::Inside);
  draw_icon(&p,egui::pos2(chip.left()+22.,chip.center().y),icon,egui::Color32::WHITE,18.);
  p.text(egui::pos2(chip.left()+39.,chip.center().y),egui::Align2::LEFT_CENTER,key,egui::FontId::proportional(13.),MUTED);
  p.text(egui::pos2(chip.right()-12.,chip.center().y),egui::Align2::RIGHT_CENTER,value,egui::FontId::proportional(14.),GOLD);
 }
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
