use std::{fs,path::{Path,PathBuf}};
pub fn discover()->Vec<(String,PathBuf)>{
 let Some(appdata)=std::env::var_os("APPDATA").map(PathBuf::from)else{return vec![]};
 let mut candidates=vec![("Minecraft".to_owned(),appdata.join(".minecraft")),("Lunar Client".to_owned(),std::env::var_os("USERPROFILE").map(PathBuf::from).unwrap_or_default().join(".lunarclient").join("offline"))];
 for (name,root) in [("Prism Launcher",appdata.join("PrismLauncher/instances")),("MultiMC",appdata.join("MultiMC/instances")),("Modrinth",appdata.join("com.modrinth.theseus/profiles")),("CurseForge",std::env::var_os("USERPROFILE").map(PathBuf::from).unwrap_or_default().join("curseforge/minecraft/Instances"))]{
  if let Ok(entries)=fs::read_dir(root){for entry in entries.flatten().take(64){let p=entry.path();for sub in [p.clone(),p.join(".minecraft"),p.join("minecraft")]{candidates.push((name.to_owned(),sub));}}}
 }
 let mut seen=std::collections::BTreeSet::new();candidates.into_iter().filter_map(|(name,p)|{if !looks_like_game(&p){return None}let p=p.canonicalize().ok()?;seen.insert(p.clone()).then_some((name,p))}).take(128).collect()
}
fn looks_like_game(p:&Path)->bool{crate::mod_library::plain(p).is_ok_and(|m|m.is_dir())&&["mods","saves","options.txt"].iter().any(|n|p.join(n).exists())}

pub fn export_settings(dir:&Path,root:&Path)->std::io::Result<PathBuf>{
 use std::io::{Read,Write};
 fs::create_dir_all(root)?;let root=root.canonicalize()?;let dir=dir.canonicalize()?;
 if root.starts_with(&dir)||dir.starts_with(&root){return Err(std::io::Error::new(std::io::ErrorKind::InvalidInput,"Choose a separate backup folder"))}
 let stage=tempfile::Builder::new().prefix("venbu-settings-").tempdir_in(&root)?;
 for name in ["options.txt","optionsof.txt","optionsshaders.txt"]{
  let src=dir.join(name);if !src.exists(){continue}
  let meta=crate::mod_library::plain(&src).map_err(|_|std::io::ErrorKind::InvalidData)?;
  if !meta.is_file()||meta.len()>2*1024*1024{return Err(std::io::ErrorKind::InvalidData.into())}
  let mut bytes=Vec::new();fs::File::open(src)?.take(2*1024*1024+1).read_to_end(&mut bytes)?;
  if bytes.len()>2*1024*1024{return Err(std::io::ErrorKind::InvalidData.into())}
  let mut out=fs::OpenOptions::new().write(true).create_new(true).open(stage.path().join(name))?;out.write_all(&bytes)?;out.sync_all()?;
 }
 Ok(stage.keep())
}
#[cfg(test)]mod tests{use super::*;#[test]fn export_only_game_settings(){let d=tempfile::tempdir().unwrap();let game=d.path().join("game");let backup=d.path().join("backup");fs::create_dir(&game).unwrap();fs::write(game.join("options.txt"),b"fov:0.5").unwrap();fs::write(game.join("accounts.json"),b"private").unwrap();let out=export_settings(&game,&backup).unwrap();assert_eq!(fs::read(out.join("options.txt")).unwrap(),b"fov:0.5");assert!(!out.join("accounts.json").exists());}}

