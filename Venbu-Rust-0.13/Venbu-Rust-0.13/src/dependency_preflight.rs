//! Fabric preflight for known, common library IDs. Never treats an arbitrary
//! mod ID as a downloadable project. Fabric itself remains the version solver.
use std::{collections::{BTreeMap,BTreeSet},io::{Read,Seek,Cursor},path::Path};
type R<T>=Result<T,Box<dyn std::error::Error>>;
const MAX_META:u64=1024*1024;
const MAX_JAR:u64=32*1024*1024;
struct Scan{provided:BTreeSet<String>,required:BTreeSet<String>,versions:BTreeMap<String,BTreeSet<String>>,rules:BTreeMap<String,Vec<(String,serde_json::Value)>>,budget:u64,entries:usize}
impl Default for Scan{fn default()->Self{Self{provided:Default::default(),required:Default::default(),versions:Default::default(),rules:Default::default(),budget:128*1024*1024,entries:0}}}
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
 let owner=v["id"].as_str().unwrap_or("unknown");
 for id in v["id"].as_str().into_iter().chain(v["provides"].as_array().into_iter().flatten().filter_map(|x|x.as_str())){
  scan.provided.insert(id.to_owned());
  if let Some(version)=v["version"].as_str(){scan.versions.entry(id.to_owned()).or_default().insert(version.to_owned());}
 }
 if let Some(deps)=v["depends"].as_object(){for(id,rule)in deps{
  if project(id).is_some(){scan.required.insert(id.clone());}
  if project(id).is_some()||id=="java"{scan.rules.entry(id.clone()).or_default().push((owner.to_owned(),rule.clone()));}
 }}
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
fn scan_rows(rows:impl IntoIterator<Item=crate::mod_library::ModFile>)->R<Scan>{
 let mut scan=Scan::default();
 for row in rows.into_iter().filter(|r|r.enabled&&r.loaders.contains("fabric")){
  read_jar(std::fs::File::open(&row.path)?,0,&mut scan).map_err(|e|format!("Nie można sprawdzić zależności {}: {e}",row.name))?;
 }
 Ok(scan)
}
pub fn inspect(dir:&Path,mc:&str)->R<BTreeMap<&'static str,BTreeSet<String>>>{Ok(missing(&scan_rows(crate::mod_sets::effective(dir,mc,"fabric")?)?))}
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

