//! Optional DPAPI-protected, short-lived Minecraft sessions. No Microsoft passwords or refresh tokens.
use std::{path::Path,io::{self,Read,Write},time::{SystemTime,UNIX_EPOCH,Instant,Duration}};
use crate::engine::Account;
#[derive(serde::Serialize,serde::Deserialize)]
struct Stored{client_id:String,accounts:Vec<Record>}
#[derive(serde::Serialize,serde::Deserialize)]
struct Record{name:String,uuid:String,token:String,expires:u64}
fn epoch()->u64{SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs()}
const LIMIT:usize=256*1024;
#[cfg(windows)]
fn crypt(input:&[u8],encrypt:bool)->io::Result<Vec<u8>>{
 use std::ffi::c_void;
 #[repr(C)]struct Blob{len:u32,data:*mut u8}
 #[link(name="crypt32")]extern "system"{
  fn CryptProtectData(input:*const Blob,description:*const u16,entropy:*const Blob,reserved:*mut c_void,prompt:*mut c_void,flags:u32,out:*mut Blob)->i32;
  fn CryptUnprotectData(input:*const Blob,description:*mut *mut u16,entropy:*const Blob,reserved:*mut c_void,prompt:*mut c_void,flags:u32,out:*mut Blob)->i32;
 }
 #[link(name="kernel32")]extern "system"{fn LocalFree(mem:*mut c_void)->*mut c_void;}
 let in_blob=Blob{len:input.len().try_into().map_err(|_|io::ErrorKind::InvalidData)?,data:input.as_ptr() as *mut u8};
 let mut out=Blob{len:0,data:std::ptr::null_mut()};
 let ok=unsafe{if encrypt{CryptProtectData(&in_blob,std::ptr::null(),std::ptr::null(),std::ptr::null_mut(),std::ptr::null_mut(),1,&mut out)}else{CryptUnprotectData(&in_blob,std::ptr::null_mut(),std::ptr::null(),std::ptr::null_mut(),std::ptr::null_mut(),1,&mut out)}};
 if ok==0{return Err(io::Error::last_os_error())}
 if out.data.is_null(){return Err(io::ErrorKind::InvalidData.into())}
 let result=if out.len as usize<=LIMIT{Ok(unsafe{std::slice::from_raw_parts(out.data,out.len as usize)}.to_vec())}else{Err(io::ErrorKind::InvalidData.into())};
 unsafe{LocalFree(out.data.cast());}result
}
#[cfg(not(windows))]
fn crypt(_: &[u8],_:bool)->io::Result<Vec<u8>>{Err(io::ErrorKind::Unsupported.into())}
pub fn clear(root:&Path)->io::Result<()>{match std::fs::remove_file(root.join("sessions.dpapi")){Ok(())=>Ok(()),Err(e) if e.kind()==io::ErrorKind::NotFound=>Ok(()),Err(e)=>Err(e)}}
pub fn save(root:&Path,client_id:&str,accounts:&[Account])->io::Result<()>{
 let records=accounts.iter().filter(|a|!a.expired()).take(8).map(|a|Record{name:a.name.clone(),uuid:a.uuid.clone(),token:a.token.clone(),expires:epoch().saturating_add(a.expires.saturating_duration_since(Instant::now()).as_secs().min(86400))}).collect::<Vec<_>>();
 if records.is_empty(){return clear(root)}
 let plain=serde_json::to_vec(&Stored{client_id:client_id.into(),accounts:records})?;if plain.len()>LIMIT{return Err(io::ErrorKind::InvalidData.into())}
 let encrypted=crypt(&plain,true)?;std::fs::create_dir_all(root)?;
 let mut tmp=tempfile::NamedTempFile::new_in(root)?;tmp.write_all(&encrypted)?;tmp.as_file().sync_all()?;tmp.persist(root.join("sessions.dpapi"))?;Ok(())
}
pub fn load(root:&Path,client_id:&str)->io::Result<Vec<Account>>{
 let mut bytes=Vec::new();match std::fs::File::open(root.join("sessions.dpapi")){Ok(f)=>{f.take((LIMIT+1) as u64).read_to_end(&mut bytes)?;},Err(e) if e.kind()==io::ErrorKind::NotFound=>return Ok(vec![]),Err(e)=>return Err(e)}
 if bytes.len()>LIMIT{return Err(io::ErrorKind::InvalidData.into())}
 let stored:Stored=serde_json::from_slice(&crypt(&bytes,false)?)?;if stored.client_id!=client_id{return Ok(vec![])}
 let now=epoch();Ok(stored.accounts.into_iter().take(8).filter(|r|r.expires>now&&r.expires-now<=86400&&r.uuid.len()==32&&r.uuid.bytes().all(|b|b.is_ascii_hexdigit())&&!r.name.is_empty()&&r.name.len()<=16&&r.name.bytes().all(|b|b.is_ascii_alphanumeric()||b==b'_')&&!r.token.is_empty()&&r.token.len()<=32768).map(|r|Account{name:r.name,uuid:r.uuid,token:r.token,expires:Instant::now()+Duration::from_secs(r.expires-now)}).collect())
}
#[cfg(all(test,windows))]mod tests{use super::*;#[test]fn encrypted_roundtrip(){let d=tempfile::tempdir().unwrap();let a=Account{name:"Test".into(),uuid:"a".repeat(32),token:"dummy-test-token".into(),expires:Instant::now()+Duration::from_secs(60)};save(d.path(),"app",&[a]).unwrap();let bytes=std::fs::read(d.path().join("sessions.dpapi")).unwrap();assert!(!bytes.windows(b"dummy-test-token".len()).any(|x|x==b"dummy-test-token"));assert_eq!(load(d.path(),"app").unwrap().len(),1);assert!(load(d.path(),"other").unwrap().is_empty());clear(d.path()).unwrap();assert!(load(d.path(),"app").unwrap().is_empty());}}
