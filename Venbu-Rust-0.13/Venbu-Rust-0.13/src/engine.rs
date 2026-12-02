use serde_json::Value;
use std::{fs,path::{Path,PathBuf},process::{Command,Stdio},collections::HashMap,io::Read};
use sha1::{Sha1,Digest};
fn file_hash(p:&Path)->R<String>{let mut f=fs::File::open(p)?;let mut h=Sha1::new();let mut buf=[0u8;65536];loop{let n=f.read(&mut buf)?;if n==0{break}h.update(&buf[..n]);}Ok(format!("{:x}",h.finalize()))}
type R<T> = Result<T,Box<dyn std::error::Error>>;
pub fn versions()->R<Vec<(String,String)>> {let c=client()?;let m=json(&c,"https://piston-meta.mojang.com/mc/game/version_manifest_v2.json")?;Ok(m["versions"].as_array().ok_or("Missing versions")?.iter().filter_map(|v|Some((v["id"].as_str()?.to_owned(),v["type"].as_str()?.to_owned()))).collect())}
fn client()->R<reqwest::blocking::Client>{Ok(reqwest::blocking::Client::builder().user_agent(concat!("VenbuLauncher/",env!("CARGO_PKG_VERSION"))).connect_timeout(std::time::Duration::from_secs(15)).timeout(std::time::Duration::from_secs(180)).build()?)}
fn json(c:&reqwest::blocking::Client,url:&str)->R<Value>{Ok(c.get(url).send()?.error_for_status()?.json()?)}
fn s(v:&Value)->R<&str>{v.as_str().ok_or_else(||"Missing metadata field".into())}
fn replace_verified(tmp:&Path,dest:&Path)->R<()>{
 if !dest.exists(){fs::rename(tmp,dest)?;return Ok(())}
 let meta=plain_meta(dest)?;
 if !meta.is_file(){return Err("Destination is not a regular file".into())}
 let backup=tmp.with_extension("previous");
 if backup.exists(){return Err("Backup already exists".into())}
 fs::rename(dest,&backup)?;
 if let Err(e)=fs::rename(tmp,dest){
  if fs::rename(&backup,dest).is_err(){return Err(format!("Replacement failed; original preserved at {}",backup.display()).into())}
  return Err(e.into())
 }
 let _=fs::remove_file(backup);Ok(())
}
fn download(c:&reqwest::blocking::Client,url:&str,p:&Path,hash:&str)->R<()>{download_lazy(c,||url,p,hash)}
fn download_lazy<U:AsRef<str>>(c:&reqwest::blocking::Client,url:impl FnOnce()->U,p:&Path,hash:&str)->R<()>{
 if !hash.is_empty()&&(hash.len()!=40||!hash.bytes().all(|b|b.is_ascii_hexdigit())){return Err("Invalid SHA1 metadata".into())}
 if plain_meta(p).is_ok_and(|m|m.is_file())&&!hash.is_empty()&&file_hash(p)?.eq_ignore_ascii_case(hash){return Ok(())}
 if let Some(parent)=p.parent(){fs::create_dir_all(parent)?}
 let tmp=p.with_extension(format!("venbu-part-{}-{}",std::process::id(),std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)?.as_nanos()));
 let result=(||->R<()>{let mut response=c.get(url().as_ref()).send()?.error_for_status()?;let mut output=fs::OpenOptions::new().write(true).create_new(true).open(&tmp)?;use std::io::Write;let mut hasher=Sha1::new();let mut buf=[0u8;65536];let mut bytes=0u64;let expected=response.content_length();loop{let n=response.read(&mut buf)?;if n==0{break}bytes+=n as u64;if bytes>2*1024*1024*1024{return Err("Download exceeds size limit".into())}if !hash.is_empty(){hasher.update(&buf[..n]);}output.write_all(&buf[..n])?;}
 if expected.is_some_and(|n|n!=bytes){return Err("Incomplete download".into())}
 if !hash.is_empty()&&!format!("{:x}",hasher.finalize()).eq_ignore_ascii_case(hash){return Err("SHA1 mismatch".into())}output.sync_all()?;drop(output);
 replace_verified(&tmp,p)?;Ok(())})();if result.is_err(){let _=fs::remove_file(&tmp);}result
}
#[cfg(test)]mod replacement_tests{use super::*;#[test]fn replace_and_rollback(){let d=std::env::temp_dir().join(format!("venbu-replace-{}",std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()));fs::create_dir(&d).unwrap();let dest=d.join("game.jar");let tmp=d.join("new.part");fs::write(&dest,b"old").unwrap();assert!(replace_verified(&tmp,&dest).is_err());assert_eq!(fs::read(&dest).unwrap(),b"old");fs::write(&tmp,b"new").unwrap();replace_verified(&tmp,&dest).unwrap();assert_eq!(fs::read(&dest).unwrap(),b"new");fs::remove_dir_all(d).unwrap();}}
fn allowed(v:&Value)->bool{let Some(rules)=v.get("rules").and_then(Value::as_array) else{return true};let mut yes=false;for r in rules{if r.get("features").is_some(){continue}if let Some(os)=r.get("os"){if os.get("name").is_some()&&os["name"]!="windows"{continue}if os.get("arch").is_some()&&os["arch"]!="x86_64"{continue}if os.get("version").is_some(){continue}}yes=r["action"]=="allow";}yes}
fn args(v:&Value)->Vec<String>{let mut out=vec![];if let Some(a)=v.as_array(){for x in a{if let Some(t)=x.as_str(){out.push(t.into())}else if allowed(x){if let Some(t)=x["value"].as_str(){out.push(t.into())}else if let Some(a)=x["value"].as_array(){out.extend(a.iter().filter_map(Value::as_str).map(str::to_owned));}}}}out}
fn maven(name:&str)->R<String>{let (coord,ext)=name.split_once('@').unwrap_or((name,"jar"));let p:Vec<_>=coord.split(':').collect();if p.len()<3||p.len()>4||p.iter().any(|x|x.is_empty()||x.contains('/')||x.contains('\\')||*x=="..")||!ext.bytes().all(|b|b.is_ascii_alphanumeric()){return Err("Invalid Maven coordinate".into())}Ok(format!("{}/{}/{}/{}-{}{}.{}",p[0].replace('.',"/"),p[1],p[2],p[1],p[2],if p.len()==4{format!("-{}",p[3])}else{String::new()},ext))}
fn library_key(v:&Value)->String{
 let name=v["name"].as_str().unwrap_or("");
 let (coordinate,extension)=name.split_once('@').unwrap_or((name,"jar"));
 let parts:Vec<_>=coordinate.split(':').collect();
 if parts.len()<3{return name.to_owned()}
 format!("{}:{}:{}@{}",parts[0],parts[1],parts.get(3).unwrap_or(&""),extension)
}
fn merged_libraries(base:&Value,child:&Value)->Vec<Value>{
 let mut out:Vec<Value>=vec![];let mut positions:HashMap<String,usize>=HashMap::new();
 for lib in base.as_array().into_iter().flatten().chain(child.as_array().into_iter().flatten()){
  let key=library_key(lib);if let Some(&i)=positions.get(&key){out[i]=lib.clone()}else{positions.insert(key,out.len());out.push(lib.clone())}
 }out
}
// Only explicit checksummed artifacts participate; generated/legacy libraries stay serial.
fn library_downloads(root:&Path,libs:&[Value])->R<Vec<(PathBuf,String,String)>>{
 let mut jobs=std::collections::BTreeMap::<PathBuf,(String,String)>::new();
 let mut windows_paths=std::collections::HashMap::<String,PathBuf>::new();
 for lib in libs.iter().filter(|l|allowed(l)){
  let classifier=lib["natives"]["windows"].as_str().map(|x|x.replace("${arch}","64"));
  for d in [lib["downloads"].get("artifact"),classifier.as_ref().and_then(|k|lib["downloads"]["classifiers"].get(k))].into_iter().flatten(){
   let (Some(url),Some(hash),Some(path))=(d["url"].as_str(),d["sha1"].as_str(),d["path"].as_str())else{continue};
   if url.is_empty()||hash.is_empty(){continue}
   if hash.len()!=40||!hash.bytes().all(|b|b.is_ascii_hexdigit()){return Err("Invalid library checksum".into())}
   let p=root.join(safe_relative(path)?);
   let folded=p.to_string_lossy().replace('\\',"/").to_ascii_lowercase();
   if let Some(old)=windows_paths.insert(folded,p.clone()){if old!=p{return Err("Aliased library paths".into())}}
   if let Some((_,old))=jobs.get(&p){if !old.eq_ignore_ascii_case(hash){return Err("Conflicting checksums for one library path".into())}}
   else{jobs.insert(p,(url.to_owned(),hash.to_owned()));}
  }
 }
 Ok(jobs.into_iter().map(|(p,(u,h))|(p,u,h)).collect())
}
fn prefetch_libraries(c:&reqwest::blocking::Client,root:&Path,libs:&[Value])->R<std::collections::HashSet<PathBuf>>{
 let jobs=library_downloads(root,libs)?;
 let next=std::sync::atomic::AtomicUsize::new(0);
 let stop=std::sync::atomic::AtomicBool::new(false);
 std::thread::scope(|scope|->R<()>{
  let mut handles=Vec::new();
  for _ in 0..crate::performance::asset_workers(crate::performance::logical_cpus(),jobs.len()).min(6){
   let (jobs,next,stop)=(&jobs,&next,&stop);
   handles.push(scope.spawn(move||->Result<(),String>{loop{
    if stop.load(std::sync::atomic::Ordering::Relaxed){return Ok(())}
    let Some((p,url,hash))=jobs.get(next.fetch_add(1,std::sync::atomic::Ordering::Relaxed))else{return Ok(())};
    if let Err(e)=download(c,url,p,hash){stop.store(true,std::sync::atomic::Ordering::Relaxed);return Err(e.to_string())}
   }}));
  }
  let mut error=None;
  for h in handles{match h.join(){Ok(Ok(()))=>{},Ok(Err(e))=>{error.get_or_insert(e);},Err(_)=>{stop.store(true,std::sync::atomic::Ordering::Relaxed);error.get_or_insert("Library worker panic".into());}}}
  if let Some(e)=error{return Err(e.into())}Ok(())
 })?;
 Ok(jobs.into_iter().map(|(p,_,_)|p).collect())
}
#[cfg(test)]mod prefetch_tests{use super::*;#[test]fn deduplicates_and_rejects_conflict(){let hash="0123456789012345678901234567890123456789";let lib=serde_json::json!({"downloads":{"artifact":{"path":"a/b.jar","url":"https://libraries.minecraft.net/a/b.jar","sha1":hash}}});assert_eq!(library_downloads(Path::new("libs"),&[lib.clone(),lib.clone()]).unwrap().len(),1);let mut other=lib.clone();other["downloads"]["artifact"]["sha1"]=serde_json::json!("abcdefabcdefabcdefabcdefabcdefabcdefabcd");assert!(library_downloads(Path::new("libs"),&[lib,other]).is_err());}}
fn asset_hashes(objects:&serde_json::Map<String,Value>)->R<Vec<String>>{
 let mut hashes=std::collections::HashSet::new();
 for obj in objects.values(){let h=s(&obj["hash"])?;if h.len()!=40||!h.bytes().all(|b|b.is_ascii_hexdigit()){return Err("Invalid asset hash".into())}hashes.insert(h);}
 let mut hashes:Vec<_>=hashes.into_iter().collect();hashes.sort_unstable();Ok(hashes.into_iter().map(str::to_owned).collect())
}
#[cfg(test)]mod asset_validation_tests{use super::*;
 #[test]fn rejects_missing_or_invalid_hashes_and_deduplicates(){
  let valid="0123456789012345678901234567890123456789";let good=serde_json::json!({"a":{"hash":valid},"b":{"hash":valid}});
  assert_eq!(asset_hashes(good.as_object().unwrap()).unwrap(),vec![valid.to_owned()]);
  for bad in [serde_json::json!({"a":{}}),serde_json::json!({"a":{"hash":"bad"}})]{assert!(asset_hashes(bad.as_object().unwrap()).is_err());}
 }
}
fn legacy_args(input: &str) -> Vec<String> {
    let mut args = Vec::new();
    let mut argument = String::new();
    let mut quoted = false;
    let mut started = false;

    for ch in input.chars() {
        match ch {
            '"' => {
                quoted = !quoted;
                started = true;
            }
            ch if ch.is_whitespace() && !quoted => {
                if started {
                    args.push(std::mem::take(&mut argument));
                    started = false;
                }
            }
            _ => {
                argument.push(ch);
                started = true;
            }
        }
    }
    if started {
        args.push(argument);
    }
    args
}
const ARCHIVE_MAX:u64=1024*1024*1024;
fn plain_meta(path:&Path)->R<fs::Metadata>{
 let m=fs::symlink_metadata(path)?;
 if m.file_type().is_symlink(){return Err("Archive destination is a symbolic link".into())}
 #[cfg(windows)]{use std::os::windows::fs::MetadataExt;if m.file_attributes()&0x400!=0{return Err("Archive destination is a reparse point".into())}}
 Ok(m)
}
fn archive_parent(root:&Path,rel:&Path)->R<PathBuf>{
 if !plain_meta(root)?.is_dir(){return Err("Invalid extraction directory".into())}
 let mut dir=root.to_owned();
 for part in rel.parent().unwrap_or_else(||Path::new("")).components(){
  if let std::path::Component::Normal(n)=part{dir.push(n);if !dir.exists(){fs::create_dir(&dir)?;}if !plain_meta(&dir)?.is_dir(){return Err("Invalid extraction parent".into())}}
  else{return Err("Invalid archive parent".into())}
 }
 Ok(dir)
}
// Compare the exact uncompressed bytes before deciding to rewrite an existing
// native library. Size alone is not sufficient to trust a cached file.
fn entry_matches(source:&mut impl Read,path:&Path,size:u64)->R<bool>{
 let mut existing=fs::File::open(path)?;
 let mut expected=[0u8;65536];let mut actual=[0u8;65536];let mut remaining=size;
 while remaining>0{
  let n=remaining.min(expected.len() as u64) as usize;
  source.read_exact(&mut expected[..n])?;
  match existing.read_exact(&mut actual[..n]){
   Ok(())=>{},Err(e) if e.kind()==std::io::ErrorKind::UnexpectedEof=>return Ok(false),Err(e)=>return Err(e.into())
  }
  if expected[..n]!=actual[..n]{return Ok(false)}
  remaining-=n as u64;
 }
 // Read to EOF to allow the ZIP reader to check the entry checksum.
 Ok(source.read(&mut expected[..1])?==0&&existing.read(&mut actual[..1])?==0)
}
fn unpack(p:&Path,dst:&Path)->R<()>{
 use std::io::Write;
 let mut z=zip::ZipArchive::new(fs::File::open(p)?)?;
 if z.len()>50_000{return Err("Archive has too many entries".into())}
 let mut seen=std::collections::HashSet::new();let mut total=0u64;
 for i in 0..z.len(){
  let mut f=z.by_index(i)?;let name=f.name().trim_end_matches('/').to_owned();
  let rel=safe_relative(&name)?;
  if f.unix_mode().is_some_and(|m|m&0o170000==0o120000){return Err("Archive contains symbolic link".into())}
  if name=="META-INF"||name.starts_with("META-INF/")||f.is_dir(){continue}
  if !seen.insert(name.to_ascii_lowercase()){return Err("Duplicate archive entry".into())}
  total=total.checked_add(f.size()).ok_or("Archive size overflow")?;if total>ARCHIVE_MAX{return Err("Archive exceeds extraction limit".into())}
  let parent=archive_parent(dst,rel)?;let out=dst.join(rel);
  match fs::symlink_metadata(&out){
   Ok(_)=>{
    let existing=plain_meta(&out)?;
    if !existing.is_file(){return Err("Invalid existing archive file".into())}
    if existing.len()==f.size(){
     let size=f.size();
     if entry_matches(&mut f,&out,size)?{continue}
     // A comparison consumed some of the entry. Reopen it before extraction.
     drop(f);f=z.by_index(i)?;
    }
   },
   Err(e) if e.kind()==std::io::ErrorKind::NotFound=>{},
   Err(e)=>return Err(e.into())
  }
  let stamp=std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)?.as_nanos();
  let tmp=parent.join(format!(".venbu-unpack-{}-{stamp}.part",std::process::id()));
  let result=(||->R<()>{let mut target=fs::OpenOptions::new().write(true).create_new(true).open(&tmp)?;let limit=f.size();let n=std::io::copy(&mut (&mut f).take(limit+1),&mut target)?;if n!=limit{return Err("Archive entry size mismatch".into())}target.flush()?;drop(target);replace_verified(&tmp,&out)?;Ok(())})();
  if result.is_err(){let _=fs::remove_file(&tmp);}result?;
 }Ok(())
}
#[cfg(test)]mod extraction_tests{
 use super::*;
 #[test]fn existing_native_is_reused_and_corruption_repaired(){use std::io::Write;let d=tempfile::tempdir().unwrap();let out=d.path().join("out");fs::create_dir(&out).unwrap();let p=d.path().join("a.zip");let mut z=zip::ZipWriter::new(fs::File::create(&p).unwrap());z.start_file("test.dll",zip::write::SimpleFileOptions::default()).unwrap();z.write_all(b"native").unwrap();z.finish().unwrap();unpack(&p,&out).unwrap();let native=out.join("test.dll");let before=fs::metadata(&native).unwrap().modified().unwrap();unpack(&p,&out).unwrap();assert_eq!(fs::metadata(&native).unwrap().modified().unwrap(),before);fs::write(&native,b"broken").unwrap();unpack(&p,&out).unwrap();assert_eq!(fs::read(&native).unwrap(),b"native");}
 #[test]fn safe_archive(){use std::io::Write;let d=std::env::temp_dir().join(format!("venbu-unpack-test-{}",std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()));fs::create_dir_all(d.join("out")).unwrap();let p=d.join("a.zip");let mut z=zip::ZipWriter::new(fs::File::create(&p).unwrap());z.start_file("bin/test.dll",zip::write::SimpleFileOptions::default()).unwrap();z.write_all(b"test").unwrap();z.finish().unwrap();unpack(&p,&d.join("out")).unwrap();assert_eq!(fs::read(d.join("out/bin/test.dll")).unwrap(),b"test");fs::remove_dir_all(d).unwrap();}
}
fn java(c:&reqwest::blocking::Client,root:&Path,major:u64)->R<PathBuf>{
 let dir=root.join(format!("java{major}"));
 fn find(p:&Path)->Option<PathBuf>{fn walk(p:&Path,depth:u8)->Option<PathBuf>{if depth>5||!plain_meta(p).ok()?.is_dir(){return None}let exe=p.join("bin").join("java.exe");if plain_meta(&exe).is_ok_and(|m|m.is_file())&&plain_meta(&p.join("bin")).is_ok_and(|m|m.is_dir()){return Some(exe)}for e in fs::read_dir(p).ok()?.flatten(){if let Some(x)=walk(&e.path(),depth+1){return Some(x)}}None}walk(p,0)}
 if let Some(p)=find(&dir){return Ok(p)}
 let a=json(c,&format!("https://api.adoptium.net/v3/assets/latest/{major}/hotspot?architecture=x64&image_type=jre&os=windows&vendor=eclipse"))?;
 let pkg=&a[0]["binary"]["package"];let checksum=s(&pkg["checksum"])?;
 if checksum.len()!=64||!checksum.bytes().all(|b|b.is_ascii_hexdigit()){return Err("Invalid Java checksum".into())}
 let stamp=std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)?.as_nanos();
 let stage=root.join(format!(".java-{major}-{stamp}"));let archive=root.join(format!(".java-{major}-{stamp}.zip"));
 let result=(||->R<PathBuf>{
  use sha2::Sha256;use std::io::Write;
  let mut response=c.get(s(&pkg["link"])?).send()?.error_for_status()?;
  let mut file=fs::OpenOptions::new().write(true).create_new(true).open(&archive)?;
  let mut hasher=Sha256::new();let mut buf=[0u8;65536];
  let mut bytes=0u64;loop{let n=response.read(&mut buf)?;if n==0{break}bytes+=n as u64;if bytes>512*1024*1024{return Err("Java archive exceeds download limit".into())}hasher.update(&buf[..n]);file.write_all(&buf[..n])?;}
  drop(file);
  if !format!("{:x}",hasher.finalize()).eq_ignore_ascii_case(checksum){return Err("Java checksum mismatch".into())}
  fs::create_dir(&stage)?;unpack(&archive,&stage)?;
  let binary=find(&stage).ok_or("Java not found in archive")?;let rel=binary.strip_prefix(&stage)?.to_owned();
  if dir.exists(){if let Some(p)=find(&dir){return Ok(p)}return Err("Incomplete Java directory; rename it before retrying".into())}
  fs::rename(&stage,&dir)?;Ok(dir.join(rel))
 })();
 let _=fs::remove_file(archive);let _=fs::remove_dir_all(stage);result
}
#[derive(Clone)]
pub struct Account{pub name:String,pub uuid:String,pub token:String,expires:std::time::Instant,client_id:String,refresh:Option<String>}
impl Account{pub fn expired(&self)->bool{std::time::Instant::now()>=self.expires} pub fn renewal_due(&self)->bool{self.expires.saturating_duration_since(std::time::Instant::now()).as_secs()<=300} pub fn matches_client(&self,id:&str)->bool{self.client_id.eq_ignore_ascii_case(id.trim())} pub fn remember(&self,root:&Path)->Result<(),String>{if let Some(token)=&self.refresh{crate::session::save(root,&self.client_id,token)}else{Err("Microsoft nie zwrócił tokenu odświeżania; sesja tylko do zamknięcia".into())}}}
fn valid_client_id(s:&str)->bool{
 s.len()==36&&s.bytes().enumerate().all(|(i,b)|if matches!(i,8|13|18|23){b==b'-'}else{b.is_ascii_hexdigit()})
}
// Only fixed descriptions and explicitly validated correlation identifiers leave the auth layer.
// Never log raw response bodies, request payloads, bearer tokens or user identifiers.
fn auth_diagnostic(v:&Value)->String{
 let mut details=Vec::new();
 for key in ["error","errorCode","code"]{
  if let Some(code)=v.get(key).and_then(Value::as_str){
   let known=match code.to_ascii_lowercase().as_str(){
    "forbidden"=>Some("Forbidden"),"unauthorized"=>Some("Unauthorized"),
    "invalid_app_registration"|"invalidappregistration"=>Some("Invalid app registration"),
    "invalid_grant"=>Some("invalid_grant"),"invalid_client"=>Some("invalid_client"),
    "access_denied"=>Some("access_denied"),"invalid_token"=>Some("invalid_token"),
    "not_found"=>Some("Not found"),"bad_request"=>Some("Bad request"),_=>None};
   if let Some(k)=known{if !details.contains(&k.to_owned()){details.push(k.to_owned());}}
  }
 }
 for key in ["errorMessage","message","error_description"]{
  if let Some(message)=v.get(key).and_then(Value::as_str){
   let lower=message.to_ascii_lowercase();
   let description=if lower.contains("invalid app registration"){Some("Invalid app registration (Minecraft Services nie rozpoznaje rejestracji aplikacji)")}
   else if lower.contains("not on the allow")||lower.contains("not allowlisted")||lower.contains("not whitelisted"){Some("Aplikacja poza allowlistą")}
   else if lower.contains("invalid identity token"){Some("Invalid identity token")}
   else if lower.contains("not entitled")||lower.contains("does not own"){Some("Brak uprawnienia do gry")}
   else{None};
   if let Some(description)=description{details.push(description.to_owned());break;}
  }
 }
 if let Some(code)=v.get("XErr").and_then(Value::as_u64).filter(|n|*n<=u32::MAX as u64){details.push(format!("Xbox XErr: {code}"));}
 if details.is_empty(){"Brak rozpoznanego kodu błędu w odpowiedzi.".into()}else{details.join(" · ")}
}
fn auth_status(mut response:reqwest::blocking::Response,stage:&str)->R<reqwest::blocking::Response>{
 let code=response.status();
 if !code.is_success(){
  let help=match code.as_u16(){401=>"Uwierzytelnienie odrzucone; zaloguj się ponownie.",403=>"Brak uprawnienia.",404=>"Profil Minecraft Java może nie istnieć.",429=>"Limit zapytań; spróbuj później.",_=>"Żądanie nie powiodło się."};
  let mut details=vec![format!("{stage}: HTTP {}. {help}",code.as_u16())];
  for key in ["x-request-id","x-correlation-id","request-id","x-ms-request-id"]{
   if let Some(id)=response.headers().get(key).and_then(|v|v.to_str().ok()).filter(|v|valid_client_id(v)){details.push(format!("{key}: {id}"));}
  }
  let mut bytes=Vec::new();
  if (&mut response).take(16_385).read_to_end(&mut bytes).is_ok()&&bytes.len()<=16_384{
   if let Ok(v)=serde_json::from_slice::<Value>(&bytes){details.push(auth_diagnostic(&v));}
   else{details.push("Odpowiedź nie jest JSON.".into());}
  }else{details.push("Nie udało się odczytać ograniczonej odpowiedzi.".into());}
  return Err(details.join("\n").into())
 }
 Ok(response)
}
fn auth_client()->R<reqwest::blocking::Client>{Ok(reqwest::blocking::Client::builder().user_agent(concat!("VenbuLauncher/",env!("CARGO_PKG_VERSION"))).connect_timeout(std::time::Duration::from_secs(10)).timeout(std::time::Duration::from_secs(30)).redirect(reqwest::redirect::Policy::none()).build()?)}
pub fn login(id:&str,notify:impl Fn(String))->R<Account>{
 let id=id.trim();if !valid_client_id(id){return Err("Nieprawidłowy Microsoft OAuth Client ID".into())}
 let c=auth_client()?;
 let d:Value=auth_status(c.post("https://login.microsoftonline.com/consumers/oauth2/v2.0/devicecode").form(&[("client_id",id),("scope","XboxLive.signin offline_access")]).send()?,"Microsoft device code")?.json()?;
 notify(s(&d["message"])?.into());
 let mut interval=d["interval"].as_u64().unwrap_or(5).clamp(5,60);let start=std::time::Instant::now();
 let ttl=d["expires_in"].as_u64().unwrap_or(900).min(1800);
 let (ms,refresh)=loop{
  let remaining=ttl.saturating_sub(start.elapsed().as_secs());if remaining<=interval{return Err("Kod logowania wygasł".into())}
  std::thread::sleep(std::time::Duration::from_secs(interval));
  let response=c.post("https://login.microsoftonline.com/consumers/oauth2/v2.0/token").form(&[("client_id",id),("grant_type","urn:ietf:params:oauth:grant-type:device_code"),("device_code",s(&d["device_code"])?)]).send()?;
  let status=response.status();let t:Value=response.json()?;
  if status.is_success(){break (s(&t["access_token"])?.to_owned(),t["refresh_token"].as_str().map(str::to_owned))}
  match t["error"].as_str(){Some("authorization_pending")=>{},Some("slow_down")=>interval=(interval+5).min(120),Some("authorization_declined"|"access_denied")=>return Err("Logowanie anulowane".into()),Some("expired_token")=>return Err("Kod logowania wygasł".into()),_=>return Err(format!("Microsoft token: HTTP {}",status.as_u16()).into())}
 };
 exchange_minecraft(&c,id,&ms,refresh,notify)
}
pub enum RenewError{Reauth(String),Temporary(String)}
pub fn renew(root:&Path,id:&str,notify:impl Fn(String))->Result<Account,RenewError>{
 let id=id.trim();
 if !valid_client_id(id){return Err(RenewError::Reauth("Nieprawidłowy Client ID".into()))}
 let token=crate::session::load(root,id).map_err(RenewError::Reauth)?.ok_or_else(||RenewError::Reauth("Zaloguj się ponownie, aby zapamiętać konto.".into()))?;
 let c=auth_client().map_err(|_|RenewError::Temporary("Nie można połączyć z Microsoft".into()))?;
 let response=c.post("https://login.microsoftonline.com/consumers/oauth2/v2.0/token").form(&[("client_id",id),("grant_type","refresh_token"),("refresh_token",token.as_str()),("scope","XboxLive.signin offline_access")]).send().map_err(|_|RenewError::Temporary("Microsoft: błąd połączenia podczas odnawiania sesji".into()))?;
 let status=response.status();let t:Value=response.json().map_err(|_|RenewError::Temporary("Microsoft: nieprawidłowa odpowiedź odświeżania".into()))?;
 if !status.is_success(){
  if matches!(t["error"].as_str(),Some("invalid_grant"|"interaction_required"|"consent_required"|"invalid_client"|"access_denied")){return Err(RenewError::Reauth("Microsoft wymaga ponownego logowania.".into()))}
  return Err(RenewError::Temporary(format!("Microsoft: HTTP {} podczas odświeżania",status.as_u16())))
 }
 let ms=t["access_token"].as_str().ok_or_else(||RenewError::Temporary("Brak nowego tokenu Microsoft".into()))?;
 let refresh=t["refresh_token"].as_str().filter(|v|!v.is_empty()).unwrap_or(&token).to_owned();
 // Persist the rotated credential before exchanging it for a Minecraft session.
 crate::session::save(root,id,&refresh).map_err(RenewError::Temporary)?;
 exchange_minecraft(&c,id,ms,Some(refresh),notify).map_err(|e|RenewError::Temporary(e.to_string()))
}
fn exchange_minecraft(c:&reqwest::blocking::Client,id:&str,ms:&str,refresh:Option<String>,notify:impl Fn(String))->R<Account>{
 notify("Weryfikacja Xbox Live…".into());
 let x:Value=auth_status(c.post("https://user.auth.xboxlive.com/user/authenticate").json(&serde_json::json!({"Properties":{"AuthMethod":"RPS","SiteName":"user.auth.xboxlive.com","RpsTicket":format!("d={ms}")},"RelyingParty":"http://auth.xboxlive.com","TokenType":"JWT"})).send()?,"Xbox Live")?.json()?;
 let t:Value=auth_status(c.post("https://xsts.auth.xboxlive.com/xsts/authorize").json(&serde_json::json!({"Properties":{"SandboxId":"RETAIL","UserTokens":[s(&x["Token"])?]},"RelyingParty":"rp://api.minecraftservices.com/","TokenType":"JWT"})).send()?,"Xbox XSTS")?.json()?;
 notify("Weryfikacja Minecraft Services…".into());
 let m:Value=auth_status(c.post("https://api.minecraftservices.com/authentication/login_with_xbox").header(reqwest::header::ACCEPT,"application/json").json(&serde_json::json!({"identityToken":format!("XBL3.0 x={};{}",s(&t["DisplayClaims"]["xui"][0]["uhs"])?,s(&t["Token"])?) })).send()?,"Minecraft Services /authentication/login_with_xbox").map_err(|e|format!("{e}\nPubliczny Client ID: {id}"))?.json()?;
 let token=s(&m["access_token"])?.to_owned();
 let lifetime=m["expires_in"].as_u64().filter(|n|*n>60).ok_or("Brak prawidłowej ważności sesji")?.min(86400);
 let expires=std::time::Instant::now()+std::time::Duration::from_secs(lifetime-60);
 let p:Value=auth_status(c.get("https://api.minecraftservices.com/minecraft/profile").bearer_auth(&token).send()?,"Minecraft Java profile")?.json()?;
 let name=s(&p["name"])?;let uuid=s(&p["id"])?;
 if name.is_empty()||name.len()>16||!name.bytes().all(|b|b.is_ascii_alphanumeric()||b==b'_')||uuid.len()!=32||!uuid.bytes().all(|b|b.is_ascii_hexdigit()){return Err("Nieprawidłowy profil Minecraft".into())}
 Ok(Account{name:name.into(),uuid:uuid.into(),token,expires,client_id:id.into(),refresh})
}
#[cfg(test)]mod auth_tests{use super::*;#[test]fn client_id_format(){assert!(valid_client_id("01234567-89ab-cdef-0123-456789abcdef"));assert!(!valid_client_id("not-an-id"));assert!(!valid_client_id("01234567-89ab-cdef-0123-456789abcdeg"));}}
fn write_options(dir:&Path,bytes:&[u8])->R<()>{
 use std::io::Write;
 let dest=dir.join("options.txt");
 match fs::symlink_metadata(&dest){
  Ok(_)=>{let meta=plain_meta(&dest)?;if !meta.is_file(){return Err("Invalid options file".into())}if meta.len()==bytes.len() as u64&&bytes.len()<=2*1024*1024&&fs::read(&dest)?==bytes{return Ok(())}},
  Err(e) if e.kind()==std::io::ErrorKind::NotFound=>{},Err(e)=>return Err(e.into())
 }
 let stamp=std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)?.as_nanos();let tmp=dir.join(format!(".options-{stamp}.part"));
 let r=(||->R<()>{let mut f=fs::OpenOptions::new().create_new(true).write(true).open(&tmp)?;f.write_all(bytes)?;f.sync_all()?;drop(f);replace_verified(&tmp,&dest)})();
 if r.is_err(){let _=fs::remove_file(tmp);}r
}
fn read_options(path:&Path)->R<String>{
 if !plain_meta(path)?.is_file(){return Err("Invalid options file".into())}
 let mut data=Vec::new();fs::File::open(path)?.take(2*1024*1024+1).read_to_end(&mut data)?;if data.len()>2*1024*1024{return Err("Options file too large".into())}Ok(String::from_utf8(data)?)
}
pub fn restore_options(dir:&Path)->R<()>{
 let path=dir.join("options.venbu-backup.txt");let contents=read_options(&path)?;write_options(dir,contents.as_bytes())
}
pub fn optimize(dir:&Path,profile:usize)->R<()>{
 if profile>=3{return Ok(())}
 fs::create_dir_all(dir)?;let p=dir.join("options.txt");
 let old=if p.exists(){read_options(&p)?}else{String::new()};
 let backup=dir.join("options.venbu-backup.txt");
 if p.exists()&&!backup.exists(){use std::io::Write;let mut f=fs::OpenOptions::new().create_new(true).write(true).open(backup)?;f.write_all(old.as_bytes())?;f.sync_all()?;}
 // Never override frame cap, VSync or simulation distance.
 let settings=match profile{
  0=>vec![("renderDistance","8"),("entityDistanceScaling","0.85"),("particles","1"),("graphicsMode","0"),("biomeBlendRadius","0"),("entityShadows","false")],
  1=>vec![("renderDistance","12"),("graphicsMode","0"),("biomeBlendRadius","0")],
  _=>vec![("renderDistance","12"),("graphicsMode","1")]
 };
 let mut lines:Vec<String>=old.lines().filter(|l|!settings.iter().any(|(k,_)|l.split_once(':').map(|(a,_)|a==*k).unwrap_or(false))).map(str::to_owned).collect();lines.extend(settings.iter().map(|(k,v)|format!("{k}:{v}")));write_options(dir,(lines.join("\n")+"\n").as_bytes())
}
#[cfg(test)]mod profile_tests{use super::*;#[test]fn custom_and_restore(){let d=std::env::temp_dir().join(format!("venbu-profile-test-{}",std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()));fs::create_dir(&d).unwrap();let orig="maxFps:180\nenableVsync:true\nsimulationDistance:12\nrenderDistance:16\n";fs::write(d.join("options.txt"),orig).unwrap();optimize(&d,3).unwrap();assert_eq!(fs::read_to_string(d.join("options.txt")).unwrap(),orig);optimize(&d,0).unwrap();let changed=fs::read_to_string(d.join("options.txt")).unwrap();assert!(changed.contains("maxFps:180")&&changed.contains("enableVsync:true")&&changed.contains("simulationDistance:12")&&changed.contains("renderDistance:8"));restore_options(&d).unwrap();assert_eq!(fs::read_to_string(d.join("options.txt")).unwrap(),orig);fs::remove_dir_all(d).unwrap();}}
// Modrinth metadata is resolved before any file is installed. No modifications to an existing modpack.
fn compatible(v:&Value,mc:&str,loader:&str)->bool{
 v["game_versions"].as_array().is_some_and(|a|a.iter().any(|x|x==mc)) &&
 v["loaders"].as_array().is_some_and(|a|a.iter().any(|x|x==loader))
}
fn project_versions(c:&reqwest::blocking::Client,project:&str,mc:&str,loader:&str)->R<Vec<Value>>{
 let mut url=reqwest::Url::parse("https://api.modrinth.com/v2/project/")?;
 url.path_segments_mut().map_err(|_|"Invalid project URL")?.pop_if_empty().push(project).push("version");
 url.query_pairs_mut().append_pair("loaders",&serde_json::json!([loader]).to_string()).append_pair("game_versions",&serde_json::json!([mc]).to_string());
 let a=json(c,url.as_str())?;
 Ok(a.as_array().ok_or("Invalid Modrinth response")?.iter().filter(|v|compatible(v,mc,loader)&&v["version_type"]=="release").cloned().collect())
}
#[derive(Default)]
struct DependencyCache{exact:HashMap<String,Value>,latest:HashMap<String,Value>}
impl DependencyCache{
 fn get(&mut self,c:&reqwest::blocking::Client,requested:Option<&str>,project:Option<&str>,mc:&str,loader:&str)->R<Value>{
  if let Some(id)=requested{
   if let Some(v)=self.exact.get(id){return Ok(v.clone())}
   let mut url=reqwest::Url::parse("https://api.modrinth.com/v2/version/")?;
   url.path_segments_mut().map_err(|_|"Invalid dependency URL")?.pop_if_empty().push(id);
   let v=json(c,url.as_str())?;
   if v["id"].as_str()!=Some(id){return Err("Dependency version mismatch".into())}
   if self.exact.len()<128{self.exact.insert(id.to_owned(),v.clone());}Ok(v)
  }else if let Some(p)=project{
   if let Some(v)=self.latest.get(p){return Ok(v.clone())}
   let v=project_versions(c,p,mc,loader)?.into_iter().next().ok_or_else(||format!("No compatible release for dependency {p}"))?;
   if v["project_id"].as_str()!=Some(p){return Err("Dependency project mismatch".into())}
   if self.latest.len()<128{self.latest.insert(p.to_owned(),v.clone());}Ok(v)
  }else{Err("Required dependency has no Modrinth ID".into())}
 }
}
fn resolve_version(c:&reqwest::blocking::Client,v:Value,mc:&str,loader:&str,selected:&mut std::collections::BTreeMap<String,Value>,cache:&mut DependencyCache)->R<()>{
 if !compatible(&v,mc,loader){return Err("Required mod does not support selected Minecraft/loader".into())}
 let project=s(&v["project_id"])?.to_owned(); let id=s(&v["id"])?.to_owned();
 if let Some(old)=selected.get(&project){if old["id"]==id{return Ok(())}return Err(format!("Conflicting required versions for project {project}").into())}
 if selected.len()>=64{return Err("Dependency limit exceeded".into())}
 selected.insert(project,v.clone());
 for dep in v["dependencies"].as_array().into_iter().flatten(){
  if dep["dependency_type"]!="required"{continue}
  let requested=dep["version_id"].as_str();
  let project=dep["project_id"].as_str();
  if let Some(old)=project.and_then(|p|selected.get(p)){
   if compatible(old,mc,loader)&&(requested.is_none()||old["id"].as_str()==requested){continue}return Err("Zainstalowana zależność ma niezgodną wersję".into())
  }
  let next=cache.get(c,requested,project,mc,loader)?;
  if project.is_some()&&next["project_id"].as_str()!=project{return Err("Dependency project mismatch".into())}
  resolve_version(c,next,mc,loader,selected,cache)?;
 }
 Ok(())
}
fn validate_conflicts(selected:&std::collections::BTreeMap<String,Value>)->R<()>{
 let ids:std::collections::HashSet<&str>=selected.values().filter_map(|v|v["id"].as_str()).collect();
 for v in selected.values(){
  for dep in v["dependencies"].as_array().into_iter().flatten(){
   if dep["dependency_type"]!="incompatible"{continue}
   let conflicts=if let Some(id)=dep["version_id"].as_str(){ids.contains(id)}
   else if let Some(p)=dep["project_id"].as_str(){selected.contains_key(p)}else{false};
   if conflicts{return Err(format!("Known mod conflict in project {}",v["project_id"]).into())}
  }
 }
 Ok(())
}
// Match installed JARs by SHA-1 against Modrinth's version metadata. No file contents or names are uploaded.
fn installed_versions(c:&reqwest::blocking::Client,rows:&[crate::mod_library::ModFile])->R<std::collections::BTreeMap<String,Value>>{
 let hashes=rows.iter().filter(|m|m.enabled&&m.error.is_none()).map(|m|file_hash(&m.path)).collect::<R<Vec<_>>>()?;
 let mut known=std::collections::BTreeMap::new();
 for batch in hashes.chunks(100){
  let response:Value=c.post("https://api.modrinth.com/v2/version_files").json(&serde_json::json!({"hashes":batch,"algorithm":"sha1"})).send()?.error_for_status()?.json()?;
  for (hash,v) in response.as_object().ok_or("Invalid installed version response")?{if !batch.contains(hash)||!v["files"].as_array().is_some_and(|fs|fs.iter().any(|f|f["hashes"]["sha1"].as_str()==Some(hash.as_str()))){continue}
   let project=s(&v["project_id"])?.to_owned();if known.insert(project,v.clone()).is_some(){return Err("Duplikat projektu Modrinth w aktywnych modach".into())}
  }
 }
 Ok(known)
}
fn safe_mod_filename(name:&str)->R<()>{
 let stem=name.split('.').next().unwrap_or("").trim_end().to_ascii_uppercase();let reserved=matches!(stem.as_str(),"CON"|"PRN"|"AUX"|"NUL")||((stem.starts_with("COM")||stem.starts_with("LPT"))&&stem.len()==4&&matches!(stem.as_bytes()[3],b'1'..=b'9'));
 if reserved||name.len()>240||name.is_empty()||name.ends_with('.')||name.ends_with(' ')||name.chars().any(|c|c.is_control()||matches!(c,'/'|'\\'|':'|'*'|'?'|'"'|'<'|'>'|'|'))||Path::new(name).file_name().and_then(|s|s.to_str())!=Some(name){return Err("Nieprawidłowa nazwa pliku moda".into())}Ok(())
}
pub fn mods(dir:&Path,mc:&str,loader:&str)->R<String>{
 install_projects(dir,mc,loader,&["sodium","lithium","ferrite-core","immediatelyfast","entityculling","modernfix","dynamic-fps"])
}
pub fn preflight_dependencies(dir:&Path,mc:&str,auto_install:bool)->R<String>{
 use crate::dependency_preflight as deps;
 let missing=deps::inspect(dir,mc)?;
 let conflicts=deps::version_conflicts(dir,mc)?;
 if missing.is_empty()&&conflicts.is_empty(){return Ok("Zależności Fabric: brak rozpoznanych braków i konfliktów wersji.".into())}
 let summary=format!("Brakujące biblioteki: {}. Konflikty wersji: {}.",if missing.is_empty(){"brak".into()}else{deps::summary(&missing)},if conflicts.is_empty(){"brak".into()}else{deps::conflict_summary(&conflicts)});
 if !auto_install{return Err(format!("{summary}\nMody → Napraw zależności. Nie zmieniono plików.").into())}
 let mut notes=Vec::new();
 if !missing.is_empty(){
  let projects=missing.keys().copied().collect::<Vec<_>>();
  notes.push(install_projects(dir,mc,"fabric",&projects)?);
 }
 // Re-scan after each update: another library can change the requirements.
 for _ in 0..8{
  let conflicts=deps::version_conflicts(dir,mc)?;
  let Some(conflict)=conflicts.first()else{break};
  notes.push(upgrade_library(dir,mc,conflict.project)?);
 }
 let remaining=deps::inspect(dir,mc)?;let conflicts=deps::version_conflicts(dir,mc)?;
 if !remaining.is_empty()||!conflicts.is_empty(){return Err(format!("{}\nNadal brakuje: {}. Konflikty: {}.",notes.join("\n"),deps::summary(&remaining),deps::conflict_summary(&conflicts)).into())}
 Ok(notes.join("\n"))
}
fn upgrade_library(dir:&Path,mc:&str,project:&str)->R<String>{
 use crate::{dependency_preflight as deps,mod_library as lib,mod_sets};
 let c=client()?;
 let all=lib::scan_all(dir)?;
 let scope=mod_sets::scoped_rows(dir,&all,mc,"fabric")?;
 let old=scope.iter().filter(|r|r.enabled&&r.loaders.contains("fabric")&&deps::is_project(r,project)).cloned().collect::<Vec<_>>();
 if old.is_empty(){return Err(format!("Nie można bezpiecznie zastąpić {project}: dostawca jest zagnieżdżony w innym modzie.").into())}
 let effective=mod_sets::effective(dir,mc,"fabric")?;
 let current=effective.iter().filter(|r|r.enabled&&deps::is_project(r,project)).collect::<Vec<_>>();
 if current.len()!=1{return Err(format!("Nie można jednoznacznie ustalić pliku biblioteki {project}.").into())}
 let original=current[0];
 let original_hash=mod_sets::digest(&original.path)?;
 for row in &old{if row.ids!=original.ids||mod_sets::digest(&row.path)?!=original_hash{return Err(format!("Kilka różnych dostawców {project}; wybierz właściwy ręcznie.").into())}}
 let remove=old.iter().map(|r|r.path.clone()).collect::<Vec<_>>();
 let dest_parent=original.path.parent().ok_or("Brak folderu biblioteki")?.to_owned();
 let stage=tempfile::Builder::new().prefix("venbu-library-stage-").tempdir_in(dir)?;
 let mut reason=String::from("Brak zgodnej wersji");
 let mut chosen=None;
 for v in project_versions(&c,project,mc,"fabric")?.into_iter().take(12){
  let attempt=(||->R<PathBuf>{
   let f=v["files"].as_array().and_then(|a|a.iter().find(|f|f["primary"]==true).or_else(||a.first())).ok_or("Brak pliku biblioteki")?;
   let name=s(&f["filename"])?;let hash=s(&f["hashes"]["sha1"])?;safe_mod_filename(name)?;
   if !lib::active_name(name)||hash.len()!=40||!hash.bytes().all(|b|b.is_ascii_hexdigit()){return Err("Nieprawidłowy plik biblioteki".into())}
   let url=reqwest::Url::parse(s(&f["url"])?)?;if url.scheme()!="https"||url.host_str()!=Some("cdn.modrinth.com"){return Err("Nieprawidłowy adres Modrinth".into())}
   let target=stage.path().join(name);download(&c,url.as_str(),&target,hash)?;
   let row=lib::describe(&target)?;
   if row.error.is_some()||!deps::is_project(&row,project)||!row.loaders.contains("fabric"){return Err("Nieprawidłowe metadane pobranej biblioteki".into())}
   if effective.iter().any(|r|r.enabled&&!remove.contains(&r.path)&&!r.ids.is_disjoint(&row.ids)){return Err("Nowa biblioteka koliduje z innym modem".into())}
   let candidate_hash=mod_sets::digest(&target)?;
   for inactive in scope.iter().filter(|r|!r.enabled&&!r.ids.is_disjoint(&row.ids)){
    if mod_sets::digest(&inactive.path)?==candidate_hash{return Err("Ta wersja biblioteki jest celowo wyłączona".into())}
   }
   deps::validate_replacement(dir,mc,project,&remove,&target)?;
   let dest=dest_parent.join(name);
   if dest.exists()&&!remove.contains(&dest){return Err("Plik docelowy jest już zajęty".into())}
   Ok(target)
  })();
  match attempt{Ok(path)=>{chosen=Some(path);break},Err(err)=>reason=err.to_string()}
 }
 let candidate=chosen.ok_or_else(||format!("Nie znaleziono bezpiecznej aktualizacji {project}: {reason}"))?;
 // Confirm that all source files are still the ones that were checked.
 let now=mod_sets::scoped_rows(dir,&lib::scan_all(dir)?,mc,"fabric")?;
 let now_old=now.iter().filter(|r|r.enabled&&r.loaders.contains("fabric")&&deps::is_project(r,project)).map(|r|r.path.clone()).collect::<Vec<_>>();
 if now_old!=remove{return Err("Zestaw bibliotek zmienił się podczas aktualizacji".into())}
 for path in &remove{if mod_sets::digest(path)?!=original_hash{return Err("Biblioteka zmieniła się podczas aktualizacji".into())}}
 deps::validate_replacement(dir,mc,project,&remove,&candidate)?;
 let stamp=std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)?.as_nanos();
 let backup=dir.join(format!("venbu-library-backup-{stamp}"));fs::create_dir(&backup)?;
 let mut moved=Vec::new();let mut installed=false;
 let dest=dest_parent.join(candidate.file_name().ok_or("Brak nazwy nowej biblioteki")?);
 let result=(||->R<()>{
  for src in &remove{
   let rel=src.strip_prefix(dir)?;let target=backup.join(rel);
   fs::create_dir_all(target.parent().ok_or("Brak katalogu kopii")?)?;
   fs::rename(src,&target)?;moved.push((src.clone(),target));
  }
  lib::install_new(stage.path(),&dest_parent,&[candidate.clone()])?;installed=true;
  let active=mod_sets::effective(dir,mc,"fabric")?;
  if !active.iter().any(|r|r.enabled&&r.path==dest)||deps::inspect(dir,mc)?.contains_key(project)||deps::version_conflicts(dir,mc)?.iter().any(|c|c.project==project){return Err("Aktualizacja nie rozwiązała konfliktu wersji".into())}
  Ok(())
 })();
 if let Err(err)=result{
  if installed{let _=fs::remove_file(&dest);}
  let mut recovered=true;
  for(src,bak)in moved.into_iter().rev(){if src.exists()||fs::rename(bak,&src).is_err(){recovered=false;}}
  if recovered{let _=fs::remove_dir_all(&backup);return Err(err)}
  return Err(format!("{err}; nie wszystkie pliki udało się przywrócić. Kopia: {}",backup.display()).into())
 }
 Ok(format!("Zaktualizowano {project} → {}. Kopia poprzednich JAR-ów: {}",dest.file_name().unwrap_or_default().to_string_lossy(),backup.display()))
}
fn install_projects(dir:&Path,mc:&str,loader:&str,projects:&[&str])->R<String>{
 use crate::mod_library as lib;
 let c=client()?;let dst=crate::mod_sets::install_directory(dir,mc,loader)?;fs::create_dir_all(&dst)?;
 let rows=crate::mod_sets::effective(dir,mc,loader)?;
 let known=installed_versions(&c,&rows)?;
 let mut selected=known.clone();let mut dependencies=DependencyCache::default();
 let mut occupied=std::collections::BTreeSet::new();let mut names=std::collections::BTreeSet::new();
 for m in &rows{names.insert(m.name.to_ascii_lowercase());if m.enabled{occupied.extend(m.ids.iter().cloned());}}
 let stamp=std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)?.as_nanos();let stage=dir.join(format!(".venbu-mods-{stamp}"));fs::create_dir(&stage)?;
 let result=(||->R<String>{
  let mut files=Vec::new();let mut skipped=Vec::new();let mut existing=0;
  for &slug in projects{
   let versions=match project_versions(&c,slug,mc,loader){Ok(v)=>v,Err(e)=>{skipped.push(format!("{slug}: {e}"));continue}};
   if let Some(old)=versions.first().and_then(|v|v["project_id"].as_str()).and_then(|p|selected.get(p)){if compatible(old,mc,loader){existing+=1;}else{skipped.push(format!("{slug}: niezgodna wersja obecnego moda"));}continue}
   let mut installed=false;let mut reason=String::from("brak zgodnego wydania");
   for v in versions.into_iter().take(5){
    let mut trial=selected.clone();
    if let Err(err)=resolve_version(&c,v,mc,loader,&mut trial,&mut dependencies).and_then(|_|validate_conflicts(&trial)){reason=err.to_string();continue}
    let mut new_ids=occupied.clone();let mut new_names=names.clone();let mut pending=Vec::new();
    let attempt=(||->R<()>{
     for (project,v) in &trial{if selected.contains_key(project){continue}
      let f=v["files"].as_array().and_then(|a|a.iter().find(|f|f["primary"]==true).or_else(||a.first())).ok_or("Brak pliku moda")?;
      let name=s(&f["filename"])?;let hash=s(&f["hashes"]["sha1"])?;safe_mod_filename(name)?;
      if !lib::active_name(name)||!new_names.insert(name.to_ascii_lowercase()){return Err("Konflikt nazwy moda".into())}
      if hash.len()!=40||!hash.bytes().all(|b|b.is_ascii_hexdigit()){return Err("Nieprawidłowa suma moda".into())}
      let url=reqwest::Url::parse(s(&f["url"])?)?;if url.scheme()!="https"||url.host_str()!=Some("cdn.modrinth.com"){return Err("Nieprawidłowy adres pliku Modrinth".into())}
      let target=stage.join(name);download(&c,url.as_str(),&target,hash)?;
      let m=lib::describe(&target)?;
      if m.error.is_some()||!lib::supports(&m,loader)||m.ids.iter().any(|id|new_ids.contains(id)){return Err("Konflikt identyfikatora lub niezgodny modloader".into())}
      // Respect mods intentionally disabled by the user, including a different version.
      if rows.iter().filter(|r|!r.enabled).any(|r|!r.ids.is_disjoint(&m.ids)||lib::disabled_base(&r.name).is_some_and(|n|n.eq_ignore_ascii_case(name))){return Err("Mod jest celowo wyłączony".into())}
      new_ids.extend(m.ids);pending.push(target);
     }Ok(())
    })();
    match attempt{Ok(())=>{selected=trial;occupied=new_ids;names=new_names;files.extend(pending);installed=true;break;},Err(err)=>reason=err.to_string()}
   }
   if !installed{skipped.push(format!("{slug}: {reason}"));}
  }
  // Reject changes to the mods directory while resolving and downloading.
  let now=crate::mod_sets::effective(dir,mc,loader)?;
  let snapshot=|list:&[lib::ModFile]|list.iter().map(|m|(m.name.clone(),m.ids.clone(),m.enabled)).collect::<Vec<_>>();
  if snapshot(&rows)!=snapshot(&now){return Err("Folder modów zmienił się podczas instalacji; spróbuj ponownie".into())}
  let n=lib::install_new(&stage,&dst,&files)?;
  if n==0&&existing==0{return Err(format!("Nie zainstalowano wymaganych projektów. {}",skipped.join("; ")).into())}
  Ok(format!("Dodano {n} modów (w tym zależności); {existing} projektów już obecnych. Pominięto: {}. Nie usunięto żadnego istniejącego moda.",if skipped.is_empty(){"brak".into()}else{skipped.join(", ")}))
 })();let _=fs::remove_dir_all(&stage);result
}
#[cfg(test)] mod resolver_tests{use super::*;#[test]fn dependency_cache_reuses_metadata(){let c=client().unwrap();let mut cache=DependencyCache::default();let v=serde_json::json!({"id":"v1","project_id":"p1"});cache.exact.insert("v1".into(),v.clone());cache.latest.insert("p1".into(),v.clone());assert_eq!(cache.get(&c,Some("v1"),Some("p1"),"1.21.4","fabric").unwrap(),v);assert_eq!(cache.get(&c,None,Some("p1"),"1.21.4","fabric").unwrap(),v);assert!(cache.get(&c,None,None,"1.21.4","fabric").is_err());}#[test]fn checks_loader_and_version(){let v=serde_json::json!({"game_versions":["1.21.4"],"loaders":["fabric"]});assert!(compatible(&v,"1.21.4","fabric"));assert!(!compatible(&v,"1.21.4","forge"));assert!(!compatible(&v,"1.20.1","fabric"));}#[test]fn detects_conflict(){let mut m=std::collections::BTreeMap::new();m.insert("a".into(),serde_json::json!({"id":"v1","project_id":"a","dependencies":[{"dependency_type":"incompatible","project_id":"b"}]}));assert!(validate_conflicts(&m).is_ok());m.insert("b".into(),serde_json::json!({"id":"v2","project_id":"b"}));assert!(validate_conflicts(&m).is_err());}}
pub fn launch(root:&Path,dir:&Path,ram:u32,smart_ram:bool,zgc:bool,profile:usize,apply_profile:bool,core:crate::performance::CoreSettings,a:Option<&Account>,mc:&str,use_fabric:bool,use_quilt:bool,forge:bool,neo:bool,mut progress:impl FnMut(&str),mut ready:impl FnMut())->R<()> {if [use_fabric,use_quilt,forge,neo].into_iter().filter(|v|*v).count()>1{return Err("Wybierz tylko jeden modloader".into())}safe_component(mc)?;if a.is_some_and(Account::expired){return Err("Sesja Minecraft wygasła; zaloguj się ponownie".into())}progress("Katalog wersji i metadane");let c=client()?;fs::create_dir_all(root)?;fs::create_dir_all(dir)?;let manifest=json(&c,"https://piston-meta.mojang.com/mc/game/version_manifest_v2.json")?;let entry=manifest["versions"].as_array().and_then(|a|a.iter().find(|v|v["id"]==mc)).ok_or("Version missing")?;let metadata_hash=s(&entry["sha1"])?;if metadata_hash.len()!=40||!metadata_hash.bytes().all(|b|b.is_ascii_hexdigit()){return Err("Invalid version metadata hash".into())}let metadata_file=root.join("metadata").join(format!("{metadata_hash}.json"));download(&c,s(&entry["url"])?,&metadata_file,metadata_hash)?;let meta:Value=serde_json::from_slice(&fs::read(&metadata_file)?)?;let base_major=meta["javaVersion"]["majorVersion"].as_u64().unwrap_or(8);let major=if use_fabric{crate::dependency_preflight::select_java(dir,mc,base_major)?}else{base_major};let java_note=format!("Sprawdzanie Java {major} (wymagania gry i modów)");progress(&java_note);let runtime=java(&c,root,major)?;progress("Przygotowanie modloadera");let fabric=if forge||neo { install_forge(&c,root,mc,&runtime,neo,&meta)? }else if use_quilt {let mut url=reqwest::Url::parse("https://meta.quiltmc.org/v3/versions/loader/")?;url.path_segments_mut().map_err(|_|"Invalid Quilt URL")?.pop_if_empty().push(mc);let loaders=json(&c,url.as_str())?;let list=loaders.as_array().ok_or("Quilt unavailable")?;let version=list.iter().filter_map(|v|v["loader"]["version"].as_str()).filter(|v|!v.contains("beta")&&!v.contains("alpha")&&!v.contains("rc")).max_by_key(|v|v.split('.').take(3).map(|n|n.parse::<u32>().unwrap_or(0)).collect::<Vec<_>>()).or_else(||list.first().and_then(|v|v["loader"]["version"].as_str())).ok_or("No Quilt loader")?;url.path_segments_mut().map_err(|_|"Invalid Quilt URL")?.push(version).push("profile").push("json");json(&c,url.as_str())?}else if use_fabric {let loaders=json(&c,&format!("https://meta.fabricmc.net/v2/versions/loader/{mc}"))?;let loader=loaders.as_array().and_then(|a|a.iter().find(|v|v["loader"]["stable"]==true).or_else(||a.first())).ok_or("Fabric unavailable")?;json(&c,&format!("https://meta.fabricmc.net/v2/versions/loader/{mc}/{}/profile/json",s(&loader["loader"]["version"]) ?))?}else{serde_json::json!({"libraries":[],"arguments":{"jvm":[],"game":[]},"mainClass":meta["mainClass"]})};progress("Weryfikacja bibliotek");let libs=root.join("libraries");let natives=root.join("natives").join(mc);fs::create_dir_all(&natives)?;let mut cp=vec![];let libraries=merged_libraries(&meta["libraries"],&fabric["libraries"]);let verified=prefetch_libraries(&c,&libs,&libraries)?;for lib in &libraries{if !allowed(lib){continue}if let Some(artifact)=lib["downloads"].get("artifact"){let p=libs.join(safe_relative(s(&artifact["path"])?)?);if let Some(url)=artifact["url"].as_str().filter(|u|!u.is_empty()){if artifact["sha1"].as_str().is_none_or(str::is_empty)||!verified.contains(&p){download(&c,url,&p,artifact["sha1"].as_str().unwrap_or(""))?;}}else if !p.is_file(){return Err("Missing generated loader library".into())}if p.file_name().and_then(|x|x.to_str()).unwrap_or("").contains("natives-windows"){unpack(&p,&natives)?;}cp.push(p);}else if lib.get("name").is_some() && lib.get("natives").is_none() && lib.get("downloads").is_none(){let rel=maven(s(&lib["name"])?)?;let p=libs.join(safe_relative(&rel)?);let url=format!("{}/{}",lib["url"].as_str().unwrap_or("https://libraries.minecraft.net/").trim_end_matches('/'),rel);let checksum=p.with_extension("jar.venbu-sha1");let stored=fs::read_to_string(&checksum).ok();let hash=if let Some(h)=stored.as_deref().map(str::trim).filter(|h|h.len()==40&&h.bytes().all(|b|b.is_ascii_hexdigit())){h.to_owned()}else{let raw=c.get(format!("{url}.sha1")).send()?.error_for_status()?.text()?;raw.split_whitespace().next().ok_or("Missing checksum")?.to_owned()};download(&c,&url,&p,&hash)?;if stored.as_deref().map(str::trim)!=Some(hash.as_str()){fs::write(checksum,&hash)?;}cp.push(p);}if let Some(classifier)=lib["natives"]["windows"].as_str(){let key=classifier.replace("${arch}","64");let d=&lib["downloads"]["classifiers"][key];let p=libs.join(safe_relative(s(&d["path"])?)?);if s(&d["sha1"])?.is_empty()||!verified.contains(&p){download(&c,s(&d["url"])?,&p,s(&d["sha1"])?)?;}unpack(&p,&natives)?;}}
progress("Weryfikacja pliku gry");let jar=root.join("versions").join(mc).join(format!("{mc}.jar"));download(&c,s(&meta["downloads"]["client"]["url"])?,&jar,s(&meta["downloads"]["client"]["sha1"])?)?;if !forge&&!neo || fabric["jar"].as_str().unwrap_or(mc)==mc {cp.push(jar);}progress("Weryfikacja i pobieranie zasobów");let assets=root.join("assets");let index=&meta["assetIndex"];let id=index["id"].as_str().unwrap_or("legacy");safe_component(id)?;let ip=assets.join("indexes").join(format!("{id}.json"));let idx:Value=if let Some(url)=index["url"].as_str(){download(&c,url,&ip,index["sha1"].as_str().unwrap_or(""))?;serde_json::from_slice(&fs::read(ip)?)?}else{serde_json::json!({"objects":{}})};let objects=idx["objects"].as_object().ok_or("Assets missing")?;let jobs=asset_hashes(objects)?;let next=std::sync::atomic::AtomicUsize::new(0);let stop=std::sync::atomic::AtomicBool::new(false);
std::thread::scope(|scope|->R<()>{
 let workers=crate::performance::asset_workers(crate::performance::logical_cpus(),jobs.len());
 let mut handles=vec![];
 for _ in 0..workers{
  let c=&c;let assets=&assets;let jobs=&jobs;let next=&next;let stop=&stop;
  handles.push(scope.spawn(move||->Result<(),String>{loop{
   if stop.load(std::sync::atomic::Ordering::Relaxed){break}
   let i=next.fetch_add(1,std::sync::atomic::Ordering::Relaxed);
   let Some(h)=jobs.get(i)else{break};
   if let Err(e)=download_lazy(c,||format!("https://resources.download.minecraft.net/{}/{}",&h[..2],h),&assets.join("objects").join(&h[..2]).join(h),h){stop.store(true,std::sync::atomic::Ordering::Relaxed);return Err(e.to_string())}
  }Ok(())}));
 }
 let mut error=None;for h in handles{match h.join(){Ok(Ok(()))=>{},Ok(Err(e))=>{error.get_or_insert(e);},Err(_)=>{stop.store(true,std::sync::atomic::Ordering::Relaxed);error.get_or_insert("Asset worker panic".into());}}}if let Some(e)=error{return Err(e.into())}Ok(())
})?;
if idx["virtual"]==true||idx["map_to_resources"]==true {for (name,obj) in objects {let rel=Path::new(name);if rel.components().any(|c|!matches!(c,std::path::Component::Normal(_))){return Err("Invalid asset path".into())}let h=s(&obj["hash"])?;let from=assets.join("objects").join(&h[..2]).join(h);for folder in [if idx["virtual"]==true{Some(assets.join("virtual").join(id))}else{None},if idx["map_to_resources"]==true{Some(dir.join("resources"))}else{None}].into_iter().flatten(){let to=folder.join(rel);if !to.exists(){fs::create_dir_all(to.parent().ok_or("asset parent")?)?;fs::copy(&from,to)?;}}}}// Repair validates/downloads official files without launching or touching game options/mods.
 let Some(a)=a else{progress("Sprawdzanie plików zakończone");return Ok(())};
 if a.expired(){return Err("Sesja Minecraft wygasła; zaloguj się ponownie".into())}
 progress("Przygotowanie instancji i ustawień");let java=runtime;if use_fabric {install_core(dir,mc)?;}let runtime_mods=if use_fabric{Some(crate::mod_sets::runtime_list(dir,mc)?)}else{None};if apply_profile&&["1.20.6","1.21","1.21.1","1.21.2","1.21.3","1.21.4"].contains(&mc){optimize(dir,profile)?;}let classpath=std::env::join_paths(cp)?.to_string_lossy().into_owned();let vars:HashMap<&str,String>=HashMap::from([("natives_directory",natives.display().to_string()),("launcher_name","Venbu".into()),("launcher_version",env!("CARGO_PKG_VERSION").into()),("classpath",classpath),("auth_player_name",a.name.clone()),("version_name",fabric["id"].as_str().unwrap_or(mc).into()),("game_directory",dir.display().to_string()),("assets_root",assets.display().to_string()),("assets_index_name",id.into()),("auth_uuid",a.uuid.clone()),("auth_access_token",a.token.clone()),("clientid",String::new()),("auth_xuid",String::new()),("user_type","msa".into()),("version_type",entry["type"].as_str().unwrap_or("release").into()),("auth_session",format!("token:{}:{}",a.token,a.uuid)),("user_properties","{}".into()),("game_assets",if idx["virtual"]==true{assets.join("virtual").join(id).display().to_string()}else{assets.display().to_string()}),("library_directory",libs.display().to_string()),("classpath_separator",";".into())]);let expand=|x:String|expand_argument(&x,&vars);let(total,available)=crate::performance::memory();if available<4{return Err("Za mało dostępnej pamięci RAM (minimum 4 GB przed startem)".into())}let plan=crate::performance::plan(total,available,runtime_mods.as_ref().map(|m|m.count).unwrap_or_else(||crate::performance::mod_count(dir)),if smart_ram{None}else{Some(ram)},zgc);let learning_key=core_context(dir,mc,&fabric,profile,plan.ram,major,core,runtime_mods.as_ref().map(|m|m.rows.as_slice()));
 let preferred=if core.learn_modules&&!core.safe_mode&&use_fabric{crate::performance::preferred_from_log(&dir.join("venbu-game.log"),&learning_key)&core.modules}else{0};
 let mut cmd=Command::new(java);hide_game_console(&mut cmd);cmd.args(core.flags(profile)).arg(format!("-Dvenbu.preferred={preferred}")).arg("-Dvenbu.targetFps=0");if let Some(list)=&runtime_mods{cmd.args(&list.args);}cmd.current_dir(dir).arg(format!("-Xms{}G",plan.initial)).arg(format!("-Xmx{}G",plan.ram));cmd.args(crate::performance::jvm_flags(major,zgc,plan.ram));if meta["arguments"]["jvm"].is_null(){cmd.arg(format!("-Djava.library.path={}",natives.display())).arg("-cp").arg(vars["classpath"].clone());}for x in args(&meta["arguments"]["jvm"]).into_iter().chain(args(&fabric["arguments"]["jvm"])){cmd.arg(expand(x));}if let Some(log)=meta["logging"]["client"]["file"].as_object(){let id=log.get("id").and_then(Value::as_str).ok_or("Logging id missing")?;safe_component(id)?;let path=root.join("assets").join("log_configs").join(id);download(&c,s(&meta["logging"]["client"]["file"]["url"])?,&path,meta["logging"]["client"]["file"]["sha1"].as_str().unwrap_or(""))?;if let Some(arg)=meta["logging"]["client"]["argument"].as_str(){cmd.arg(arg.replace("${path}",&path.display().to_string()));}}cmd.arg(s(&fabric["mainClass"])?);let game_args=merged_game_args(&meta,&fabric);for x in game_args{cmd.arg(expand(x));}progress("Uruchamianie procesu Minecraft");let log_path=dir.join("venbu-game.log");if log_path.is_file(){let _=fs::copy(&log_path,dir.join("venbu-game.previous.log"));}let log=fs::File::create(&log_path)?;
 let mut log=log;use std::io::Write;writeln!(log,"VENBU_CONTEXT {learning_key}")?;
 cmd.stdout(Stdio::from(log.try_clone()?)).stderr(Stdio::from(log));
 let recovery=use_fabric&&core.recover_start&&!core.safe_mode&&(core.metrics||(profile==0&&core.modules!=0));
 let mut child=cmd.spawn()?;progress("Oczekiwanie na okno Minecrafta i sprawdzanie stabilności startu");
 if let Some(exit)=early_exit(&mut child,&mut progress)?{
  if exit.success()||!recovery||crate::diagnostics::dependency_failure(dir){return Err(format!("Minecraft zakończył proces podczas startu ({exit}). Sprawdź lokalny log gry.").into())}
  let mut safe=core;safe.safe_mode=true;
  let mut retry=Command::new(cmd.get_program());hide_game_console(&mut retry);retry.current_dir(dir).args(safe.flags(profile)).arg("-Dvenbu.preferred=0");
  retry.args(cmd.get_args().skip(core.flags(profile).len()+1));drop(cmd);
  let failed=dir.join(format!("venbu-game.failed-start-{}.log",std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)?.as_nanos()));
  fs::rename(&log_path,&failed)?;
  let mut log=fs::File::create(&log_path)?;writeln!(log,"VENBU_SAFE_RETRY early_exit={exit}")?;
  retry.stdout(Stdio::from(log.try_clone()?)).stderr(Stdio::from(log));
  progress("Ponowny start z wyłączonymi optymalizacjami Core (jedna próba)");
  child=retry.spawn()?;drop(retry);
  if let Some(exit)=early_exit(&mut child,&mut progress)?{return Err(format!("Start w trybie awaryjnym też zakończony ({exit}). Logi zachowane.").into())}
 }
 ready();progress("Minecraft działa — Venbu monitoruje proces gry");
 let exit=child.wait()?;
 if !exit.success(){return Err(format!("Minecraft zakończył się błędem ({exit}). Log gry został zachowany.").into())}
 Ok(())
}
fn hide_game_console(cmd:&mut Command){
 #[cfg(windows)]{use std::os::windows::process::CommandExt;cmd.creation_flags(0x08000000);}
 #[cfg(not(windows))]let _=cmd;
}
#[cfg(any(windows,test))]
fn is_game_window_class(name:&str)->bool{name=="GLFW30"}
#[cfg(windows)]
fn game_window(pid:u32)->bool{
 use std::ffi::c_void;
 #[link(name="user32")]extern "system"{
  fn EnumWindows(callback:extern "system" fn(*mut c_void,isize)->i32,data:isize)->i32;
  fn GetWindowThreadProcessId(window:*mut c_void,pid:*mut u32)->u32;
  fn IsWindowVisible(window:*mut c_void)->i32;
  fn GetClassNameW(window:*mut c_void,name:*mut u16,len:i32)->i32;
  fn GetClientRect(window:*mut c_void,rect:*mut Rect)->i32;
 }
 #[repr(C)]struct Rect{left:i32,top:i32,right:i32,bottom:i32}
 struct Probe{pid:u32,found:bool}
 extern "system" fn visit(window:*mut c_void,data:isize)->i32{
  let probe=unsafe{&mut *(data as *mut Probe)};let mut pid=0;let mut rect=Rect{left:0,top:0,right:0,bottom:0};
  unsafe{
   GetWindowThreadProcessId(window,&mut pid);
   if pid==probe.pid&&IsWindowVisible(window)!=0{
    let mut name=[0u16;128];let n=GetClassNameW(window,name.as_mut_ptr(),name.len() as i32);
    // Fabric error dialogs are AWT/Swing windows, not the GLFW game window.
    if n>0&&is_game_window_class(&String::from_utf16_lossy(&name[..n as usize]))&&GetClientRect(window,&mut rect)!=0&&rect.right-rect.left>=320&&rect.bottom-rect.top>=200{probe.found=true;return 0}
   }
  }
  1
 }
 let mut probe=Probe{pid,found:false};unsafe{EnumWindows(visit,(&mut probe as *mut Probe) as isize);}probe.found
}
fn early_exit(child:&mut std::process::Child,progress:&mut impl FnMut(&str))->R<Option<std::process::ExitStatus>>{
 let start=std::time::Instant::now();let mut warned=false;
 #[cfg(windows)]let mut visible=0u32;
 loop{
  if let Some(exit)=child.try_wait()?{return Ok(Some(exit))}
  #[cfg(windows)]{
   // A console window does not qualify: Java is launched with CREATE_NO_WINDOW.
   visible=if game_window(child.id()){visible.saturating_add(1)}else{0};
   if start.elapsed().as_secs()>=20&&visible>=20{return Ok(None)}
   if !warned&&start.elapsed().as_secs()>=120{warned=true;progress("Nie potwierdzono okna gry. Zamknij ewentualny komunikat Fabric; Venbu pozostaje otwarty i czeka na zakończenie procesu.")}
  }
  #[cfg(not(windows))]if start.elapsed().as_secs()>=30{return Ok(None)}
  std::thread::sleep(std::time::Duration::from_millis(250));
 }
}
fn core_context(dir:&Path,mc:&str,loader:&Value,profile:usize,ram:u32,major:u64,core:crate::performance::CoreSettings,selected:Option<&[crate::mod_library::ModFile]>)->String{
 let mut h=Sha1::new();
 let cpu=std::env::var("PROCESSOR_IDENTIFIER").unwrap_or_default();
 let total=crate::performance::memory().0;
 h.update(format!("{}|{mc}|{}|{profile}|{ram}|{major}|{cpu}|{total}|{}|{}|{}|{}",env!("CARGO_PKG_VERSION"),loader["id"],crate::performance::logical_cpus(),core.modules&15,core.smart_chunks,core.profile_render));
 let mut mods=Vec::new();
 let fallback=if selected.is_none(){crate::mod_library::scan(dir).unwrap_or_default()}else{Vec::new()};
 for row in selected.unwrap_or(&fallback).iter().filter(|r|r.enabled){if let Ok(m)=plain_meta(&row.path){mods.push(format!("{}:{}:{:?}",row.path.strip_prefix(dir).unwrap_or(&row.path).display(),m.len(),m.modified().ok()));}}
 mods.sort_unstable();for m in mods{h.update(m.as_bytes());h.update([0]);}format!("{:x}",h.finalize())
}

