//! Stable release checks and verified, non-executing downloads.
use std::{fs,io::{Read,Seek,Write},path::{Path,PathBuf},time::Duration};
use sha2::{Digest,Sha256};
use serde_json::Value;
type R<T>=Result<T,Box<dyn std::error::Error>>;
const API:&str="https://api.github.com/repos/MrVengance/venbu-launcher/releases/latest";
const DOWNLOAD_ROOT:&str="https://github.com/MrVengance/venbu-launcher/releases/download/";
const ASSET:&str="venbu-windows-x64.zip";
const LIMIT:u64=128*1024*1024;
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct Update{pub tag:String,url:String,digest:String,size:u64}
fn version(raw:&str)->Option<(u32,u32,u32)>{
 let s=raw.strip_prefix('v').unwrap_or(raw);
 let parts=s.split('.').collect::<Vec<_>>();
 if parts.len()!=3||parts.iter().any(|p|p.is_empty()||p.len()>1&&p.starts_with('0')||!p.bytes().all(|b|b.is_ascii_digit())){return None}
 Some((parts[0].parse().ok()?,parts[1].parse().ok()?,parts[2].parse().ok()?))
}
fn client()->R<reqwest::blocking::Client>{
 Ok(reqwest::blocking::Client::builder().user_agent(concat!("VenbuLauncher/",env!("CARGO_PKG_VERSION"))).connect_timeout(Duration::from_secs(10)).timeout(Duration::from_secs(180)).redirect(reqwest::redirect::Policy::custom(|a|{
 if a.previous().len()>=6{return a.error("Too many redirects")}
 if a.url().scheme()=="https"&&matches!(a.url().host_str(),Some("github.com"|"api.github.com"|"release-assets.githubusercontent.com"|"objects.githubusercontent.com")){a.follow()}else{a.error("Unexpected update redirect")}
 })).build()?)
}
fn parse_release(v:&Value,current:&str)->R<Option<Update>>{
 if v["draft"]!=false||v["prerelease"]!=false{return Err("Wydanie nie jest stabilne".into())}
 let tag=v["tag_name"].as_str().ok_or("Brak wersji wydania")?;
 let latest=version(tag).ok_or("Nieobsługiwany format wersji")?;
 if latest<=version(current).ok_or("Invalid current version")?{return Ok(None)}
 let a=v["assets"].as_array().and_then(|a|a.iter().find(|a|a["name"]==ASSET)).ok_or("Brak pakietu Windows w wydaniu")?;
 let expected=format!("{DOWNLOAD_ROOT}{tag}/{ASSET}");
 if a["browser_download_url"].as_str()!=Some(expected.as_str()){return Err("Nieprawidłowy adres aktualizacji".into())}
 let digest=a["digest"].as_str().and_then(|s|s.strip_prefix("sha256:")).filter(|s|s.len()==64&&s.bytes().all(|b|b.is_ascii_hexdigit())).ok_or("Brak prawidłowej sumy SHA-256 wydania")?.to_ascii_lowercase();
 let size=a["size"].as_u64().filter(|n|*n>0&&*n<=LIMIT).ok_or("Nieprawidłowy rozmiar pakietu")?;
 Ok(Some(Update{tag:tag.to_owned(),url:expected,digest,size}))
}
pub fn check()->R<Option<Update>>{
 let response=client()?.get(API).header("Accept","application/vnd.github+json").send()?;
 if response.status()==reqwest::StatusCode::NOT_FOUND{return Err("Brak publicznego wydania Venbu lub repozytorium jest prywatne".into())}
 let mut bytes=Vec::new();response.error_for_status()?.take(2*1024*1024+1).read_to_end(&mut bytes)?;
 if bytes.len()>2*1024*1024{return Err("Metadane wydania są za duże".into())}
 parse_release(&serde_json::from_slice(&bytes)?,env!("CARGO_PKG_VERSION"))
}
fn verify_copy(input:&mut impl Read,output:&mut impl Write,size:u64,digest:&str)->R<()>{
 let mut hasher=Sha256::new();let mut total=0u64;let mut buf=[0u8;65536];
 loop{let n=input.read(&mut buf)?;if n==0{break}total+=n as u64;if total>size||total>LIMIT{return Err("Pakiet przekracza deklarowany rozmiar".into())}hasher.update(&buf[..n]);output.write_all(&buf[..n])?;}
 if total!=size||format!("{:x}",hasher.finalize())!=digest{return Err("Weryfikacja pakietu nie powiodła się".into())}
 Ok(())
}
pub fn download(update:&Update,dir:&Path)->R<PathBuf>{
 fs::create_dir_all(dir)?;
 let dest=dir.join(format!("venbu-{}-windows-x64.zip",update.tag));
 match fs::symlink_metadata(&dest){Ok(_)=>{if !plain_meta(&dest)?.is_file(){return Err("Nieprawidłowy plik aktualizacji".into())}if verify_copy(&mut fs::File::open(&dest)?,&mut std::io::sink(),update.size,&update.digest).is_ok(){return Ok(dest)}},Err(e) if e.kind()==std::io::ErrorKind::NotFound=>{},Err(e)=>return Err(e.into())}
 let client=client()?;
 for attempt in 0..3{
  let result=(||->R<()>{let mut response=client.get(&update.url).send()?.error_for_status()?;publish_download(update,dir,&dest,&mut response)})();
  match result{Ok(())=>return Ok(dest),Err(e) if attempt<2&&crate::engine::retryable_transfer(e.as_ref())=>std::thread::sleep(Duration::from_millis(500*(attempt+1))),Err(e)=>return Err(e)}
 }
 Err("Update retries exhausted".into())
}
fn publish_download(update:&Update,dir:&Path,dest:&Path,input:&mut impl Read)->R<()>{
 let mut file=tempfile::Builder::new().prefix(".venbu-update-").suffix(".part").tempfile_in(dir)?;
 verify_copy(input,&mut file,update.size,&update.digest)?;file.as_file().sync_all()?;
 match fs::symlink_metadata(dest){Ok(_)=>{if !plain_meta(dest)?.is_file(){return Err("Nieprawidłowy plik aktualizacji".into())}},Err(e) if e.kind()==std::io::ErrorKind::NotFound=>{},Err(e)=>return Err(e.into())}
 // Replace a damaged cache entry only after the new bytes pass verification.
 file.persist(dest)?;Ok(())
}
#[cfg(test)]
mod tests{
 use super::*;
 fn release()->Value{serde_json::json!({"tag_name":"v0.19.0","draft":false,"prerelease":false,"assets":[{"name":ASSET,"browser_download_url":format!("{DOWNLOAD_ROOT}v0.19.0/{ASSET}"),"digest":format!("sha256:{}","a".repeat(64)),"size":42}]})}
 #[test]fn numeric_versions(){assert!(version("v0.10.0")>version("0.9.9"));assert!(version("v0.19.0-beta").is_none());assert!(version("v../0.1").is_none());assert!(version("00.1.0").is_none());}
 #[test]fn stable_release(){assert!(parse_release(&release(),"0.18.0").unwrap().is_some());assert!(parse_release(&release(),"0.19.0").unwrap().is_none());}
 #[test]fn refuses_untrusted_asset(){let mut v=release();v["assets"][0]["browser_download_url"]=serde_json::json!("https://example.com/a.zip");assert!(parse_release(&v,"0.18.0").is_err());let mut v=release();v["assets"][0]["digest"]=Value::Null;assert!(parse_release(&v,"0.18.0").is_err());let mut v=release();v["prerelease"]=true.into();assert!(parse_release(&v,"0.18.0").is_err());}
 #[test]fn verified_retry_preserves_old_cache_on_failure(){
 let d=tempfile::tempdir().unwrap();let dest=d.path().join("cached.zip");fs::write(&dest,b"damaged").unwrap();let data=b"correct";
 let update=Update{tag:"v1.0.6".into(),url:String::new(),digest:format!("{:x}",Sha256::digest(data)),size:data.len() as u64};
 assert!(publish_download(&update,d.path(),&dest,&mut &b"bad"[..]).is_err());assert_eq!(fs::read(&dest).unwrap(),b"damaged");
 publish_download(&update,d.path(),&dest,&mut &data[..]).unwrap();assert_eq!(fs::read(&dest).unwrap(),data);
 }
 #[test]fn verifies_bytes(){let data=b"venbu";let hash=format!("{:x}",Sha256::digest(data));let mut out=Vec::new();assert!(verify_copy(&mut &data[..],&mut out,5,&hash).is_ok());assert_eq!(out,data);assert!(verify_copy(&mut &data[..],&mut std::io::sink(),4,&hash).is_err());assert!(verify_copy(&mut &data[..],&mut std::io::sink(),5,&"0".repeat(64)).is_err());}
}

