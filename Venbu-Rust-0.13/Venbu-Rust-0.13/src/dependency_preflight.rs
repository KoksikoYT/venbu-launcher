//! Fabric preflight for known, common library IDs. Never treats an arbitrary
//! mod ID as a downloadable project. Fabric itself remains the version solver.
use std::{collections::{BTreeMap,BTreeSet},io::{Read,Seek,Cursor},path::Path};
type R<T>=Result<T,Box<dyn std::error::Error>>;
const MAX_META:u64=1024*1024;
const MAX_JAR:u64=32*1024*1024;
struct Scan{provided:BTreeSet<String>,required:BTreeSet<String>,budget:u64,entries:usize}
impl Default for Scan{fn default()->Self{Self{provided:Default::default(),required:Default::default(),budget:128*1024*1024,entries:0}}}
fn project(id:&str)->Option<&'static str>{match id{
 "fabric"|"fabric-api"|"fabric-key-binding-api-v1"|"fabric-resource-loader-v0"=>Some("fabric-api"),
 "yet_another_config_lib_v3"=>Some("yacl"),"modmenu"=>Some("modmenu"),
 "architectury"=>Some("architectury-api"),"cloth-config"|"cloth-config2"=>Some("cloth-config"),
 _=>None}}
fn read_jar<Rd:Read+Seek>(source:Rd,depth:usize,scan:&mut Scan)->R<()>{
 if depth>4||scan.entries>=4096{return Err("Limit skanowania bibliotek Fabric".into())}
 scan.entries+=1;
 let mut jar=zip::ZipArchive::new(source)?;
 let raw=match jar.by_name("fabric.mod.json"){
  Ok(file)=>{if file.size()>MAX_META{return Err("Za duże metadane Fabric".into())}let mut b=Vec::new();file.take(MAX_META+1).read_to_end(&mut b)?;if b.len() as u64>MAX_META{return Err("Za duże metadane Fabric".into())}b},
  Err(zip::result::ZipError::FileNotFound)=>return Ok(()),Err(e)=>return Err(e.into())
 };
 let v:serde_json::Value=serde_json::from_slice(&raw)?;
 if v["environment"]=="server"{return Ok(())}
 if let Some(id)=v["id"].as_str(){scan.provided.insert(id.to_owned());}
 for id in v["provides"].as_array().into_iter().flatten().filter_map(|x|x.as_str()){scan.provided.insert(id.to_owned());}
 if let Some(deps)=v["depends"].as_object(){for id in deps.keys(){if project(id).is_some(){scan.required.insert(id.clone());}}}
 for nested in v["jars"].as_array().into_iter().flatten().filter_map(|x|x["file"].as_str()){
  let file=jar.by_name(nested)?;
  let limit=MAX_JAR.min(scan.budget);
  if file.size()>limit{return Err("Limit rozmiaru zagnieżdżonych bibliotek".into())}
  let mut b=Vec::new();file.take(limit+1).read_to_end(&mut b)?;
  if b.len() as u64>limit{return Err("Limit rozmiaru zagnieżdżonych bibliotek".into())}
  scan.budget-=b.len() as u64;
  read_jar(Cursor::new(b),depth+1,scan)?;
 }
 Ok(())
}
fn missing(scan:&Scan)->BTreeMap<&'static str,BTreeSet<String>>{
 let mut out=BTreeMap::<&'static str,BTreeSet<String>>::new();
 for id in scan.required.difference(&scan.provided){if let Some(p)=project(id){out.entry(p).or_default().insert(id.clone());}}
 out
}
pub fn inspect(dir:&Path,mc:&str)->R<BTreeMap<&'static str,BTreeSet<String>>>{
 let mut scan=Scan::default();
 for row in crate::mod_sets::effective(dir,mc,"fabric")?.into_iter().filter(|r|r.enabled&&r.loaders.contains("fabric")){
  read_jar(std::fs::File::open(&row.path)?,0,&mut scan).map_err(|e|format!("Nie można sprawdzić zależności {}: {e}",row.name))?;
 }
 Ok(missing(&scan))
}
pub fn summary(m:&BTreeMap<&str,BTreeSet<String>>)->String{
 m.iter().map(|(p,ids)|format!("{p} ({})",ids.iter().cloned().collect::<Vec<_>>().join(", "))).collect::<Vec<_>>().join("; ")
}
#[cfg(test)]
mod tests{
 use super::*;use std::io::Write;
 fn jar(meta:serde_json::Value,nested:Option<Vec<u8>>)->Vec<u8>{
  let mut z=zip::ZipWriter::new(Cursor::new(Vec::new()));let o=zip::write::SimpleFileOptions::default();
  z.start_file("fabric.mod.json",o).unwrap();z.write_all(meta.to_string().as_bytes()).unwrap();
  if let Some(b)=nested{z.start_file("META-INF/jars/library.jar",o).unwrap();z.write_all(&b).unwrap();}
  z.finish().unwrap().into_inner()
 }
 #[test]fn nested_provides_and_known_requirements(){
  let lib=jar(serde_json::json!({"id":"fabric-api","provides":["fabric","fabric-key-binding-api-v1"]}),None);
  let user=jar(serde_json::json!({"id":"user","depends":{"fabric":"*","fabric-key-binding-api-v1":"*","cloth-config":">=17","unknown":"*"},"jars":[{"file":"META-INF/jars/library.jar"}]}),Some(lib));
  let mut scan=Scan::default();read_jar(Cursor::new(user),0,&mut scan).unwrap();
  let m=missing(&scan);assert_eq!(m.len(),1);assert!(m["cloth-config"].contains("cloth-config"));
 }
 #[test]fn groups_aliases_and_ignores_unknown_ids(){
  let mut scan=Scan::default();for id in ["fabric","fabric-api","fabric-resource-loader-v0","unknown","minecraft"]{scan.required.insert(id.into());}
  let m=missing(&scan);assert_eq!(m.len(),1);assert_eq!(m["fabric-api"].len(),3);
 }
}
