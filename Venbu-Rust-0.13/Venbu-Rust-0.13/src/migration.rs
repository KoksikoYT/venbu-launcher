use std::{fs,io,path::{Path,PathBuf}};
const ROOTS:&[&str]=&["saves","mods","config","resourcepacks","shaderpacks","screenshots","options.txt","servers.dat"];
const MAX_BYTES:u64=16*1024*1024*1024;
const MAX_FILES:usize=150_000;
fn invalid(s:&str)->io::Error{io::Error::new(io::ErrorKind::InvalidInput,s)}
fn excluded(name:&str)->bool{
 let n=name.to_ascii_lowercase();
 ["token","account","credential","session","password","secret"].iter().any(|x|n.contains(x))||
 matches!(n.as_str(),"logs"|"crash-reports"|"webcache"|".git"|".env"|"launcher_profiles.json"|"launcher_settings.json"|"usercache.json"|"session.lock")||
 [".exe",".dll",".bat",".cmd",".ps1",".lnk",".vbs",".scr",".msi"].iter().any(|x|n.ends_with(x))
}
fn safe_meta(p:&Path)->io::Result<fs::Metadata>{
 let m=fs::symlink_metadata(p)?;
 if m.file_type().is_symlink(){return Err(invalid("Dowiązanie symboliczne"))}
 #[cfg(windows)]{use std::os::windows::fs::MetadataExt;if m.file_attributes()&0x400!=0{return Err(invalid("Reparse point"))}}
 Ok(m)
}
fn looks_like_game(p:&Path)->bool{
 safe_meta(p).is_ok_and(|m|m.is_dir())&&ROOTS.iter().any(|n|safe_meta(&p.join(n)).is_ok())
}
fn game_root(src:&Path)->io::Result<PathBuf>{
 if !safe_meta(src)?.is_dir(){return Err(invalid("Wybierz folder gry"))}
 if src.file_name().is_some_and(|n|n.to_string_lossy().eq_ignore_ascii_case("mods")){if let Some(parent)=src.parent(){if looks_like_game(parent){return parent.canonicalize()}}}
 if looks_like_game(src){return src.canonicalize()}
 let candidates=[".minecraft","minecraft","legacy-profile","legacy-profile/minecraft"].into_iter().map(|n|src.join(n)).filter(|p|looks_like_game(p)).collect::<Vec<_>>();
 match candidates.as_slice(){[p]=>p.canonicalize(),[]=>Err(invalid("Nie znaleziono danych gry. Wybierz folder zawierający saves, mods lub options.txt.")),_=>Err(invalid("Znaleziono kilka instancji. Wybierz konkretny folder gry."))}
}
fn copy(src:&Path,dst:&Path,depth:u8,files:&mut usize,bytes:&mut u64)->io::Result<()>{
 if excluded(&src.file_name().unwrap_or_default().to_string_lossy()){return Ok(())}
 if depth>40{return Err(invalid("Za głęboka struktura plików"))}
 let m=safe_meta(src)?;
 if m.is_dir(){fs::create_dir(dst)?;for e in fs::read_dir(src)?{let e=e?;copy(&e.path(),&dst.join(e.file_name()),depth+1,files,bytes)?;}}
 else if m.is_file(){
 if *files>=MAX_FILES||m.len()>MAX_BYTES.saturating_sub(*bytes){return Err(invalid("Przekroczono limit importu (16 GiB / 150 000 plików)"))}
 let mut input=fs::File::open(src)?;let mut output=fs::OpenOptions::new().write(true).create_new(true).open(dst)?;
 let limit=MAX_BYTES.saturating_sub(*bytes).min(m.len());let n=io::copy(&mut std::io::Read::take(&mut input,limit+1),&mut output)?;
 if n!=m.len()||n>limit{return Err(invalid("Plik zmienił się podczas importu"))}
 *files+=1;*bytes+=n;
 }else{return Err(invalid("Nieobsługiwany typ pliku"))}Ok(())
}
pub fn import(src:&Path,root:&Path)->Result<(usize,PathBuf),String>{
 let run=||->io::Result<(usize,PathBuf)>{
 // A selected version-specific subfolder under mods is also a valid import source.
 let chosen=if safe_meta(src).is_ok_and(|m|m.is_dir()){
  let mut selected=None;
  for ancestor in src.ancestors().skip(1).take(40){
   if !safe_meta(ancestor).is_ok_and(|m|m.is_dir()){return Err(invalid("Nieprawidłowy folder nadrzędny importu"))}
   if ancestor.file_name().is_some_and(|n|n.to_string_lossy().eq_ignore_ascii_case("mods")){
    if let Some(parent)=ancestor.parent(){if looks_like_game(parent){selected=Some((parent.canonicalize()?,src.canonicalize()?));}}break;
   }
  }selected
 }else{None};
 let src=if let Some((game,_))=&chosen{game.clone()}else{game_root(src)?};fs::create_dir_all(root)?;safe_meta(root)?;let root=root.canonicalize()?;
 if root.starts_with(&src)||src.starts_with(&root){return Err(invalid("Foldery nie mogą się zawierać"))}
 let stamp=std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_nanos();let dst=root.join(format!("import-{}-{stamp}",std::process::id()));let stage=root.join(format!(".import-stage-{}-{stamp}",std::process::id()));fs::create_dir(&stage)?;
 let result=(||->io::Result<(usize,PathBuf)>{let mut n=0;let mut bytes=0;for name in ROOTS{let p=if *name=="mods"{chosen.as_ref().map(|(_,p)|p.clone()).unwrap_or_else(||src.join(name))}else{src.join(name)};match fs::symlink_metadata(&p){Ok(_)=>copy(&p,&stage.join(name),0,&mut n,&mut bytes)?,Err(e) if e.kind()==io::ErrorKind::NotFound=>{},Err(e)=>return Err(e)}}if dst.exists(){return Err(invalid("Folder importu już istnieje"))}fs::rename(&stage,&dst)?;Ok((n,dst.clone()))})();
 if result.is_err(){let _=fs::remove_dir_all(&stage);}result
 };run().map_err(|e|e.to_string())
}
#[cfg(test)]mod tests{use super::*;#[test]fn allowlist_and_nested_game(){let root=std::env::temp_dir().join(format!("venbu-import-test-{}",std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()));let source=root.join("other");let game=source.join("minecraft");fs::create_dir_all(game.join("saves")).unwrap();fs::write(game.join("options.txt"),b"settings").unwrap();fs::write(game.join("launcher_accounts.json"),b"private").unwrap();let(n,dst)=import(&source,&root.join("imports")).unwrap();assert_eq!(n,1);assert!(dst.join("options.txt").exists());assert!(!dst.join("launcher_accounts.json").exists());fs::remove_dir_all(root).unwrap();}}