const MAX_UNPACKED:u64=256*1024*1024;
fn plain_meta(path:&Path)->R<fs::Metadata>{let m=fs::symlink_metadata(path)?;if m.file_type().is_symlink(){return Err("Niedozwolone dowiązanie aktualizacji".into())}#[cfg(windows)]{use std::os::windows::fs::MetadataExt;if m.file_attributes()&0x400!=0{return Err("Niedozwolony reparse point".into())}}Ok(m)}
fn allowed_entry(name:&str)->bool{
 if name=="venbu-launcher.exe"{return true}
 if let Some(v)=name.strip_prefix("core-versions/venbu-core-").and_then(|s|s.strip_suffix(".jar")){
  return !v.is_empty()&&v.len()<=40&&v.bytes().all(|b|b.is_ascii_alphanumeric()||matches!(b,b'.'|b'-'|b'_'))&&v!="."&&v!=".."
 }
 false
}
fn extract_package(input:impl Read+std::io::Seek,stage:&Path)->R<()>{
 let mut zip=zip::ZipArchive::new(input)?;
 if zip.len()>256{return Err("Za dużo plików w pakiecie".into())}
 let mut total=0u64;let mut has_exe=false;
 for i in 0..zip.len(){
  let mut entry=zip.by_index(i)?;let name=entry.name().to_owned();
  if entry.is_dir(){if name=="core-versions/"{continue}else{return Err("Nieznany katalog aktualizacji".into())}}
  if !allowed_entry(&name)||entry.unix_mode().is_some_and(|m|m&0o170000==0o120000){return Err("Niedozwolony plik aktualizacji".into())}
  total=total.checked_add(entry.size()).ok_or("Przekroczony rozmiar")?;
  if total>MAX_UNPACKED{return Err("Pakiet po rozpakowaniu jest za duży".into())}
  let path=stage.join(&name);fs::create_dir_all(path.parent().ok_or("Invalid parent")?)?;
  let mut out=fs::OpenOptions::new().write(true).create_new(true).open(&path)?;
  let limit=entry.size();let count=std::io::copy(&mut (&mut entry).take(limit+1),&mut out)?;
  if count!=limit{return Err("Nieprawidłowy rozmiar pliku".into())}
  out.sync_all()?;
  if name=="venbu-launcher.exe"{has_exe=true;}
 }
 if !has_exe{return Err("Pakiet nie zawiera launchera".into())}
 let mut mz=[0u8;2];fs::File::open(stage.join("venbu-launcher.exe"))?.read_exact(&mut mz)?;
 if mz!=*b"MZ"{return Err("Nieprawidłowy plik EXE".into())}
 Ok(())
}
// Keep a private, verified snapshot; large archives spill to a temporary file
// rather than allocating up to LIMIT bytes of RAM.
fn verified_archive(update:&Update,path:&Path)->R<tempfile::SpooledTempFile>{
 if !plain_meta(path)?.is_file(){return Err("Nieprawidłowy pakiet aktualizacji".into())}
 let mut snapshot=tempfile::spooled_tempfile(8*1024*1024);
 verify_copy(&mut fs::File::open(path)?,&mut snapshot,update.size,&update.digest)?;
 snapshot.rewind()?;Ok(snapshot)
}
pub fn install_side_by_side(update:&Update,downloads:&Path,root:&Path)->R<PathBuf>{
 let archive=download(update,downloads)?;
 let snapshot=verified_archive(update,&archive)?;
 fs::create_dir_all(root)?;
 if !plain_meta(root)?.is_dir(){return Err("Nieprawidłowy katalog aktualizacji".into())}
 let dst=root.join(&update.tag);
 if dst.exists(){verify_prepared(snapshot,&dst)?;return Ok(dst.join("venbu-launcher.exe"))}
 let stage=root.join(format!(".stage-{}-{}",std::process::id(),std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)?.as_nanos()));fs::create_dir(&stage)?;
 let r=(||->R<()>{extract_package(snapshot,&stage)?;fs::rename(&stage,&dst)?;Ok(())})();
 if r.is_err(){let _=fs::remove_dir_all(&stage);}r?;Ok(dst.join("venbu-launcher.exe"))
}
#[cfg(test)]mod install_tests{use super::*;#[test]fn allowlist(){assert!(allowed_entry("venbu-launcher.exe"));assert!(allowed_entry("core-versions/venbu-core-1.21.4.jar"));for name in ["../venbu-launcher.exe","core-versions/../evil.exe","core-versions/venbu-core-../../x.jar","anything.dll","C:/venbu-launcher.exe"]{assert!(!allowed_entry(name));}}}