fn install_core(dir:&Path,mc:&str)->R<()> {
 safe_component(mc)?;
 if mc=="1.21.4"{
  return install_core_bytes(dir,mc,include_bytes!("../core/build/libs/venbu-core-1.0.1.jar"),"venbu-core-0.3.0.jar")
 }
 let exe=std::env::current_exe()?;let Some(parent)=exe.parent()else{return Ok(())};
 let name=format!("venbu-core-{mc}.jar");
 let path=parent.join("core-versions").join(&name);
 if !path.is_file(){return Ok(())}
 if fs::metadata(&path)?.len()>32*1024*1024{return Err("Venbu Core JAR too large".into())}
 install_core_bytes(dir,mc,&fs::read(path)?,&name)
}
fn core_metadata(bytes:&[u8])->R<Value>{
 let mut archive=zip::ZipArchive::new(std::io::Cursor::new(bytes))?;
 let entry=archive.by_name("fabric.mod.json")?;
 let metadata:Value=serde_json::from_reader(entry.take(1048576))?;
 Ok(metadata)
}
fn core_digest(bytes:&[u8])->String{format!("{:x}",sha2::Sha256::digest(bytes))}
fn core_receipt(dir:&Path,bytes:&[u8])->PathBuf{dir.join(format!("{}.receipt",core_digest(bytes)))}
fn write_core_receipt(dir:&Path,bytes:&[u8],name:&str)->R<()>{
 use std::io::Write;
 let p=core_receipt(dir,bytes);
 if p.exists(){if fs::read_to_string(&p)?!=name{return Err("Core receipt mismatch".into())}return Ok(())}
 let mut f=fs::OpenOptions::new().create_new(true).write(true).open(p)?;f.write_all(name.as_bytes())?;f.sync_all()?;Ok(())
}
fn install_core_bytes(dir:&Path,mc:&str,bytes:&[u8],name:&str)->R<()>{
 use std::io::Write;
 safe_component(name)?;
 let meta=core_metadata(bytes)?;
 if meta["id"]!="venbu_core"||meta["depends"]["minecraft"]!=mc{return Err("Niekompatybilny Venbu Core".into())}
 let mods=dir.join("mods");let managed=dir.join("venbu-core-managed");fs::create_dir_all(&mods)?;fs::create_dir_all(&managed)?;
 let dest=mods.join(name);
 for entry in fs::read_dir(&mods)?{
  let p=entry?.path();if p==dest||p.extension().and_then(|x|x.to_str())!=Some("jar"){continue}
  let mut z=zip::ZipArchive::new(fs::File::open(&p)?)?;
  if let Ok(f)=z.by_name("fabric.mod.json"){let v:Value=serde_json::from_reader(f.take(1048576))?;if v["id"]=="venbu_core"{return Err("Przenieś dodatkowy Venbu Core poza folder mods".into())}};
 }
 let old=if dest.exists(){
  if fs::symlink_metadata(&dest)?.file_type().is_symlink()||fs::metadata(&dest)?.len()>32*1024*1024{return Err("Invalid installed Core file".into())}
  let old=fs::read(&dest)?;
  if old==bytes{write_core_receipt(&managed,bytes,name)?;return Ok(())}
  if fs::read_to_string(core_receipt(&managed,&old)).ok().as_deref()!=Some(name){return Err("Istniejący Venbu Core nie jest zarządzany przez tę wersję. Przenieś go poza mods, aby zachować kopię.".into())}
  Some(old)
 }else{None};
 let stamp=std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)?.as_nanos();
 let stage=managed.join(format!(".core-{}-{stamp}.part",std::process::id()));
 let mut f=fs::OpenOptions::new().create_new(true).write(true).open(&stage)?;
 if let Err(err)=f.write_all(bytes).and_then(|_|f.sync_all()){drop(f);let _=fs::remove_file(stage);return Err(err.into())}drop(f);
 let backup=managed.join(format!("backup-{stamp}-{name}"));
 let result=(||->R<()>{
  write_core_receipt(&managed,bytes,name)?;
  if old.is_some(){fs::rename(&dest,&backup)?;}
  if let Err(err)=fs::rename(&stage,&dest){if old.is_some(){let _=fs::rename(&backup,&dest);}return Err(err.into())}
  Ok(())
 })();if result.is_err(){let _=fs::remove_file(&stage);}result
}
#[cfg(test)]mod core_install_tests{
 use super::*;
 fn jar(mc:&str,version:&str)->Vec<u8>{
  use std::io::Write;
  let mut z=zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
  z.start_file("fabric.mod.json",zip::write::SimpleFileOptions::default()).unwrap();
  z.write_all(&serde_json::to_vec(&serde_json::json!({"id":"venbu_core","version":version,"depends":{"minecraft":mc}})).unwrap()).unwrap();
  z.finish().unwrap().into_inner()
 }
 #[test]fn managed_update_and_version_check(){
  let dir=std::env::temp_dir().join(format!("venbu-core-test-{}",std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()));
  fs::create_dir_all(&dir).unwrap();
  let a=jar("1.21.4","1");let b=jar("1.21.4","2");
  assert!(install_core_bytes(&dir,"1.21.3",&a,"venbu-core-0.3.0.jar").is_err());
  install_core_bytes(&dir,"1.21.4",&a,"venbu-core-0.3.0.jar").unwrap();
  install_core_bytes(&dir,"1.21.4",&b,"venbu-core-0.3.0.jar").unwrap();
  assert_eq!(fs::read(dir.join("mods/venbu-core-0.3.0.jar")).unwrap(),b);
  assert!(fs::read_dir(dir.join("venbu-core-managed")).unwrap().flatten().any(|e|e.file_name().to_string_lossy().starts_with("backup-")));
  fs::remove_dir_all(dir).unwrap();
 }
}
// Official installer UI fallback supports installers without a headless client flag.
fn install_forge(c:&reqwest::blocking::Client,root:&Path,mc:&str,java:&Path,neo:bool,meta:&Value)->R<Value>{
 let (base,artifact,version)=if neo && mc!="1.20.1" {
  let nums:Vec<_>=mc.split('.').collect();if nums.len()<2||nums[0]!="1"||nums.iter().any(|n|n.parse::<u32>().is_err()){return Err("NeoForge: unsupported version numbering".into())}
  let prefix=format!("{}.{}.",nums[1],nums.get(2).unwrap_or(&"0"));
  let xml=c.get("https://maven.neoforged.net/releases/net/neoforged/neoforge/maven-metadata.xml").send()?.error_for_status()?.text()?;
  let ver=xml.split("<version>").skip(1).filter_map(|v|v.split("</version>").next()).filter(|v|v.starts_with(&prefix)&&!v.contains('-')).last().ok_or("No stable NeoForge for this version")?.to_owned();
  ("https://maven.neoforged.net/releases/net/neoforged/neoforge","neoforge",ver)
 }else if neo { ("https://maven.neoforged.net/releases/net/neoforged/forge","forge","1.20.1-47.1.106".to_owned()) }else{
 let promos=json(c,"https://files.minecraftforge.net/net/minecraftforge/forge/promotions_slim.json")?;let v=promos["promos"][format!("{mc}-recommended")].as_str().or_else(||promos["promos"][format!("{mc}-latest")].as_str()).ok_or("Forge unavailable")?;
 ("https://maven.minecraftforge.net/net/minecraftforge/forge","forge",format!("{mc}-{v}"))};
 let url=format!("{base}/{version}/{artifact}-{version}-installer.jar");let installer=root.join("installers").join(format!("{artifact}-{version}-installer.jar"));let hash=c.get(format!("{url}.sha1")).send()?.error_for_status()?.text()?;download(c,&url,&installer,hash.trim())?;
 let (id,profile)={let mut z=zip::ZipArchive::new(fs::File::open(&installer)?)?;let p:Value=serde_json::from_reader(z.by_name("install_profile.json")?)?;let v:Value=if p.get("versionInfo").is_some(){p["versionInfo"].clone()}else{serde_json::from_reader(z.by_name("version.json")?)?};(s(&v["id"])?.to_owned(),v)};
 safe_component(&id)?;
 let target=root.join("versions").join(&id).join(format!("{id}.json"));if target.is_file(){let installed:Value=serde_json::from_slice(&fs::read(&target)?)?;if installed["id"]==profile["id"]{return Ok(installed)}}
 let vanilla=root.join("versions").join(mc);fs::create_dir_all(&vanilla)?;fs::write(vanilla.join(format!("{mc}.json")),serde_json::to_vec(meta)?)?;download(c,s(&meta["downloads"]["client"]["url"])?,&vanilla.join(format!("{mc}.jar")),s(&meta["downloads"]["client"]["sha1"])?)?;
 let profiles=root.join("launcher_profiles.json");if !profiles.exists(){fs::write(profiles,b"{\"profiles\":{}}")?;}
 let status=Command::new(java).arg("-jar").arg(&installer).arg("--installClient").arg(root).status()?;
 if !status.success()||!target.is_file(){let _=Command::new(java).arg("-jar").arg(&installer).status()?;}if !target.is_file(){return Err(format!("Installer did not finish. Open {} and select Install client, directory: {}",installer.display(),root.display()).into())}
 let installed:Value=serde_json::from_slice(&fs::read(target)?)?;if installed["id"]!=profile["id"]{return Err("Unexpected installed profile".into())}Ok(installed)
}

