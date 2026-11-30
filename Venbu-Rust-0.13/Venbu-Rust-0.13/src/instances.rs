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
 if let Some(base)=name.strip_suffix(".jar.disabled"){if base.is_empty(){return Err(invalid("Nieprawidłowa nazwa moda"))}return Ok(format!("{base}.jar"))}
 if name.ends_with(".jar")&&name.len()>4{return Ok(format!("{name}.disabled"))}
 Err(invalid("Wybierz plik JAR lub JAR.disabled"))
}
pub fn toggle_mod(dir:&Path,path:&Path)->R<PathBuf>{
 let root=dir.join("mods");safe(&root)?;
 if !safe(path)?.is_file(){return Err(invalid("To nie jest plik"))}
 let root=root.canonicalize()?;let src=path.canonicalize()?;
 if src.parent()!=Some(root.as_path()){return Err(invalid("Plik nie należy do aktywnego folderu mods"))}
 let name=src.file_name().and_then(|s|s.to_str()).ok_or_else(||invalid("Nieprawidłowa nazwa"))?;
 let dest=root.join(toggle_name(name)?);
 // create_new reserves the destination, never overwrite a second mod.
 let mut target=fs::OpenOptions::new().write(true).create_new(true).open(&dest)?;
 let result=(||->R<()>{io::copy(&mut fs::File::open(&src)?,&mut target)?;target.sync_all()?;drop(target);fs::remove_file(&src)?;Ok(())})();
 if result.is_err(){let _=fs::remove_file(&dest);}result?;Ok(dest)
}
fn copy_file(src:&Path,dst:&Path)->R<()>{
 if !safe(src)?.is_file(){return Err(invalid("Nie jest zwykłym plikiem"))}
 let mut output=fs::OpenOptions::new().write(true).create_new(true).open(dst)?;io::copy(&mut fs::File::open(src)?,&mut output)?;Ok(())
}
pub fn backup(dir:&Path,root:&Path)->R<PathBuf>{
 safe(dir)?;fs::create_dir_all(root)?;safe(root)?;
 let dir=dir.canonicalize()?;let root=root.canonicalize()?;
 if root.starts_with(&dir)||dir.starts_with(&root){return Err(invalid("Foldery nie mogą się zawierać"))}
 let dst=root.join(format!("backup-{}-{}",std::process::id(),stamp()));fs::create_dir(&dst)?;
 let result=(||->R<()>{
  for name in ["options.txt","options.venbu-backup.txt","servers.dat"]{let p=dir.join(name);if p.exists(){copy_file(&p,&dst.join(name))?;}}
  let mods=dir.join("mods");
  if mods.exists(){safe(&mods)?;fs::create_dir(dst.join("mods"))?;for entry in fs::read_dir(mods)?{let e=entry?;let n=e.file_name();let nstr=n.to_string_lossy();if nstr.ends_with(".jar")||nstr.ends_with(".jar.disabled"){copy_file(&e.path(),&dst.join("mods").join(n))?;}}}
  Ok(())
 })();if result.is_err(){let _=fs::remove_dir_all(&dst);}result?;Ok(dst)
}
#[cfg(test)]mod tests{use super::*;#[test]fn reversible_names(){assert_eq!(toggle_name("a.jar").unwrap(),"a.jar.disabled");assert_eq!(toggle_name("a.jar.disabled").unwrap(),"a.jar");assert!(toggle_name("a.exe").is_err());}#[test]fn toggle_never_overwrites(){let root=std::env::temp_dir().join(format!("venbu-test-{}",stamp()));let dir=root.join("mods");fs::create_dir_all(&dir).unwrap();let a=dir.join("a.jar");let b=dir.join("a.jar.disabled");fs::write(&a,b"first").unwrap();fs::write(&b,b"second").unwrap();assert!(toggle_mod(&root,&a).is_err());assert_eq!(fs::read(&a).unwrap(),b"first");assert_eq!(fs::read(&b).unwrap(),b"second");fs::remove_dir_all(root).unwrap();}}
