//! Refresh token storage, scoped to the current Windows user with DPAPI.
//! No plaintext credential file or fallback. Tokens never enter settings.json.
use std::{fs,io::{Read,Write},path::Path};
use serde::{Serialize,Deserialize};
const MAX:usize=64*1024;
#[derive(Serialize,Deserialize)]
struct Saved{client_id:String,refresh_token:String}
fn path(root:&Path)->std::path::PathBuf{root.join("session.dpapi")}
pub fn exists(root:&Path)->bool{path(root).is_file()}
pub fn clear(root:&Path)->std::io::Result<()>{
 match fs::remove_file(path(root)){Ok(())=>Ok(()),Err(e) if e.kind()==std::io::ErrorKind::NotFound=>Ok(()),Err(e)=>Err(e)}
}
pub fn save(root:&Path,id:&str,token:&str)->Result<(),String>{
 if token.is_empty()||token.len()>MAX/2{return Err("Nieprawidłowa długość tokenu sesji".into())}
 let raw=serde_json::to_vec(&Saved{client_id:id.into(),refresh_token:token.into()}).map_err(|_|"Nie można przygotować sesji")?;
 let encrypted=crypt(&raw,true)?;
 fs::create_dir_all(root).map_err(|_|"Nie można utworzyć folderu sesji")?;
 let mut tmp=tempfile::NamedTempFile::new_in(root).map_err(|_|"Nie można zapisać sesji")?;
 tmp.write_all(&encrypted).and_then(|_|tmp.as_file().sync_all()).map_err(|_|"Nie można zapisać sesji")?;
 tmp.persist(path(root)).map_err(|_|"Nie można zastąpić zapisanej sesji")?;Ok(())
}
pub fn load(root:&Path,id:&str)->Result<Option<String>,String>{
 let file=match fs::File::open(path(root)){Ok(f)=>f,Err(e) if e.kind()==std::io::ErrorKind::NotFound=>return Ok(None),Err(_)=>return Err("Nie można odczytać zapisanej sesji".into())};
 let mut data=Vec::new();file.take((MAX+1) as u64).read_to_end(&mut data).map_err(|_|"Nie można odczytać sesji")?;
 if data.len()>MAX{return Err("Nieprawidłowy rozmiar zapisanej sesji".into())}
 let raw=crypt(&data,false)?;
 let value:Saved=serde_json::from_slice(&raw).map_err(|_|"Nieprawidłowa zapisana sesja")?;
 if !value.client_id.eq_ignore_ascii_case(id.trim())||value.refresh_token.is_empty()||value.refresh_token.len()>MAX/2{return Ok(None)}
 Ok(Some(value.refresh_token))
}
#[cfg(windows)]
fn crypt(input:&[u8],protect:bool)->Result<Vec<u8>,String>{
 use std::{ffi::c_void,ptr};
 #[repr(C)]struct Blob{len:u32,data:*mut u8}
 #[link(name="crypt32")]
 extern "system"{
  fn CryptProtectData(input:*const Blob,description:*const u16,entropy:*const Blob,reserved:*mut c_void,prompt:*const c_void,flags:u32,output:*mut Blob)->i32;
  fn CryptUnprotectData(input:*const Blob,description:*mut *mut u16,entropy:*const Blob,reserved:*mut c_void,prompt:*const c_void,flags:u32,output:*mut Blob)->i32;
 }
 #[link(name="kernel32")]
 extern "system"{fn LocalFree(mem:*mut c_void)->*mut c_void;}
 let blob=Blob{len:u32::try_from(input.len()).map_err(|_|"Za duża sesja")?,data:input.as_ptr() as *mut u8};
 let mut out=Blob{len:0,data:ptr::null_mut()};
 // CRYPTPROTECT_UI_FORBIDDEN; current-user scope, no LOCAL_MACHINE flag.
 let ok=unsafe{if protect{CryptProtectData(&blob,ptr::null(),ptr::null(),ptr::null_mut(),ptr::null(),1,&mut out)}else{CryptUnprotectData(&blob,ptr::null_mut(),ptr::null(),ptr::null_mut(),ptr::null(),1,&mut out)}};
 let result=if ok!=0&&!out.data.is_null()&&out.len as usize<=MAX{Ok(unsafe{std::slice::from_raw_parts(out.data,out.len as usize)}.to_vec())}else{Err("Windows DPAPI: nie można zabezpieczyć lub odczytać sesji".into())};
 if !out.data.is_null(){unsafe{if !protect&&out.len as usize<=MAX{std::ptr::write_bytes(out.data,0,out.len as usize);}LocalFree(out.data.cast());}}
 result
}
#[cfg(not(windows))]
fn crypt(_: &[u8],_:bool)->Result<Vec<u8>,String>{Err("Bezpieczne zapisywanie sesji wymaga Windows".into())}
#[cfg(all(test,windows))]
mod tests{
 use super::*;
 #[test]fn encrypted_roundtrip_binding_and_logout(){
  let d=tempfile::tempdir().unwrap();let token="TEST_REFRESH_TOKEN_123";save(d.path(),"app-id",token).unwrap();
  assert!(!fs::read(path(d.path())).unwrap().windows(token.len()).any(|x|x==token.as_bytes()));
  assert_eq!(load(d.path(),"app-id").unwrap().as_deref(),Some(token));assert!(load(d.path(),"other-id").unwrap().is_none());
  clear(d.path()).unwrap();assert!(load(d.path(),"app-id").unwrap().is_none());
 }
}
