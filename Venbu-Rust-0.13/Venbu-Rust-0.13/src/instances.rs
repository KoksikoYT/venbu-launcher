use std::{fs,io,path::{Path,PathBuf},time::{SystemTime,UNIX_EPOCH}};
type R<T>=io::Result<T>;
fn invalid(s:&str)->io::Error{io::Error::new(io::ErrorKind::InvalidInput,s)}
fn stamp()->u128{SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_nanos()}
fn safe(p:&Path)->R<fs::Metadata>{
 let m=fs::symlink_metadata(p)?;
 if m.file_type().is_symlink(){return Err(invalid("Dowiązanie symboliczne"))}
 #[cfg(windows)]{use std::os::windows::fs::MetadataExt;if m.file_attributes()&0x400!=0{return Err(invalid("Reparse point"))}}
 Ok(m)
}
pub fn create(root:&Path)->R<PathBuf>{fs::create_dir_all(root)?;safe(root)?;let p=root.join(format!("instance-{}-{}",std::process::id(),stamp()));fs::create_dir(&p)?;Ok(p)}
fn toggle_name(name:&str)->R<String>{
 if let Some(base)=crate::mod_library::disabled_base(name){if base.len()<=4{return Err(invalid("Nieprawidłowa nazwa moda"))}return Ok(base.to_owned())}
 if crate::mod_library::active_name(name)&&name.len()>4{return Ok(format!("{name}.disabled"))}
 Err(invalid("Wybierz plik JAR lub JAR.disabled"))
}
#[cfg(windows)]
fn move_without_replace(src:&Path,dst:&Path)->R<()>{
 use std::os::windows::ffi::OsStrExt;
 #[link(name="kernel32")]
 extern "system" {fn MoveFileExW(existing:*const u16,new:*const u16,flags:u32)->i32;}
 let src:Vec<u16>=src.as_os_str().encode_wide().chain(std::iter::once(0)).collect();
 let dst:Vec<u16>=dst.as_os_str().encode_wide().chain(std::iter::once(0)).collect();
 // Same directory; no REPLACE_EXISTING and no cross-volume copy.
 if unsafe{MoveFileExW(src.as_ptr(),dst.as_ptr(),0)}==0{return Err(io::Error::last_os_error())}Ok(())
}
pub fn toggle_mod(dir:&Path,path:&Path)->R<PathBuf>{
 let root=dir.join("mods");safe(&root)?;
 if !safe(path)?.is_file(){return Err(invalid("To nie jest plik"))}
 let root=root.canonicalize()?;let src=path.canonicalize()?;
 if !src.starts_with(&root)||src==root{return Err(invalid("Plik nie należy do folderu mods"))}
 let parent=src.parent().ok_or_else(||invalid("Brak folderu nadrzędnego"))?;for ancestor in path.ancestors(){safe(ancestor)?;if ancestor==dir.join("mods"){break;}}
 let name=src.file_name().and_then(|s|s.to_str()).ok_or_else(||invalid("Nieprawidłowa nazwa"))?;
 let dest=parent.join(toggle_name(name)?);
 #[cfg(windows)]
 {move_without_replace(&src,&dest)?;Ok(dest)}
 #[cfg(not(windows))]
 {
  // Retain the portable create-new fallback for non-Windows builds.
  let mut target=fs::OpenOptions::new().write(true).create_new(true).open(&dest)?;
  let result=(||->R<()>{let meta=safe(&src)?;let mut input=fs::File::open(&src)?;let n=io::copy(&mut std::io::Read::take(&mut input,meta.len().saturating_add(1)),&mut target)?;if n!=meta.len(){return Err(invalid("Plik zmienił się podczas przełączania"))}target.sync_all()?;drop(target);fs::remove_file(&src)?;Ok(())})();
  if result.is_err(){let _=fs::remove_file(&dest);}result?;Ok(dest)
 }
}
fn copy_file(src:&Path,dst:&Path)->R<()>{
 if !safe(src)?.is_file(){return Err(invalid("Nie jest zwykłym plikiem"))}
 let mut output=fs::OpenOptions::new().write(true).create_new(true).open(dst)?;io::copy(&mut fs::File::open(src)?,&mut output)?;Ok(())
}
fn backup_mods(src:&Path,dst:&Path,depth:u8,files:&mut usize,bytes:&mut u64)->R<()>{
 if depth>40||!safe(src)?.is_dir(){return Err(invalid("Nieprawidłowy folder kopii modów"))}
 fs::create_dir(dst)?;
 for entry in fs::read_dir(src)?{
  let e=entry?;let name=e.file_name();let path=e.path();let m=safe(&path)?;
  if m.is_dir(){backup_mods(&path,&dst.join(&name),depth+1,files,bytes)?;}
  else if m.is_file()&&(crate::mod_library::active_name(&name.to_string_lossy())||crate::mod_library::disabled_base(&name.to_string_lossy()).is_some()){
   snapshot_copy(&path,&dst.join(&name),depth+1,files,bytes)?;
  }
 }Ok(())
}
pub fn backup(dir:&Path,root:&Path)->R<PathBuf>{
 safe(dir)?;fs::create_dir_all(root)?;safe(root)?;
 let dir=dir.canonicalize()?;let root=root.canonicalize()?;
 if root.starts_with(&dir)||dir.starts_with(&root){return Err(invalid("Foldery nie mogą się zawierać"))}
 let dst=root.join(format!("backup-{}-{}",std::process::id(),stamp()));fs::create_dir(&dst)?;
 let result=(||->R<()>{
  for name in ["options.txt","options.venbu-backup.txt","servers.dat"]{let p=dir.join(name);if p.exists(){copy_file(&p,&dst.join(name))?;}}
  let mods=dir.join("mods");
  if mods.exists(){let mut files=0;let mut bytes=0;backup_mods(&mods,&dst.join("mods"),0,&mut files,&mut bytes)?;}
  Ok(())
 })();if result.is_err(){let _=fs::remove_dir_all(&dst);}result?;Ok(dst)
}
#[cfg(test)]mod tests{use super::*;#[test]fn reversible_names(){assert_eq!(toggle_name("a.jar").unwrap(),"a.jar.disabled");assert_eq!(toggle_name("a.jar.disabled").unwrap(),"a.jar");assert!(toggle_name("a.exe").is_err());}#[test]fn toggle_preserves_bytes_and_removes_old_name(){let d=tempfile::tempdir().unwrap();let mods=d.path().join("mods");fs::create_dir(&mods).unwrap();let src=mods.join("a.jar");fs::write(&src,b"jar contents").unwrap();let disabled=toggle_mod(d.path(),&src).unwrap();assert!(!src.exists());assert_eq!(fs::read(&disabled).unwrap(),b"jar contents");let restored=toggle_mod(d.path(),&disabled).unwrap();assert!(!disabled.exists());assert_eq!(fs::read(restored).unwrap(),b"jar contents");}#[test]fn toggle_never_overwrites(){let root=std::env::temp_dir().join(format!("venbu-test-{}",stamp()));let dir=root.join("mods");fs::create_dir_all(&dir).unwrap();let a=dir.join("a.jar");let b=dir.join("a.jar.disabled");fs::write(&a,b"first").unwrap();fs::write(&b,b"second").unwrap();assert!(toggle_mod(&root,&a).is_err());assert_eq!(fs::read(&a).unwrap(),b"first");assert_eq!(fs::read(&b).unwrap(),b"second");fs::remove_dir_all(root).unwrap();}}