fn verify_prepared(input:impl Read+std::io::Seek,root:&Path)->R<()>{
 if !plain_meta(root)?.is_dir(){return Err("Nieprawidłowa instalacja".into())}
 let core=root.join("core-versions");if core.exists()&&!plain_meta(&core)?.is_dir(){return Err("Nieprawidłowy katalog Core".into())}
 let mut archive=zip::ZipArchive::new(input)?;
 let mut expected=std::collections::BTreeSet::new();let mut total=0u64;
 if archive.len()>256{return Err("Za dużo plików w pakiecie".into())}
 for i in 0..archive.len(){let mut entry=archive.by_index(i)?;let name=entry.name().to_owned();if entry.is_dir(){if name=="core-versions/"{continue}else{return Err("Nieznany katalog aktualizacji".into())}}
 if !allowed_entry(&name)||entry.unix_mode().is_some_and(|m|m&0o170000==0o120000)||!expected.insert(name.clone()){return Err("Nieprawidłowy plik pakietu".into())}
 total=total.checked_add(entry.size()).ok_or("Przekroczony rozmiar")?;if total>MAX_UNPACKED{return Err("Pakiet po rozpakowaniu jest za duży".into())}
 let path=root.join(&name);let meta=plain_meta(&path)?;if !meta.is_file()||meta.len()!=entry.size(){return Err("Zmieniono przygotowaną aktualizację".into())}
 let mut actual=fs::File::open(path)?;let mut a=[0u8;65536];let mut b=[0u8;65536];let mut remaining=entry.size();while remaining>0{let n=remaining.min(a.len() as u64) as usize;entry.read_exact(&mut a[..n])?;actual.read_exact(&mut b[..n])?;if a[..n]!=b[..n]{return Err("Zmieniono przygotowaną aktualizację".into())}remaining-=n as u64;}
 }
 if !expected.contains("venbu-launcher.exe"){return Err("Brak launchera".into())}
 // Extra files beside an EXE could affect DLL loading. Reject them rather than running.
 for e in fs::read_dir(root)?{let e=e?;let n=e.file_name().to_string_lossy().into_owned();if n=="core-versions"&&e.file_type()?.is_dir(){for core in fs::read_dir(e.path())?{let core=core?;if !core.file_type()?.is_file()||!expected.contains(&format!("core-versions/{}",core.file_name().to_string_lossy())){return Err("Nieoczekiwany plik aktualizacji".into())}}}else if !e.file_type()?.is_file()||!expected.contains(&n){return Err("Nieoczekiwany plik aktualizacji".into())}}
 Ok(())
}

