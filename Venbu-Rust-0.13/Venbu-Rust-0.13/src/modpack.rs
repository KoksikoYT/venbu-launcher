//! Conservative local Modrinth modpack installer. No arbitrary overrides, no extraction,
//! no remote manifest URLs, no existing files overwritten.
use super::{App,egui};
use std::{fs,io::Read,path::Path,collections::{BTreeMap,BTreeSet}};
type R<T>=Result<T,Box<dyn std::error::Error>>;
const MAX_INDEX:u64=2*1024*1024;
const MAX_PACK:u64=512*1024*1024;
const MAX_TOTAL:u64=2*1024*1024*1024;
#[derive(Clone,Debug)]struct File{ name:String,hash:String,url:String,size:u64 }
#[derive(Debug)]struct Pack{ name:String,mc:String,loader:String,loader_version:String,files:Vec<File>,skipped:usize,overrides:bool }
fn clean_id(s:&str)->bool{!s.is_empty()&&s.len()<=100&&s.bytes().all(|b|b.is_ascii_alphanumeric()||matches!(b,b'.'|b'-'|b'_'|b'+'))&&s!="."&&s!=".."}
fn url_ok(s:&str)->bool{reqwest::Url::parse(s).is_ok_and(|u|u.scheme()=="https"&&u.host_str()==Some("cdn.modrinth.com")&&u.username().is_empty()&&u.password().is_none()&&u.port().is_none()&&u.fragment().is_none())}
fn parse(v:&serde_json::Value,overrides:bool)->R<Pack>{
 if v["formatVersion"]!=1||v["game"]!="minecraft"{return Err("Unsupported Modrinth pack format".into())}
 let name=v["name"].as_str().ok_or("Missing pack name")?.chars().filter(|c|!c.is_control()).take(100).collect();
 let deps=v["dependencies"].as_object().ok_or("Missing dependencies")?;let mc=deps.get("minecraft").and_then(|v|v.as_str()).filter(|v|clean_id(v)).ok_or("Missing Minecraft version")?.to_owned();
 let mut loaders=Vec::new();for(k,l)in[("fabric-loader","fabric"),("quilt-loader","quilt"),("forge","forge"),("neoforge","neoforge")]{if let Some(value)=deps.get(k){let ver=value.as_str().filter(|s|clean_id(s)).ok_or("Invalid loader version")?;loaders.push((l.to_owned(),ver.to_owned()));}}
 if loaders.len()!=1||deps.len()!=2{return Err("Select a pack with one supported loader and Minecraft dependency".into())}let(loader,loader_version)=loaders.remove(0);
 let rows=v["files"].as_array().ok_or("Missing pack files")?;if rows.len()>512{return Err("Pack exceeds 512 entries".into())}
 let mut files=Vec::new();let mut names=BTreeSet::new();let mut skipped=0;let mut total=0u64;
 for f in rows{
  let path=f["path"].as_str().ok_or("Invalid file path")?;
  let Some(name)=path.strip_prefix("mods/")else{skipped+=1;continue};
  crate::engine::safe_mod_filename(name)?;if !crate::mod_library::active_name(name){return Err("Pack contains non-JAR mods entry".into())}
  match f["env"]["client"].as_str(){Some("unsupported"|"optional")=>{skipped+=1;continue},Some("required")|None=>{},_=>return Err("Unknown client requirement".into())}
  if !names.insert(name.to_ascii_lowercase()){return Err("Duplicate modpack filename".into())}
  let hash=f["hashes"]["sha1"].as_str().filter(|s|s.len()==40&&s.bytes().all(|b|b.is_ascii_hexdigit())).ok_or("Missing SHA-1")?;
  let url=f["downloads"].as_array().and_then(|a|a.iter().filter_map(|x|x.as_str()).find(|s|url_ok(s))).ok_or("Missing approved Modrinth CDN download")?;
  let size=f["fileSize"].as_u64().filter(|n|*n>0&&*n<=256*1024*1024).ok_or("Invalid file size")?;total=total.checked_add(size).ok_or("Pack size overflow")?;if total>MAX_TOTAL{return Err("Pack exceeds download budget".into())}
  files.push(File{name:name.into(),hash:hash.to_ascii_lowercase(),url:url.into(),size});
 }
 if files.is_empty(){return Err("No required client JAR files in pack".into())}Ok(Pack{name,mc,loader,loader_version,files,skipped,overrides})
}
fn read(path:&Path)->R<Pack>{
 if !crate::mod_library::plain(path).is_ok_and(|m|m.is_file()&&m.len()>0&&m.len()<=MAX_PACK){return Err("Invalid or oversized .mrpack file".into())}
 let mut z=zip::ZipArchive::new(fs::File::open(path)?)?;if z.len()>25000{return Err("Archive exceeds entry limit".into())}
 let mut overrides=false;let mut count=0;let mut data=Vec::new();
 for i in 0..z.len(){let mut f=z.by_index(i)?;let n=f.name();if n=="modrinth.index.json"&&!f.is_dir(){count+=1;if count!=1||f.size()>MAX_INDEX{return Err("Invalid pack index".into())}(&mut f).take(MAX_INDEX+1).read_to_end(&mut data)?;if data.len() as u64>MAX_INDEX{return Err("Index too large".into())}}else if !f.is_dir(){overrides=true;}}
 if count!=1{return Err("Missing pack index".into())}let value=serde_json::from_slice(&data)?;parse(&value,overrides)
}
fn preview(path:&Path,mc:&str,loader:&str)->R<String>{
 let p=read(path)?;Ok(format!("{}\nMinecraft {} · {} {}\n{} required client JARs; {} optional or non-mod files omitted\n{}\n{}\n{}",p.name,p.mc,p.loader,p.loader_version,p.files.len(),p.skipped,if p.mc==mc&&p.loader==loader{"Game version and loader match."}else{"Selected game or loader differs."},if p.overrides{"Overrides present: installation is not supported."}else{"No overrides."},p.files.iter().take(100).map(|f|f.name.as_str()).collect::<Vec<_>>().join("\n")))
}
fn install(path:&Path,dir:&Path,mc:&str,loader:&str)->R<String>{
 use crate::mod_library as lib;
 crate::guardian::ensure_game_stopped(dir)?;if !crate::mod_sets::owned_instance(dir,&crate::base()){return Err("Import into a Venbu-owned instance".into())}
 let p=read(path)?;if p.mc!=mc||p.loader!=loader||p.overrides||p.skipped>0{return Err("Pack requires matching Minecraft/loader and only required client JARs without overrides. Preview first.".into())}
 let dst=dir.join("mods");fs::create_dir_all(&dst)?;if !lib::plain(&dst)?.is_dir(){return Err("Invalid mods folder".into())}
 let rows=lib::scan(dir)?;let mut ids:BTreeSet<_>=rows.iter().flat_map(|r|r.ids.iter().cloned()).collect();let mut existing=BTreeMap::new();
 for r in &rows{existing.insert(r.name.to_ascii_lowercase(),r);}
 let mut names:BTreeSet<_>=rows.iter().flat_map(|r|std::iter::once(r.name.to_ascii_lowercase()).chain(lib::disabled_base(&r.name).map(str::to_ascii_lowercase))).collect();
 let c=reqwest::blocking::Client::builder().redirect(reqwest::redirect::Policy::none()).timeout(std::time::Duration::from_secs(180)).build()?;
 let stage=tempfile::tempdir_in(dir)?;let mut files=Vec::new();let mut buffer=[0;65536];let mut matched=0;
 for f in &p.files{
  if let Some(r)=existing.get(&f.name.to_ascii_lowercase()){if r.enabled&&r.error.is_none()&&crate::engine::file_hash(&r.path)?.eq_ignore_ascii_case(&f.hash){matched+=1;continue}return Err("Existing mod differs; no files changed".into())}
  if !names.insert(f.name.to_ascii_lowercase()){return Err("Disabled or duplicate mod filename".into())}
  let target=stage.path().join(&f.name);crate::engine::download_buffered(&c,||f.url.as_str(),&target,&f.hash,Some(f.size),&mut buffer)?;
  let row=lib::describe(&target)?;if row.error.is_some()||!lib::supports(&row,loader)||lib::version_compatibility(&row,mc)==Some(false)||!ids.is_disjoint(&row.ids)||row.ids.contains("venbu_core"){return Err("Incompatible or duplicate JAR; no files changed".into())}ids.extend(row.ids);files.push(target);
 }
 let now=lib::scan(dir)?;let snapshot=|rs:&[lib::ModFile]|rs.iter().map(|r|(r.name.clone(),r.ids.clone(),r.enabled)).collect::<Vec<_>>();if snapshot(&rows)!=snapshot(&now){return Err("Mods changed during installation".into())}
 let count=lib::install_new(stage.path(),&dst,&files)?;Ok(format!("{}: {count} JARs installed, {matched} identical files retained. Pack requests loader {} {}. Launcher loader version selection remains independent; verify runtime compatibility before playing.",p.name,p.loader,p.loader_version))
}
pub(super) fn menu(app:&mut App,ui:&mut egui::Ui,ctx:&egui::Context,loader:&'static str){ui.menu_button("Modpack Manager",|ui|{
 ui.small("Lokalne .mrpack: tylko paczki z wymaganymi JAR, bez overrides. Wersja loadera jest raportowana, nie instalowana automatycznie.");
 if ui.add_enabled(app.import_idle(),egui::Button::new("Podgląd .mrpack")).clicked(){if let Some(path)=rfd::FileDialog::new().add_filter("Modrinth pack",&["mrpack"]).pick_file(){let mc=app.cfg.mc.clone();app.operation(ctx,"Modpack preview…",move||preview(&path,&mc,loader).map_err(|e|e.to_string()));}}
 if ui.add_enabled(app.import_idle()&&loader!="vanilla",egui::Button::new("Zainstaluj .mrpack")).clicked(){if let Some(path)=rfd::FileDialog::new().add_filter("Modrinth pack",&["mrpack"]).pick_file(){let dir=app.cfg.active();let mc=app.cfg.mc.clone();app.operation(ctx,"Modpack installation…",move||install(&path,&dir,&mc,loader).map_err(|e|e.to_string()));}}
 });}
#[cfg(test)]mod tests{use super::*;#[test]fn validates_manifest(){let mut v=serde_json::json!({"formatVersion":1,"game":"minecraft","name":"test","dependencies":{"minecraft":"1.21.4","fabric-loader":"0.16.0"},"files":[{"path":"mods/a.jar","hashes":{"sha1":"a".repeat(40)},"downloads":["https://cdn.modrinth.com/data/a.jar"],"fileSize":100}]});assert_eq!(parse(&v,false).unwrap().files.len(),1);v["files"][0]["path"]="mods/../a.jar".into();assert!(parse(&v,false).is_err());v["files"][0]["path"]="mods/a.jar".into();v["files"][0]["downloads"][0]="https://cdn.modrinth.com.example.org/a.jar".into();assert!(parse(&v,false).is_err());}}
