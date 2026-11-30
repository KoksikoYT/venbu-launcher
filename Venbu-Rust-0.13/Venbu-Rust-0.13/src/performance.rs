use std::{fs,path::Path,collections::BTreeMap,io::Read};
#[derive(Debug,Clone)]
pub struct Plan {pub ram:u32,pub initial:u32,pub collector:&'static str}
pub fn plan(total:u32,available:u32,mods:usize,manual:Option<u32>,zgc:bool)->Plan {
 let target=match mods {0..=25=>4,26..=80=>5,81..=160=>6,161..=300=>8,_=>10};
 let cap=(total/2).min(available.saturating_sub(2)).clamp(2,16);
 let ram=manual.unwrap_or(target).clamp(2,cap);
 Plan{ram,initial:if ram>=6{2}else{1},collector:if zgc{"ZGC"}else{"G1"}}
}
pub fn memory()->(u32,u32){
 #[cfg(windows)] {use std::mem::size_of; #[repr(C)] struct Status{length:u32,load:u32,total:u64,available:u64,page_total:u64,page_available:u64,virtual_total:u64,virtual_available:u64,extended:u64}
 #[link(name="kernel32")] extern "system" {fn GlobalMemoryStatusEx(s:*mut Status)->i32;}
 let mut s=Status{length:size_of::<Status>() as u32,load:0,total:0,available:0,page_total:0,page_available:0,virtual_total:0,virtual_available:0,extended:0};
 if unsafe{GlobalMemoryStatusEx(&mut s)}!=0{return ((s.total>>30) as u32,(s.available>>30) as u32)} }
 (8,4)
}
pub fn mod_count(dir:&Path)->usize{fs::read_dir(dir.join("mods")).map(|r|r.flatten().filter(|e|e.path().extension().and_then(|s|s.to_str())==Some("jar")).count()).unwrap_or(0)}
pub fn audit(dir:&Path)->Vec<String>{let mut ids:BTreeMap<String,Vec<String>>=BTreeMap::new();let mut issues=vec![];let Ok(entries)=fs::read_dir(dir.join("mods"))else{return issues};for e in entries.flatten(){let p=e.path();if p.extension().and_then(|s|s.to_str())!=Some("jar"){continue}let name=e.file_name().to_string_lossy().into_owned();let result=(||->Result<Option<String>,Box<dyn std::error::Error>>{let mut z=zip::ZipArchive::new(fs::File::open(p)?)?;let Ok(f)=z.by_name("fabric.mod.json")else{return Ok(None)};let mut b=String::new();f.take(1024*1024).read_to_string(&mut b)?;let v:serde_json::Value=serde_json::from_str(&b)?;Ok(v["id"].as_str().map(str::to_owned))})();match result{Ok(Some(id))=>ids.entry(id).or_default().push(name),Ok(None)=>issues.push(format!("Brak identyfikatora Fabric: {name}")),Err(e)=>issues.push(format!("Nie można odczytać {name}: {e}"))}}for(id,files)in ids{if files.len()>1{issues.push(format!("Duplikat {id}: {}",files.join(", ")))}}issues}
#[cfg(test)] mod tests{use super::*;#[test]fn typical(){assert_eq!(plan(32,24,20,None,false).ram,4);assert_eq!(plan(32,24,180,None,false).ram,8);}#[test]fn cap(){assert_eq!(plan(8,4,300,Some(16),false).ram,2);}}

pub fn logical_cpus()->usize{std::thread::available_parallelism().map(|n|n.get()).unwrap_or(4)}
// Network and disk contention limit: no more than 12 concurrent downloads.
pub fn asset_workers(cpus:usize,jobs:usize)->usize{cpus.saturating_div(2).clamp(1,12).min(jobs.max(1))}
#[cfg(test)] mod worker_tests{use super::*;#[test]fn bounded(){assert_eq!(asset_workers(28,500),12);assert_eq!(asset_workers(2,500),1);assert_eq!(asset_workers(32,3),3);assert_eq!(asset_workers(0,0),1);}}