#[cfg(test)]mod package_regression_tests{
 use super::*;
 fn archive(entries:&[(&str,&[u8])])->Vec<u8>{
  let mut z=zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));for(name,data)in entries{z.start_file(*name,zip::write::SimpleFileOptions::default()).unwrap();z.write_all(data).unwrap();}z.finish().unwrap().into_inner()
 }
 fn temp()->PathBuf{let p=std::env::temp_dir().join(format!("venbu-package-test-{}-{}",std::process::id(),std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()));fs::create_dir(&p).unwrap();p}
 #[test]fn snapshot_remains_verified_after_source_changes(){
 let p=temp();let file=p.join("package.zip");let original=archive(&[("venbu-launcher.exe",b"MZfake")]);fs::write(&file,&original).unwrap();
 let update=Update{tag:"v1.0.6".into(),url:String::new(),digest:format!("{:x}",Sha256::digest(&original)),size:original.len() as u64};
 let snapshot=verified_archive(&update,&file).unwrap();fs::write(&file,b"tampered").unwrap();
 assert!(verified_archive(&update,&file).is_err());let stage=p.join("stage");fs::create_dir(&stage).unwrap();extract_package(snapshot,&stage).unwrap();assert_eq!(fs::read(stage.join("venbu-launcher.exe")).unwrap(),b"MZfake");fs::remove_dir_all(p).unwrap();
 }
 #[test]fn valid_layout_and_tamper(){let p=temp();let b=archive(&[("venbu-launcher.exe",b"MZfake"),("core-versions/venbu-core-1.21.4.jar",b"fake")]);extract_package(std::io::Cursor::new(&b),&p).unwrap();verify_prepared(std::io::Cursor::new(&b),&p).unwrap();fs::write(p.join("venbu-launcher.exe"),b"MZevil").unwrap();assert!(verify_prepared(std::io::Cursor::new(&b),&p).is_err());fs::remove_dir_all(p).unwrap();}
 #[test]fn rejects_unexpected_files(){let p=temp();let b=archive(&[("../escape.dll",b"bad"),("venbu-launcher.exe",b"MZfake")]);assert!(extract_package(std::io::Cursor::new(b),&p).is_err());assert!(fs::read_dir(&p).unwrap().next().is_none());fs::remove_dir_all(p).unwrap();}
 #[test]fn rejects_added_dll(){let p=temp();let b=archive(&[("venbu-launcher.exe",b"MZfake")]);extract_package(std::io::Cursor::new(&b),&p).unwrap();fs::write(p.join("extra.dll"),b"fake").unwrap();assert!(verify_prepared(std::io::Cursor::new(&b),&p).is_err());fs::remove_dir_all(p).unwrap();}
}

