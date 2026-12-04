//! Local resource and shader ZIP manager. Never executes, extracts or overwrites archives.
use super::{App,egui};
use std::{fs,io::{Read,Write},path::Path};
type R<T>=Result<T,Box<dyn std::error::Error>>;
const MAX:u64=512*1024*1024;
#[derive(Clone,Copy)]pub(crate) enum Kind{Resource,Shader}
impl Kind{fn folder(self)->&'static str{match self{Self::Resource=>"resourcepacks",Self::Shader=>"shaderpacks"}}}
pub(crate) fn validate(path:&Path,kind:Kind)->R<()>{
 if !crate::mod_library::plain(path).is_ok_and(|m|m.is_file()&&m.len()>0&&m.len()<=MAX){return Err("ZIP file exceeds limits or is not a regular file".into())}
 let mut zip=zip::ZipArchive::new(fs::File::open(path)?)?;
 if zip.len()==0||zip.len()>25000{return Err("Invalid ZIP entry count".into())}
 let mut recognized=false;let mut total=0u64;let mut seen=std::collections::BTreeSet::new();
 for i in 0..zip.len(){let mut f=zip.by_index(i)?;let name=f.name()?.trim_end_matches('/').to_owned();if name.is_empty()||name.contains('\\')||name.contains(':')||name.split('/').any(|p|p.is_empty()||p=="."||p=="..")||f.unix_mode().is_some_and(|m|m&0o170000==0o120000){return Err("Unsafe ZIP entry".into())}if !seen.insert(name.to_ascii_lowercase()){return Err("Duplicate ZIP entry".into())}total=total.checked_add(f.size()).ok_or("Archive size overflow")?;if total>2*1024*1024*1024{return Err("Uncompressed archive exceeds limit".into())}
  match kind{Kind::Resource if name=="pack.mcmeta"&&!f.is_dir()=>{if f.size()>65536{return Err("Pack metadata too large".into())}let mut b=Vec::new();(&mut f).take(65537).read_to_end(&mut b)?;if b.len()>65536{return Err("Pack metadata too large".into())}let v:serde_json::Value=serde_json::from_slice(&b)?;recognized=v["pack"].is_object();},Kind::Shader if name.starts_with("shaders/")&&!f.is_dir()=>recognized=true,_=>{}}
 }
 if !recognized{return Err("Archive does not contain expected Minecraft pack structure".into())}Ok(())
}
fn install(dir:&Path,source:&Path,kind:Kind)->R<String>{
 crate::guardian::ensure_game_stopped(dir)?;if !crate::mod_sets::owned_instance(dir,&crate::base()){return Err("Select a Venbu-owned instance".into())}
 let name=source.file_name().and_then(|n|n.to_str()).ok_or("Invalid ZIP name")?;crate::engine::safe_mod_filename(name)?;if !name.to_ascii_lowercase().ends_with(".zip"){return Err("Select a ZIP archive".into())}
 validate(source,kind)?;let dst=dir.join(kind.folder());fs::create_dir_all(&dst)?;if !crate::mod_library::plain(&dst)?.is_dir(){return Err("Invalid pack directory".into())}
 let mut tmp=tempfile::NamedTempFile::new_in(&dst)?;let mut input=fs::File::open(source)?.take(MAX+1);let n=std::io::copy(&mut input,&mut tmp)?;if n>MAX{return Err("Pack too large".into())}tmp.flush()?;tmp.as_file().sync_all()?;validate(tmp.path(),kind)?;tmp.persist_noclobber(dst.join(name))?;Ok(format!("Imported {name}. Activate it in Minecraft; shaders require a compatible shader mod."))
}
fn inventory(dir:&Path,kind:Kind)->R<String>{let dst=dir.join(kind.folder());if !dst.exists(){return Ok("No packs installed.".into())}if !crate::mod_library::plain(&dst)?.is_dir(){return Err("Invalid pack directory".into())}let mut names=Vec::new();for entry in fs::read_dir(dst)?.take(1000){let e=entry?;if crate::mod_library::plain(&e.path()).is_ok_and(|m|m.is_file()||m.is_dir()){names.push(e.file_name().to_string_lossy().chars().take(180).collect::<String>());}}names.sort();Ok(format!("{} entries\n{}",names.len(),names.join("\n")))}
pub fn show(app:&mut App,ui:&mut egui::Ui,ctx:&egui::Context){for(kind,title)in[(Kind::Resource,"Paczki zasobów"),(Kind::Shader,"Shadery")]{super::ui_shell::panel(ui,|ui|{ui.heading(super::tr(title));ui.label(super::tr("Instalacja lokalnych ZIP bez nadpisywania. Aktywacja w ustawieniach Minecrafta."));ui.horizontal_wrapped(|ui|{
 if ui.add_enabled(app.import_idle(),egui::Button::new(super::tr("Dodaj ZIP"))).clicked(){if let Some(source)=rfd::FileDialog::new().add_filter("ZIP",&["zip"]).pick_file(){let dir=app.cfg.active();app.operation(ctx,"Import pack…",move||install(&dir,&source,kind).map_err(|e|e.to_string()));}}
 if ui.add_enabled(app.import_idle(),egui::Button::new(super::tr("Lista paczek"))).clicked(){let dir=app.cfg.active();app.operation(ctx,"Read packs…",move||inventory(&dir,kind).map_err(|e|e.to_string()));}
 if ui.button(super::tr("Otwórz folder")).clicked(){app.status=super::ui_shell::open_folder(&app.cfg.active().join(kind.folder())).unwrap_or_else(|e|e);}
 });});ui.add_space(8.);}}
#[cfg(test)]mod tests{use super::*;#[test]fn verifies_expected_structure(){let d=tempfile::tempdir().unwrap();let p=d.path().join("pack.zip");let mut z=zip::ZipWriter::new(fs::File::create(&p).unwrap());z.start_file("pack.mcmeta",zip::write::SimpleFileOptions::default()).unwrap();z.write_all(br#"{"pack":{"pack_format":46,"description":"Test"}}"#).unwrap();z.finish().unwrap();assert!(validate(&p,Kind::Resource).is_ok());assert!(validate(&p,Kind::Shader).is_err());}}