// Conservative subset of Fabric predicates. Unsupported formats are unknown,
// not an incompatibility or permission to replace a library.
fn numeric(v:&str)->Option<Vec<u64>>{
 let v=v.split('+').next()?;if v.is_empty()||v.contains('-'){return None}
 v.split('.').map(|x|if x.is_empty()||!x.bytes().all(|b|b.is_ascii_digit()){None}else{x.parse().ok()}).collect()
}
fn cmp(a:&[u64],b:&[u64])->std::cmp::Ordering{
 for i in 0..a.len().max(b.len()){let ord=a.get(i).copied().unwrap_or(0).cmp(&b.get(i).copied().unwrap_or(0));if !ord.is_eq(){return ord}}
 std::cmp::Ordering::Equal
}
fn term(version:&str,raw:&str)->Option<bool>{
 if raw=="*"{return Some(true)}
 let (op,target)= [">=","<=",">","<","=","~","^"].into_iter().find_map(|op|raw.strip_prefix(op).map(|t|(op,t))).unwrap_or(("=",raw));
 let a=numeric(version)?;
 if op=="="{
  if let Some(prefix)=target.strip_suffix(".x").or_else(||target.strip_suffix(".*")).or_else(||target.strip_suffix(".X")){
   let b=numeric(prefix)?;return Some(b.iter().enumerate().all(|(i,v)|a.get(i).copied().unwrap_or(0)==*v))
  }
 }
 let b=numeric(target)?;let c=cmp(&a,&b);
 Some(match op{">="=>!c.is_lt(),"<="=>!c.is_gt(),">"=>c.is_gt(),"<"=>c.is_lt(),"="=>c.is_eq(),
 "~"=>!c.is_lt()&&a.first()==b.first()&&a.get(1).copied().unwrap_or(0)==b.get(1).copied().unwrap_or(0),
 "^"=>!c.is_lt()&&a.first()==b.first(),_=>return None})
}
fn range(version:&str,raw:&str)->Option<bool>{
 let mut unknown=false;let mut any=false;
 for word in raw.split_whitespace(){any=true;match term(version,word){Some(false)=>return Some(false),None=>unknown=true,_=>{}}}
 if !any||unknown{None}else{Some(true)}
}
fn rule(version:&str,value:&serde_json::Value)->Option<bool>{
 if let Some(s)=value.as_str(){return range(version,s)}
 let mut unknown=false;let mut any=false;
 for s in value.as_array()?{any=true;match s.as_str().and_then(|s|range(version,s)){Some(true)=>return Some(true),None=>unknown=true,_=>{}}}
 if !any||unknown{None}else{Some(false)}
}
fn satisfies(versions:Option<&BTreeSet<String>>,requirement:&serde_json::Value)->Option<bool>{
 let versions=versions?;let mut unknown=false;
 for version in versions{match rule(version,requirement){Some(true)=>return Some(true),None=>unknown=true,_=>{}}}
 if unknown||versions.is_empty(){None}else{Some(false)}
}
#[derive(Clone,Debug)]
pub struct Conflict{pub project:&'static str,pub id:String,pub owner:String,pub actual:String,pub requirement:serde_json::Value}
fn conflicts(scan:&Scan)->Vec<Conflict>{
 let mut result=Vec::new();
 for(id,rules)in &scan.rules{
  let Some(p)=project(id)else{continue};let versions=scan.versions.get(id);
  for(owner,r)in rules{if satisfies(versions,r)==Some(false){
   result.push(Conflict{project:p,id:id.clone(),owner:owner.clone(),actual:versions.unwrap().iter().cloned().collect::<Vec<_>>().join(", "),requirement:r.clone()});
  }}
 }
 result
}
pub fn version_conflicts(dir:&Path,mc:&str)->R<Vec<Conflict>>{Ok(conflicts(&scan_rows(crate::mod_sets::effective(dir,mc,"fabric")?)?))}
pub fn conflict_summary(list:&[Conflict])->String{list.iter().map(|c|format!("{} wymaga {} {}, obecnie {}",c.owner,c.id,c.requirement,c.actual)).collect::<Vec<_>>().join("; ")}
pub fn select_java(dir:&Path,mc:&str,base:u64)->R<u64>{
 let scan=scan_rows(crate::mod_sets::effective(dir,mc,"fabric")?)?;
 choose_java(&scan,base)
}
fn choose_java(scan:&Scan,base:u64)->R<u64>{
 let Some(rules)=scan.rules.get("java")else{return Ok(base)};
 let base_version=base.to_string();
 if !rules.iter().any(|(_,v)|rule(&base_version,v)==Some(false)){return Ok(base)}
 // Keep Mojang's default whenever possible. Only choose a supported LTS
 // runtime when every declared Java predicate is understood and satisfied.
 for candidate in [17u64,21,25].into_iter().filter(|n|*n>base){
  let version=candidate.to_string();
  if rules.iter().all(|(_,v)|rule(&version,v)==Some(true)){return Ok(candidate)}
 }
 Err(format!("Nie znaleziono wspólnej zgodnej wersji Java LTS (Minecraft wymaga co najmniej {base}). Wymagania modów: {}",rules.iter().map(|(owner,v)|format!("{owner}: {v}")).collect::<Vec<_>>().join("; ")).into())
}
pub fn is_project(row:&crate::mod_library::ModFile,name:&str)->bool{
 row.ids.iter().any(|id|project(id)==Some(name))
}
// Check archive metadata and all known predicates, not the filename or API version.
pub fn validate_replacement(dir:&Path,mc:&str,project_name:&str,remove:&[std::path::PathBuf],candidate:&Path)->R<()>{
 let before=crate::mod_sets::effective(dir,mc,"fabric")?;
 let old_scan=scan_rows(before.clone())?;
 let mut new_scan=scan_rows(before.into_iter().filter(|m|!remove.contains(&m.path)))?;
 let row=crate::mod_library::describe(candidate)?;
 if row.error.is_some()||!row.loaders.contains("fabric")||!is_project(&row,project_name){return Err("Niewłaściwe metadane nowej biblioteki".into())}
 read_jar(std::fs::File::open(candidate)?,0,&mut new_scan)?;
 for(id,rules)in &new_scan.rules{
  if project(id)!=Some(project_name){continue}
  for(_,v)in rules{if satisfies(new_scan.versions.get(id),v)!=Some(true){return Err(format!("Nowa biblioteka nie spełnia warunku {id} {v}").into())}}
 }
 let old_missing=missing(&old_scan);let new_missing=missing(&new_scan);
 if new_missing.iter().any(|(p,ids)|ids.iter().any(|id|!old_missing.get(p).is_some_and(|s|s.contains(id)))){return Err("Nowa biblioteka wymaga dodatkowych znanych zależności".into())}
 let old_conflicts=conflicts(&old_scan);
 for c in conflicts(&new_scan){if c.project==project_name||!old_conflicts.iter().any(|o|o.id==c.id&&o.owner==c.owner&&o.requirement==c.requirement){return Err(format!("Nowy konflikt: {}",conflict_summary(&[c])).into())}}
 Ok(())
}
#[cfg(test)]mod version_tests{
 use super::*;
 #[test]fn smooth_skies_yacl_regression(){
  let mut scan=Scan::default();
  scan.versions.entry("yet_another_config_lib_v3".into()).or_default().insert("3.6.6+1.21.4-fabric".into());
  scan.rules.entry("yet_another_config_lib_v3".into()).or_default().push(("smoothskies".into(),serde_json::json!(">=3.7.0")));
  assert_eq!(conflicts(&scan).len(),1);
  scan.versions.insert("yet_another_config_lib_v3".into(),["3.7.0+1.21.4-fabric".into()].into_iter().collect());
  assert!(conflicts(&scan).is_empty());
 }
 #[test]fn c2me_nested_java_requirements(){
  let mut scan=Scan::default();
  scan.rules.entry("java".into()).or_default().push(("minecraft".into(),serde_json::json!(">=21")));
  assert_eq!(choose_java(&scan,21).unwrap(),21);
  scan.rules.get_mut("java").unwrap().push(("c2me-opts-natives-math".into(),serde_json::json!(">=22")));
  assert_eq!(choose_java(&scan,21).unwrap(),25);
  scan.rules.get_mut("java").unwrap().push(("old".into(),serde_json::json!("<25")));
  assert!(choose_java(&scan,21).is_err());
 }
 #[test]fn numeric_predicates_and_unknown(){
  assert_eq!(rule("3.7.0+1.21.4-fabric",&serde_json::json!(">=3.7.0 <4")),Some(true));
  assert_eq!(rule("3.6.6",&serde_json::json!([">=3.7.0","3.6.x"])),Some(true));
  assert_eq!(rule("0.3.2-alpha.1",&serde_json::json!(">=0.3.2")),None);
 }
}