const SNAPSHOT_MAX:u64=8*1024*1024*1024;
const SNAPSHOT_FILES:usize=100_000;
fn snapshot_copy(src:&Path,dst:&Path,depth:u8,files:&mut usize,bytes:&mut u64)->R<()>{
 if depth>40{return Err(invalid("Zbyt głęboka struktura kopii"))}
 let m=safe(src)?;
 if m.is_dir(){fs::create_dir(dst)?;for entry in fs::read_dir(src)?{let e=entry?;let n=e.file_name();let low=n.to_string_lossy().to_ascii_lowercase();if matches!(low.as_str(),"session.lock"|".git"|".env")||["token","credential","password","secret"].iter().any(|s|low.contains(s)){continue}snapshot_copy(&e.path(),&dst.join(n),depth+1,files,bytes)?;}}
 else if m.is_file(){
  if *files>=SNAPSHOT_FILES||m.len()>SNAPSHOT_MAX.saturating_sub(*bytes){return Err(invalid("Przekroczono limit kopii (8 GiB / 100 000 plików)"))}
  let mut input=fs::File::open(src)?;let mut output=fs::OpenOptions::new().write(true).create_new(true).open(dst)?;
  let limit=SNAPSHOT_MAX.saturating_sub(*bytes);let n=io::copy(&mut std::io::Read::take(&mut input,limit+1),&mut output)?;
  if n!=m.len()||n>limit{return Err(invalid("Plik zmienił się podczas kopiowania"))}
  *files+=1;*bytes+=n;
 }else{return Err(invalid("Niedozwolony typ pliku"))}Ok(())
}
pub fn snapshot(dir:&Path,root:&Path)->R<PathBuf>{
 safe(dir)?;fs::create_dir_all(root)?;safe(root)?;let dir=dir.canonicalize()?;let root=root.canonicalize()?;
 if root.starts_with(&dir)||dir.starts_with(&root){return Err(invalid("Foldery nie mogą się zawierać"))}
 let dst=root.join(format!("snapshot-{}-{}",std::process::id(),stamp()));fs::create_dir(&dst)?;
 let result=(||->R<()>{let mut files=0;let mut bytes=0;
 for name in ["saves","mods","config","resourcepacks","shaderpacks","options.txt","servers.dat"]{let src=dir.join(name);if src.exists(){snapshot_copy(&src,&dst.join(name),0,&mut files,&mut bytes)?;}}
 fs::write(dst.join("venbu-snapshot.txt"),format!("Files: {files}\nBytes: {bytes}\nRestore manually with Minecraft closed.\n"))?;Ok(())})();
 if result.is_err(){let _=fs::remove_dir_all(&dst);}result?;Ok(dst)
}
#[cfg(test)]mod snapshot_tests{use super::*;#[test]fn saves_and_settings(){let root=std::env::temp_dir().join(format!("venbu-snapshot-test-{}",stamp()));let game=root.join("game");fs::create_dir_all(game.join("saves/world")).unwrap();fs::write(game.join("saves/world/level.dat"),b"world").unwrap();fs::write(game.join("saves/world/session.lock"),b"lock").unwrap();fs::write(game.join("accounts.json"),b"private").unwrap();let p=snapshot(&game,&root.join("backups")).unwrap();assert_eq!(fs::read(p.join("saves/world/level.dat")).unwrap(),b"world");assert!(!p.join("accounts.json").exists());assert!(!p.join("saves/world/session.lock").exists());fs::remove_dir_all(root).unwrap();}}