// Revalidate the exact release bytes and prepared directory immediately before a user-requested restart.
pub fn reverify_prepared(update:&Update,downloads:&Path,root:&Path)->R<PathBuf>{
 if !plain_meta(root)?.is_dir()||!plain_meta(downloads)?.is_dir(){return Err("Nieprawidłowy katalog aktualizacji".into())}
 let archive=downloads.join(format!("venbu-{}-windows-x64.zip",update.tag));
 if !plain_meta(&archive)?.is_file(){return Err("Brak zweryfikowanego pakietu".into())}
 let snapshot=verified_archive(update,&archive)?;
 let dst=root.join(&update.tag);verify_prepared(snapshot,&dst)?;
 Ok(dst.join("venbu-launcher.exe"))
}

pub fn self_test_prepared(path:&Path)->R<()>{
 if !plain_meta(path)?.is_file(){return Err("Invalid prepared launcher".into())}
 let mut child=std::process::Command::new(path).arg("--self-test").current_dir(path.parent().ok_or("No package directory")?).spawn()?;
 let deadline=std::time::Instant::now()+Duration::from_secs(30);
 loop{
  if let Some(status)=child.try_wait()?{return if status.success(){Ok(())}else{Err("New launcher self-test failed; current version preserved".into())}}
  if std::time::Instant::now()>=deadline{let _=child.kill();let _=child.wait();return Err("New launcher self-test timed out; current version preserved".into())}
  std::thread::sleep(Duration::from_millis(100));
 }
}

