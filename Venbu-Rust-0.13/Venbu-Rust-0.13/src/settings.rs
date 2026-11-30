use serde::{Serialize,de::DeserializeOwned};
use std::{fs,io::{Read,Write},path::Path};
type R<T>=Result<T,Box<dyn std::error::Error>>;
const MAX:u64=2*1024*1024;
fn read<T:DeserializeOwned>(p:&Path)->R<T>{
 let mut data=Vec::new();fs::File::open(p)?.take(MAX+1).read_to_end(&mut data)?;
 if data.len() as u64>MAX{return Err("Settings exceed size limit".into())}
 Ok(serde_json::from_slice(&data)?)
}
pub fn load<T:DeserializeOwned+Default>(root:&Path)->(T,Option<String>){
 let current=root.join("settings.json");let backup=root.join("settings.previous.json");
 if let Ok(value)=read(&current){return(value,None)}
 if let Ok(value)=read(&backup){return(value,Some("Przywrócono ostatnią poprawną kopię ustawień. Zapisz ustawienia, aby zatwierdzić.".into()))}
 if current.exists()||backup.exists(){return(T::default(),Some("Nie można odczytać ustawień. Użyto wartości domyślnych; poprzednie pliki nie zostały usunięte.".into()))}
 (T::default(),None)
}
pub fn save<T:Serialize>(root:&Path,value:&T)->R<()>{
 fs::create_dir_all(root)?;
 let data=serde_json::to_vec_pretty(value)?;if data.len() as u64>MAX{return Err("Settings exceed size limit".into())}
 let current=root.join("settings.json");let backup=root.join("settings.previous.json");
 let stamp=std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)?.as_nanos();
 let tmp=root.join(format!(".settings-{}-{stamp}.tmp",std::process::id()));
 let previous=root.join(format!("settings-recovery-{}-{stamp}.json",std::process::id()));
 let result=(||->R<()>{let mut f=fs::OpenOptions::new().create_new(true).write(true).open(&tmp)?;f.write_all(&data)?;f.sync_all()?;drop(f);
 let has_current=current.exists();
 if has_current{fs::rename(&current,&previous)?;}
 if let Err(e)=fs::rename(&tmp,&current){if has_current{let _=fs::rename(&previous,&current);}return Err(e.into())}
 if has_current&&read::<serde_json::Value>(&previous).is_ok(){
  if backup.exists(){let old=root.join(format!("settings-older-{stamp}.json"));if fs::rename(&backup,&old).is_ok(){if fs::rename(&previous,&backup).is_ok(){let _=fs::remove_file(old);}else{let _=fs::rename(&old,&backup);}}}else{let _=fs::rename(&previous,&backup);}
 }Ok(())})();if result.is_err(){let _=fs::remove_file(tmp);}result
}
#[cfg(test)]mod tests{use super::*;#[test]fn recover_previous(){let d=std::env::temp_dir().join(format!("venbu-settings-{}",std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()));save(&d,&vec![1]).unwrap();save(&d,&vec![2]).unwrap();assert_eq!(load::<Vec<i32>>(&d).0,vec![2]);fs::write(d.join("settings.json"),b"broken").unwrap();let(v,n)=load::<Vec<i32>>(&d);assert_eq!(v,vec![1]);assert!(n.is_some());fs::remove_dir_all(d).unwrap();}}
