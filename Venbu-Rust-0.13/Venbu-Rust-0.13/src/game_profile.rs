//! Explicit local export of allowlisted Minecraft options. Never exports accounts, servers,
//! resource pack paths, chat history or arbitrary mod configuration.
use super::{App,egui};
use serde::{Serialize,Deserialize};
use std::{collections::BTreeMap,fs,io::{Read,Write},path::Path};
const MAX_FILE:u64=128*1024;
#[derive(Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
struct GameProfile{schema:u8,mc:String,options:BTreeMap<String,String>}
fn allowed(k:&str,v:&str)->bool{
 if v.is_empty()||v.len()>120||v.chars().any(|c|c.is_control()){return false}
 if k.starts_with("key_key.")&&k.len()<=100&&k.bytes().all(|b|b.is_ascii_alphanumeric()||matches!(b,b'_'|b'.'|b'-')){
  return v.starts_with("key.")&&v.bytes().all(|b|b.is_ascii_alphanumeric()||matches!(b,b'_'|b'.'|b'-'));
 }
 if matches!(k,"enableVsync"|"entityShadows"|"autoJump"|"invertYMouse"|"showSubtitles"|"bobView"|"rawMouseInput"|"toggleCrouch"|"toggleSprint"|"reducedDebugInfo"){return matches!(v,"true"|"false")}
 if matches!(k,"renderDistance"|"simulationDistance"|"maxFps"|"particles"|"graphicsMode"|"biomeBlendRadius"|"guiScale"|"mipmapLevels"|"entityDistanceScaling"|"fov"|"gamma"|"mouseSensitivity"|"masterSoundVolume"|"soundCategory_master"|"soundCategory_music"|"soundCategory_weather"|"soundCategory_blocks"|"soundCategory_hostile"|"soundCategory_neutral"|"soundCategory_players"|"soundCategory_ambient"|"soundCategory_voice"){
  return v.parse::<f64>().is_ok_and(|n|n.is_finite()&&(-1.0..=1000.0).contains(&n));
 }
 false
}
fn select(raw:&str)->BTreeMap<String,String>{raw.lines().filter_map(|l|l.split_once(':')).filter(|(k,v)|allowed(k,v)).map(|(k,v)|(k.to_owned(),v.to_owned())).collect()}
fn validate(p:&GameProfile,mc:&str)->Result<(),String>{if p.schema!=1||p.mc!=mc||p.options.len()>512||p.options.iter().any(|(k,v)|!allowed(k,v)){return Err("Invalid game settings or different Minecraft version".into())}Ok(())}
fn write_new(path:&Path,data:&[u8])->Result<(),String>{let mut t=tempfile::NamedTempFile::new_in(path.parent().ok_or("Missing destination")?).map_err(|e|e.to_string())?;t.write_all(data).map_err(|e|e.to_string())?;t.as_file().sync_all().map_err(|e|e.to_string())?;t.persist_noclobber(path).map_err(|e|e.to_string())?;Ok(())}
fn read(path:&Path)->Result<GameProfile,String>{if !crate::mod_library::plain(path).is_ok_and(|m|m.is_file()&&m.len()<=MAX_FILE){return Err("Invalid settings file".into())}let mut b=Vec::new();fs::File::open(path).map_err(|e|e.to_string())?.take(MAX_FILE+1).read_to_end(&mut b).map_err(|e|e.to_string())?;if b.len() as u64>MAX_FILE{return Err("Settings file too large".into())}serde_json::from_slice(&b).map_err(|e|e.to_string())}
fn export(path:&Path,dir:&Path,mc:&str)->Result<String,String>{let raw=crate::engine::read_options(&dir.join("options.txt")).map_err(|e|e.to_string())?;let p=GameProfile{schema:1,mc:mc.into(),options:select(&raw)};validate(&p,mc)?;write_new(path,&serde_json::to_vec_pretty(&p).map_err(|e|e.to_string())?)?;Ok(format!("Exported {} safe game options.",p.options.len()))}
fn merge(raw:&str,p:&GameProfile)->String{let mut lines=raw.lines().filter(|l|!l.split_once(':').is_some_and(|(k,_)|p.options.contains_key(k))).map(str::to_owned).collect::<Vec<_>>();lines.extend(p.options.iter().map(|(k,v)|format!("{k}:{v}")));lines.join("\n")+"\n"}
fn apply(path:&Path,dir:&Path,mc:&str)->Result<String,String>{
 crate::guardian::ensure_game_stopped(dir).map_err(|e|e.to_string())?;
 if !crate::mod_sets::owned_instance(dir,&crate::base()){return Err("Game settings import requires a Venbu-owned instance".into())}
 let p=read(path)?;validate(&p,mc)?;
 let options=dir.join("options.txt");let old=match fs::symlink_metadata(&options){Ok(_)=>crate::engine::read_options(&options).map_err(|e|e.to_string())?,Err(e) if e.kind()==std::io::ErrorKind::NotFound=>String::new(),Err(e)=>return Err(e.to_string())};
 if p.options.is_empty(){return Ok("No options to import.".into())}
 let merged=merge(&old,&p);if merged.len()>2*1024*1024{return Err("Merged settings too large".into())}
 let stamp=std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_err(|e|e.to_string())?.as_nanos();let backup=dir.join(format!("options.venbu-shared-{stamp}.bak"));write_new(&backup,old.as_bytes())?;
 crate::engine::write_options(dir,merged.as_bytes()).map_err(|e|e.to_string())?;Ok(format!("Imported {} options. Previous settings: {}",p.options.len(),backup.display()))
}
pub fn controls(app:&mut App,ui:&mut egui::Ui,ctx:&egui::Context){ui.label("Ustawienia gry i klawisze (bez danych konta, serwerów i prywatnych konfiguracji).");ui.horizontal_wrapped(|ui|{
 if ui.add_enabled(app.import_idle(),egui::Button::new("Eksportuj ustawienia gry")).clicked(){if let Some(path)=rfd::FileDialog::new().set_file_name("venbu-game-options.json").save_file(){let dir=app.cfg.active();let mc=app.cfg.mc.clone();app.operation(ctx,"Export game options…",move||export(&path,&dir,&mc));}}
 if ui.add_enabled(app.import_idle(),egui::Button::new("Importuj ustawienia gry")).clicked(){if let Some(path)=rfd::FileDialog::new().pick_file(){let dir=app.cfg.active();let mc=app.cfg.mc.clone();app.operation(ctx,"Import game options…",move||apply(&path,&dir,&mc));}}
 });}
#[cfg(test)]mod tests{use super::*;#[test]fn no_private_options(){let raw="renderDistance:12\nkey_key.jump:key.keyboard.space\nlastServer:private.example\naccessToken:secret\n";let options=select(raw);assert_eq!(options.len(),2);let p=GameProfile{schema:1,mc:"1.21.4".into(),options};assert!(validate(&p,"1.21.4").is_ok());assert!(validate(&p,"1.20.6").is_err());assert!(merge(raw,&p).contains("lastServer:private.example"));assert!(!serde_json::to_string(&p).unwrap().contains("private.example"));assert!(!allowed("gamma","NaN"));}}