pub fn start_supervisor(update:&Update)->R<()>{
 if version(&update.tag).is_none()||update.digest.len()!=64||!update.digest.bytes().all(|b|b.is_ascii_hexdigit())||update.size==0||update.size>LIMIT{return Err("Invalid update supervisor metadata".into())}
 let exe=std::env::current_exe()?;
 std::process::Command::new(&exe).arg("--update-supervisor").arg(&update.tag).arg(&update.digest).arg(update.size.to_string()).current_dir(exe.parent().ok_or("Missing launcher directory")?).spawn()?;
 Ok(())
}
fn ack_root()->PathBuf{crate::base().join("update-handovers")}
pub fn valid_ack(id:&str)->bool{id.len()<=64&&id.starts_with("handover-")&&id.bytes().all(|b|b.is_ascii_alphanumeric()||b==b'-')&&id.len()>9}
pub fn acknowledge(id:&str)->R<()>{
 if !valid_ack(id){return Err("Invalid handover ID".into())}
 let dir=ack_root().join(id);
 if !plain_meta(&ack_root())?.is_dir()||!plain_meta(&dir)?.is_dir(){return Err("Invalid handover directory".into())}
 let mut f=tempfile::NamedTempFile::new_in(&dir)?;f.write_all(b"ready-v1")?;f.as_file().sync_all()?;f.persist(dir.join("ready"))?;Ok(())
}
fn ready(dir:&Path)->bool{
 let p=dir.join("ready");if !plain_meta(&p).is_ok_and(|m|m.is_file()&&m.len()==8){return false}
 fs::read(p).is_ok_and(|b|b==b"ready-v1")
}
pub fn supervise(args:&[String])->R<()>{
 if args.len()!=3{return Err("Invalid update arguments".into())}
 let tag=&args[0];let digest=&args[1];let size=args[2].parse::<u64>()?;
 if version(tag).is_none()||version(tag)<=version(env!("CARGO_PKG_VERSION"))||digest.len()!=64||!digest.bytes().all(|b|b.is_ascii_hexdigit())||size==0||size>LIMIT{return Err("Invalid update metadata".into())}
 let update=Update{tag:tag.clone(),url:format!("{DOWNLOAD_ROOT}{tag}/{ASSET}"),digest:digest.to_ascii_lowercase(),size};
 // Wait for the initiating UI to exit before opening shared settings.
 let Some(guard)=crate::singleton::acquire_for_handover()else{return Err("Previous launcher is still running".into())};
 let old=std::env::current_exe()?;
 let fallback=||->R<()>{std::process::Command::new(&old).arg("--rollback-return").current_dir(old.parent().ok_or("Missing launcher directory")?).spawn()?;Ok(())};
 let candidate=(||->R<(PathBuf,tempfile::TempDir,String)>{
  let path=reverify_prepared(&update,&crate::base().join("updates"),&crate::base().join("launcher-versions"))?;
  fs::create_dir_all(ack_root())?;
  if !plain_meta(&ack_root())?.is_dir(){return Err("Invalid handover root".into())}
  let stage=tempfile::Builder::new().prefix("handover-").tempdir_in(ack_root())?;
  let id=stage.path().file_name().and_then(|n|n.to_str()).ok_or("Invalid handover directory name")?.to_owned();
  if !valid_ack(&id){return Err("Invalid handover directory name".into())}
  Ok((path,stage,id))
 })();
 drop(guard);
 let(path,stage,id)=match candidate{Ok(c)=>c,Err(_)=>return fallback()};
 let mut child=match std::process::Command::new(&path).arg("--update-child").arg(id).current_dir(path.parent().ok_or("Missing update directory")?).spawn(){Ok(c)=>c,Err(_)=>return fallback()};
 let deadline=std::time::Instant::now()+Duration::from_secs(35);
 loop{
  if child.try_wait()?.is_some(){return fallback()}
  if ready(stage.path()){return Ok(())}
  if std::time::Instant::now()>=deadline{
   // Only the just-spawned launcher, never a game or an arbitrary PID.
   // The process may exit naturally between try_wait and kill; still restore the prior launcher.
   if let Err(e)=child.kill(){if child.try_wait()?.is_none(){return Err(e.into())}}
   child.wait()?;return fallback()
  }
  std::thread::sleep(Duration::from_millis(100));
 }
}
#[cfg(test)]mod handover_tests{use super::*;#[test]fn ack_validation(){assert!(valid_ack("handover-ABC123"));for id in ["../bad","handover-../bad","handover-","handover-foo/bar"]{assert!(!valid_ack(id))}let d=tempfile::tempdir().unwrap();assert!(!ready(d.path()));fs::write(d.path().join("ready"),b"bad").unwrap();assert!(!ready(d.path()));fs::write(d.path().join("ready"),b"ready-v1").unwrap();assert!(ready(d.path()));}}

#[cfg(test)]mod update_271_272_tests{use super::*;#[test]fn stable_update_detects_newer_not_old_or_prerelease(){let mut release=serde_json::json!({"tag_name":"v2.7.2","draft":false,"prerelease":false,"assets":[{"name":ASSET,"browser_download_url":format!("{DOWNLOAD_ROOT}v2.7.2/{ASSET}"),"digest":format!("sha256:{}","a".repeat(64)),"size":42}]});assert_eq!(parse_release(&release,"2.7.1").unwrap().unwrap().tag,"v2.7.2");assert!(parse_release(&release,"2.7.2").unwrap().is_none());assert!(parse_release(&release,"2.8.0").unwrap().is_none());release["draft"]=true.into();assert!(parse_release(&release,"2.7.1").is_err());release["draft"]=false.into();release["prerelease"]=true.into();assert!(parse_release(&release,"2.7.1").is_err());}}