// Recover existing imports without copying or deleting them.
pub fn previous_imports(root:&Path)->Vec<PathBuf>{let mut out=Vec::new();if let Ok(entries)=fs::read_dir(root){for e in entries.flatten().take(1000){let p=e.path();if e.file_name().to_string_lossy().starts_with("import-")&&looks_like_game(&p){if let Ok(p)=p.canonicalize(){out.push(p)}}}}out.sort();out}
#[cfg(test)]mod integration_tests{use super::*;#[test]fn imported_mods_visible_and_pack_merge(){use std::io::Write;let root=std::env::temp_dir().join(format!("venbu-import-mods-{}",std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()));let source=root.join("other");fs::create_dir_all(source.join("mods")).unwrap();let jar=|p:&Path,id:&str|{let mut z=zip::ZipWriter::new(fs::File::create(p).unwrap());z.start_file("fabric.mod.json",zip::write::SimpleFileOptions::default()).unwrap();z.write_all(&serde_json::to_vec(&serde_json::json!({"id":id,"version":"1"})).unwrap()).unwrap();z.finish().unwrap();};jar(&source.join("mods/imported.jar"),"imported");let (_,dst)=import(&source.join("mods"),&root.join("imports")).unwrap();assert_eq!(crate::mod_library::scan(&dst).unwrap().len(),1);assert_eq!(previous_imports(&root.join("imports")),vec![dst.clone()]);let stage=root.join("stage");fs::create_dir(&stage).unwrap();jar(&stage.join("fps.jar"),"fps");crate::mod_library::install_new(&stage,&dst.join("mods"),&[stage.join("fps.jar")]).unwrap();let rows=crate::mod_library::scan(&dst).unwrap();assert_eq!(rows.len(),2);assert!(rows.iter().all(|r|r.enabled));fs::remove_dir_all(root).unwrap();}}

#[cfg(test)]mod polish_tests{use super::*;#[test]fn incomplete_staging_is_not_discovered(){let d=tempfile::tempdir().unwrap();let stage=d.path().join(".import-stage-test");fs::create_dir_all(stage.join("mods")).unwrap();fs::write(stage.join("mods/a.jar"),b"partial").unwrap();assert!(previous_imports(d.path()).is_empty());let complete=d.path().join("import-complete");fs::rename(stage,&complete).unwrap();assert_eq!(previous_imports(d.path()),vec![complete.canonicalize().unwrap()]);}#[test]fn deep_mod_folder_and_session_lock(){let root=std::env::temp_dir().join(format!("venbu-polish-import-{}",std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()));let game=root.join("game");let chosen=game.join("mods/a/b/c/d/e/f");fs::create_dir_all(&chosen).unwrap();fs::create_dir_all(game.join("saves/world")).unwrap();fs::write(chosen.join("a.jar"),b"mod").unwrap();fs::write(game.join("mods/other.jar"),b"other").unwrap();fs::write(game.join("saves/world/session.lock"),b"lock").unwrap();let (_,dst)=import(&chosen,&root.join("imports")).unwrap();assert!(dst.join("mods/a.jar").is_file());assert!(!dst.join("mods/other.jar").exists());assert!(!dst.join("saves/world/session.lock").exists());fs::remove_dir_all(root).unwrap();}}
