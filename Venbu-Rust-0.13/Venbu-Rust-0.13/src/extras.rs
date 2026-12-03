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