#[cfg(test)]mod polish_tests{use super::*;#[test]fn backup_preserves_nested_and_disabled_mods(){let root=std::env::temp_dir().join(format!("venbu-polish-backup-{}",stamp()));let game=root.join("game");let mods=game.join("mods/1.21.4");fs::create_dir_all(&mods).unwrap();fs::write(mods.join("a.JAR.OFF"),b"mod").unwrap();fs::write(mods.join("readme.txt"),b"note").unwrap();let p=backup(&game,&root.join("backups")).unwrap();assert_eq!(fs::read(p.join("mods/1.21.4/a.JAR.OFF")).unwrap(),b"mod");assert!(!p.join("mods/1.21.4/readme.txt").exists());fs::remove_dir_all(root).unwrap();}}

#[cfg(test)]mod nested_toggle_tests{
 use super::*;
 #[test]fn toggle_never_flattens_subfolder(){
  let d=tempfile::tempdir().unwrap();let dir=d.path().join("mods/1.21.4/extra");
  fs::create_dir_all(&dir).unwrap();let p=dir.join("p.jar");fs::write(&p,b"mod").unwrap();
  let disabled=toggle_mod(d.path(),&p).unwrap();assert_eq!(disabled.file_name().unwrap(),"p.jar.disabled");
  assert!(dir.join("p.jar.disabled").exists());assert!(!d.path().join("mods/p.jar.disabled").exists());
  let restored=toggle_mod(d.path(),&disabled).unwrap();assert_eq!(fs::read(restored).unwrap(),b"mod");
 }
}