#[cfg(test)] mod compatibility_tests {use super::*;#[test]fn maven_classifier_extension(){assert_eq!(maven("a.b:c:1:win@zip").unwrap(),"a/b/c/1/c-1-win.zip");}#[test]fn legacy_quoted(){assert_eq!(legacy_args("--name \"two words\" --demo"),vec!["--name","two words","--demo"]);}#[test]fn loader_overrides(){let a=serde_json::json!([{"name":"a:b:1"},{"name":"a:b:1:natives"}]);let b=serde_json::json!([{"name":"a:b:2"}]);let v=merged_libraries(&a,&b);assert_eq!(v.len(),2);assert_eq!(v[0]["name"],"a:b:2");}}

fn safe_component(s:&str)->R<()> {
 let stem=s.split('.').next().unwrap_or("").to_ascii_uppercase();
 let reserved=matches!(stem.as_str(),"CON"|"PRN"|"AUX"|"NUL")||((stem.starts_with("COM")||stem.starts_with("LPT"))&&stem.len()==4&&matches!(stem.as_bytes()[3],b'1'..=b'9'));
 if reserved||s.len()>255||s.is_empty()||s=="."||s==".."||s.ends_with('.')||!s.bytes().all(|b|b.is_ascii_alphanumeric()||matches!(b,b'.'|b'_'|b'-'|b'+')) {return Err("Invalid path component".into())}
 Ok(())
}
fn safe_relative(s:&str)->R<&Path>{
 if s.is_empty()||s.split('/').any(|p|safe_component(p).is_err()){return Err("Invalid library path".into())}
 let p=Path::new(s);if p.components().any(|c|!matches!(c,std::path::Component::Normal(_))){return Err("Invalid library path".into())}Ok(p)
}
// Expand placeholders in one pass. Inserted values must never be treated as
// more placeholders (e.g. a folder name containing literal ${auth_uuid}).
fn expand_argument(input:&str,vars:&HashMap<&str,String>)->String{
 let Some(_)=input.find("${")else{return input.to_owned()};
 let mut out=String::with_capacity(input.len());let mut rest=input;
 while let Some(start)=rest.find("${"){
  out.push_str(&rest[..start]);
  let field=&rest[start+2..];
  let Some(end)=field.find('}')else{out.push_str(&rest[start..]);return out};
  if let Some(value)=vars.get(&field[..end]){out.push_str(value)}else{out.push_str(&rest[start..start+end+3]);}
  rest=&field[end+1..];
 }
 out.push_str(rest);out
}
// A legacy loader's complete argument string supersedes the vanilla legacy string.
fn merged_game_args(meta:&Value,loader:&Value)->Vec<String>{
 if let Some(old)=loader["minecraftArguments"].as_str(){return legacy_args(old)}
 let mut a=if let Some(old)=meta["minecraftArguments"].as_str(){legacy_args(old)}else{args(&meta["arguments"]["game"])};
 a.extend(args(&loader["arguments"]["game"]));a
}
#[cfg(test)]mod launch_compat_tests{
 use super::*;
 #[test]fn reserved_devices(){for name in ["CON","nul.jar","COM1.txt","LPT9","aux.zip"]{assert!(safe_component(name).is_err());}assert!(safe_component("com10.jar").is_ok());}
 #[test]fn safe_paths(){assert!(safe_relative("org/example/1.0/example-1.0.jar").is_ok());for x in ["../bad.jar","C:/bad.jar","/bad.jar","a\\b.jar","a//b.jar","a/../b.jar","a./b.jar"]{assert!(safe_relative(x).is_err(),"{x}");}}
 #[test]fn loader_legacy_replaces(){let m=serde_json::json!({"minecraftArguments":"--username vanilla"});let l=serde_json::json!({"minecraftArguments":"--username loader","arguments":{"game":["--extra"]}});assert_eq!(merged_game_args(&m,&l),vec!["--username","loader"]);}
 #[test]
 fn legacy_empty_arguments_reach_the_game() {
     let args = serde_json::json!({"minecraftArguments": r#""""#});
     assert_eq!(merged_game_args(&args, &Value::Null), [""]);
     let loader = serde_json::json!({"minecraftArguments": r#"--name ""  "" --dir "C:\Game Files" pre" two"post "" "#});
     assert_eq!(merged_game_args(&args, &loader), ["--name", "", "", "--dir", r"C:\Game Files", "pre twopost", ""]);
     assert!(legacy_args("  \t\n").is_empty());
 }
 #[test]fn placeholders_are_expanded_once(){
  let vars=HashMap::from([("game_directory","C:/games/${auth_uuid}".to_owned()),("auth_uuid","123".to_owned())]);
  assert_eq!(expand_argument("${game_directory} ${auth_uuid} ${unknown}",&vars),"C:/games/${auth_uuid} 123 ${unknown}");
  assert_eq!(expand_argument("unclosed ${abc",&vars),"unclosed ${abc");
 }
 #[test]fn distinct_library_extensions_are_preserved(){
  let a=serde_json::json!([{"name":"a:b:1"},{"name":"a:b:1@zip"}]);
  let b=serde_json::json!([{"name":"a:b:2@jar"}]);
  let result=merged_libraries(&a,&b);assert_eq!(result.len(),2);assert_eq!(result[0]["name"],"a:b:2@jar");assert_eq!(result[1]["name"],"a:b:1@zip");
 }
 #[test]fn modern_appends(){let m=serde_json::json!({"arguments":{"game":["--a","1"]}});let l=serde_json::json!({"arguments":{"game":["--b","2"]}});assert_eq!(merged_game_args(&m,&l),vec!["--a","1","--b","2"]);}
}


#[cfg(test)]mod auth_diagnostic_tests{
 use super::*;
 #[test]fn recognizes_registration_denial_without_leaking_body(){
  let v=serde_json::json!({"error":"Forbidden","errorMessage":"Invalid app registration, see https://aka.ms/AppRegInfo","access_token":"SECRET_TOKEN","path":"PRIVATE_PATH"});
  let d=auth_diagnostic(&v);assert!(d.contains("Invalid app registration"));assert!(!d.contains("SECRET_TOKEN"));assert!(!d.contains("PRIVATE_PATH"));
 }
 #[test]fn ignores_unknown_messages_and_identifiers(){
  let v=serde_json::json!({"error":"TOKEN_SECRET","message":"Bearer TOKEN_SECRET","username":"PRIVATE_NAME"});
  let d=auth_diagnostic(&v);assert!(!d.contains("TOKEN_SECRET"));assert!(!d.contains("PRIVATE_NAME"));assert!(d.contains("Brak rozpoznanego"));
 }
 #[test]fn recognizes_xbox_numeric_error(){assert!(auth_diagnostic(&serde_json::json!({"XErr":2148916238u64})).contains("2148916238"));}
}

#[cfg(test)]mod startup_window_tests{use super::*;#[test]fn fabric_error_dialog_is_not_game_window(){assert!(is_game_window_class("GLFW30"));for name in ["SunAwtFrame","SunAwtDialog","#32770","ConsoleWindowClass",""]{assert!(!is_game_window_class(name));}}}
