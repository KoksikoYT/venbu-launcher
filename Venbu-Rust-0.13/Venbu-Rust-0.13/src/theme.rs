//! Local theme files and bounded custom hero artwork. No remote images or executable content.
use super::{App,Config,egui};
use serde::{Serialize,Deserialize};
use std::{fs,io::{Read,Write},path::Path};
const MAX_IMAGE:u64=12*1024*1024;
const MAX_THEME:u64=32*1024;
pub fn set_preset_accent(ctx:&egui::Context,id:u8){let color=match id{1=>[100,170,255],2=>[196,147,255],3=>[86,212,159],_=>[255,195,22]};set(ctx,color);}
fn set(ctx:&egui::Context,c:[u8;3]){ctx.data_mut(|d|d.insert_temp(egui::Id::new("venbu-theme-accent"),egui::Color32::from_rgb(c[0],c[1],c[2])));}
pub fn set_accent(ctx:&egui::Context,cfg:&Config){if cfg.theme==4{set(ctx,cfg.theme_accent)}else{set_preset_accent(ctx,cfg.theme)}}
pub fn set_motion(ctx:&egui::Context,enabled:bool){ctx.data_mut(|d|d.insert_temp(egui::Id::new("venbu-motion"),enabled));}
pub fn motion(ctx:&egui::Context)->bool{ctx.data(|d|d.get_temp::<bool>(egui::Id::new("venbu-motion"))).unwrap_or(true)}
pub fn accent(ctx:&egui::Context)->egui::Color32{ctx.data(|d|d.get_temp::<egui::Color32>(egui::Id::new("venbu-theme-accent"))).unwrap_or(super::ui_shell::GOLD)}
pub fn ink(c:egui::Color32)->egui::Color32{let linear=|x:u8|{let v=x as f32/255.;if v<=0.04045{v/12.92}else{((v+0.055)/1.055).powf(2.4)}};let l=0.2126*linear(c.r())+0.7152*linear(c.g())+0.0722*linear(c.b());if l>0.179{egui::Color32::BLACK}else{egui::Color32::WHITE}}
#[derive(Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
struct Theme{schema:u8,preset:u8,accent:[u8;3],background:[u8;3]}
impl Theme{
 fn capture(c:&Config)->Self{Self{schema:1,preset:c.theme,accent:c.theme_accent,background:c.theme_background}}
 fn validate(&self)->Result<(),String>{if self.schema!=1||self.preset>4{return Err("Unsupported theme".into())}Ok(())}
 fn apply(self,c:&mut Config)->Result<(),String>{self.validate()?;c.theme=self.preset;c.theme_accent=self.accent;c.theme_background=self.background;Ok(())}
}
fn read_bounded(p:&Path,max:u64)->Result<Vec<u8>,String>{if !crate::mod_library::plain(p).is_ok_and(|m|m.is_file()&&m.len()<=max){return Err("Invalid or oversized local file".into())}let mut b=Vec::new();fs::File::open(p).map_err(|e|e.to_string())?.take(max+1).read_to_end(&mut b).map_err(|e|e.to_string())?;if b.len() as u64>max{return Err("File exceeds size limit".into())}Ok(b)}
fn write_new(p:&Path,b:&[u8])->Result<(),String>{let mut t=tempfile::NamedTempFile::new_in(p.parent().ok_or("Missing destination")?).map_err(|e|e.to_string())?;t.write_all(b).map_err(|e|e.to_string())?;t.as_file().sync_all().map_err(|e|e.to_string())?;t.persist_noclobber(p).map_err(|e|e.to_string())?;Ok(())}
fn hero_path()->std::path::PathBuf{crate::base().join("custom-hero.png")}
fn decode(bytes:&[u8])->Result<image::RgbaImage,String>{
 let format=image::guess_format(bytes).map_err(|_|"Invalid image")?;if !matches!(format,image::ImageFormat::Png|image::ImageFormat::Jpeg){return Err("Select PNG or JPEG".into())}
 let reader=image::ImageReader::with_format(std::io::Cursor::new(bytes),format);let(w,h)=reader.into_dimensions().map_err(|_|"Invalid image dimensions")?;
 if w==0||h==0||w>4096||h>4096||u64::from(w)*u64::from(h)>8_000_000{return Err("Image exceeds 4096 px / 8 megapixels".into())}
 let img=image::load_from_memory_with_format(bytes,format).map_err(|_|"Image decoding failed")?;
 Ok(img.thumbnail(1600,1000).to_rgba8())
}
fn texture(ctx:&egui::Context,img:&image::RgbaImage)->egui::TextureHandle{ctx.load_texture("venbu-custom-hero",egui::ColorImage::from_rgba_unmultiplied([img.width() as usize,img.height() as usize],img.as_raw()),egui::TextureOptions::LINEAR)}
pub fn load_hero(ctx:&egui::Context)->Result<egui::TextureHandle,String>{let b=read_bounded(&hero_path(),MAX_IMAGE)?;Ok(texture(ctx,&decode(&b)?))}
fn install_hero(ctx:&egui::Context,p:&Path)->Result<egui::TextureHandle,String>{let img=decode(&read_bounded(p,MAX_IMAGE)?)?;let root=crate::base();fs::create_dir_all(&root).map_err(|e|e.to_string())?;if !crate::mod_library::plain(&root).is_ok_and(|m|m.is_dir()){return Err("Invalid Venbu settings directory".into())}let mut out=tempfile::NamedTempFile::new_in(&root).map_err(|e|e.to_string())?;image::DynamicImage::ImageRgba8(img.clone()).write_to(&mut out,image::ImageFormat::Png).map_err(|e|e.to_string())?;out.as_file().sync_all().map_err(|e|e.to_string())?;out.persist(hero_path()).map_err(|e|e.to_string())?;Ok(texture(ctx,&img))}
pub fn controls(app:&mut App,ui:&mut egui::Ui,ctx:&egui::Context){
 if ui.checkbox(&mut app.cfg.reduce_motion,super::tr("Ogranicz animacje interfejsu")).changed(){super::apply_config_theme(ctx,&app.cfg);app.save();}
 ui.horizontal(|ui|{let color=accent(ctx);ui.colored_label(color,"● Akcent");ui.label(super::tr("Podgląd motywu"));});
 ui.horizontal_wrapped(|ui|{
  if ui.button(super::tr("Eksportuj motyw")).clicked(){if let Some(p)=rfd::FileDialog::new().set_file_name("venbu-theme.json").save_file(){app.status=serde_json::to_vec_pretty(&Theme::capture(&app.cfg)).map_err(|e|e.to_string()).and_then(|b|write_new(&p,&b)).map(|_|"Zapisano motyw".into()).unwrap_or_else(|e|e);app.status_open=true;}}
  if ui.button(super::tr("Importuj motyw")).clicked(){if let Some(p)=rfd::FileDialog::new().add_filter("Venbu Theme",&["json"]).pick_file(){let r=read_bounded(&p,MAX_THEME).and_then(|b|serde_json::from_slice::<Theme>(&b).map_err(|e|e.to_string())).and_then(|t|t.apply(&mut app.cfg));if r.is_ok(){super::apply_config_theme(ctx,&app.cfg);app.save();}app.status=r.map(|_|"Wczytano motyw".into()).unwrap_or_else(|e|e);app.status_open=true;}}
  if ui.button(super::tr("Resetuj kolory")).clicked(){app.cfg.theme=0;app.cfg.theme_accent=[255,195,22];app.cfg.theme_background=[17,18,20];super::apply_config_theme(ctx,&app.cfg);app.save();}
 });
 ui.horizontal_wrapped(|ui|{
  if ui.button(super::tr("Własna grafika startowa")).clicked(){if let Some(p)=rfd::FileDialog::new().add_filter("Grafika",&["png","jpg","jpeg"]).pick_file(){match install_hero(ctx,&p){Ok(t)=>{app.custom_hero=Some(t);app.status="Zapisano grafikę".into();},Err(e)=>app.status=e}app.status_open=true;}}
  if ui.add_enabled(app.custom_hero.is_some(),egui::Button::new(super::tr("Przywróć grafikę Venbu"))).clicked(){match fs::remove_file(hero_path()){Ok(())=>{app.custom_hero=None;app.status="Przywrócono grafikę".into();},Err(e)=>app.status=e.to_string()}app.status_open=true;}
 });
 ui.small(super::tr("Plik motywu zawiera kolory, nie obraz. Własny PNG/JPEG jest zapisywany lokalnie."));
}
#[cfg(test)]mod tests{use super::*;#[test]fn theme_roundtrip_without_account(){let mut c=Config::default();c.theme=4;c.theme_accent=[1,2,3];let raw=serde_json::to_vec(&Theme::capture(&c)).unwrap();let t:Theme=serde_json::from_slice(&raw).unwrap();let mut other=Config::default();t.apply(&mut other).unwrap();assert_eq!(other.theme_accent,[1,2,3]);assert!(decode(b"not an image").is_err());assert_eq!(ink(egui::Color32::BLACK),egui::Color32::WHITE);assert_eq!(ink(egui::Color32::WHITE),egui::Color32::BLACK);}}