const SETTINGS_FILES:[&str;3]=["options.txt","optionsof.txt","optionsshaders.txt"];
fn invalid(message:&str)->std::io::Error{std::io::Error::new(std::io::ErrorKind::InvalidData,message)}
fn regular_bytes(p:&Path)->std::io::Result<Vec<u8>>{
 use std::io::Read;let meta=crate::mod_library::plain(p).map_err(|_|invalid("Not a regular settings file"))?;
 if !meta.is_file()||meta.len()>2*1024*1024{return Err(invalid("Invalid settings file size"))}
 let mut bytes=Vec::new();fs::File::open(p)?.take(2*1024*1024+1).read_to_end(&mut bytes)?;
 if bytes.len()>2*1024*1024||std::str::from_utf8(&bytes).is_err()||bytes.contains(&0){return Err(invalid("Settings must be bounded UTF-8 text"))}Ok(bytes)
}
pub fn restore_settings(dir:&Path,source:&Path)->std::io::Result<PathBuf>{
 use std::io::Write;
 fs::create_dir_all(dir)?;let dir=dir.canonicalize()?;let source=source.canonicalize()?;
 if dir.starts_with(&source)||source.starts_with(&dir){return Err(invalid("Choose an independent backup folder"))}
 let mut pending=Vec::new();
 for name in SETTINGS_FILES{
  let src=source.join(name);match fs::symlink_metadata(&src){Ok(_)=>{},Err(e) if e.kind()==std::io::ErrorKind::NotFound=>continue,Err(e)=>return Err(e)}
  let bytes=regular_bytes(&src)?;
  let dest=dir.join(name);let old=match fs::symlink_metadata(&dest){Ok(_)=>Some(regular_bytes(&dest)?),Err(e) if e.kind()==std::io::ErrorKind::NotFound=>None,Err(e)=>return Err(e)};
  let mut tmp=tempfile::NamedTempFile::new_in(&dir)?;tmp.write_all(&bytes)?;tmp.as_file().sync_all()?;pending.push((dest,old,tmp));
 }
 if pending.is_empty(){return Err(invalid("No supported settings found"))}
 let backup=tempfile::Builder::new().prefix("venbu-settings-before-restore-").tempdir_in(&dir)?;
 for (dest,old,_) in &pending{if let Some(bytes)=old{let mut f=fs::OpenOptions::new().create_new(true).write(true).open(backup.path().join(dest.file_name().ok_or_else(||invalid("Invalid name"))?))?;f.write_all(bytes)?;f.sync_all()?;}}
 let backup=backup.keep();
 let mut applied=Vec::<(PathBuf,Option<Vec<u8>>)>::new();
 for(dest,old,tmp) in pending{
  if let Err(e)=tmp.persist(&dest){
   let mut failed=false;for(path,bytes) in applied.into_iter().rev(){let result=(||->std::io::Result<()>{if let Some(bytes)=bytes{let mut temp=tempfile::NamedTempFile::new_in(&dir)?;temp.write_all(&bytes)?;temp.as_file().sync_all()?;temp.persist(&path)?;}else{fs::remove_file(&path)?;}Ok(())})();failed|=result.is_err();}
   return Err(invalid(&format!("Restore failed: {}. Rollback incomplete: {failed}. Backup: {}",e.error,backup.display())))
  }
  applied.push((dest,old));
 }
 Ok(backup)
}
#[cfg(test)]mod restore_tests{use super::*;#[test]fn restores_and_preserves_previous(){let d=tempfile::tempdir().unwrap();let game=d.path().join("game");let src=d.path().join("export");fs::create_dir(&game).unwrap();fs::create_dir(&src).unwrap();fs::write(game.join("options.txt"),b"fov:0.5").unwrap();fs::write(src.join("options.txt"),b"fov:0.9").unwrap();fs::write(src.join("accounts.json"),b"private").unwrap();let backup=restore_settings(&game,&src).unwrap();assert_eq!(fs::read(game.join("options.txt")).unwrap(),b"fov:0.9");assert_eq!(fs::read(backup.join("options.txt")).unwrap(),b"fov:0.5");assert!(!game.join("accounts.json").exists());}#[test]fn malformed_export_does_not_change_game(){let d=tempfile::tempdir().unwrap();let game=d.path().join("game");let src=d.path().join("export");fs::create_dir(&game).unwrap();fs::create_dir(&src).unwrap();fs::write(game.join("options.txt"),b"old").unwrap();fs::write(src.join("options.txt"),b"new").unwrap();fs::write(src.join("optionsof.txt"),[0,255]).unwrap();assert!(restore_settings(&game,&src).is_err());assert_eq!(fs::read(game.join("options.txt")).unwrap(),b"old");}}
