//! Optional official CurseForge search. No embedded credential or distribution bypass.
use serde_json::Value;
use std::io::Read;
fn loader_id(loader:&str)->Option<&'static str>{match loader{"forge"=>Some("1"),"fabric"=>Some("4"),"quilt"=>Some("5"),"neoforge"=>Some("6"),_=>None}}
fn render(v:&Value)->Result<String,String>{
 let rows=v["data"].as_array().ok_or("Invalid CurseForge response")?;
 let mut out=Vec::new();
 for row in rows.iter().take(20){
  let Some(id)=row["id"].as_u64().filter(|n|*n>0)else{continue};
  let Some(name)=row["name"].as_str()else{continue};
  let clean:String=name.chars().filter(|c|!c.is_control()).take(120).collect();
  if !clean.is_empty(){out.push(format!("{clean} (project {id})"));}
 }
 if out.is_empty(){Ok("No matching projects.".into())}else{Ok(format!("CurseForge · {} projects\n{}\nOpen the official site for author-approved downloads.",out.len(),out.join("\n")))}
}
pub fn search(query:&str,mc:&str,loader:&str)->Result<String,String>{
 let query=query.trim();
 if query.chars().count()>100||query.chars().any(char::is_control){return Err("Search query is invalid.".into())}
 let kind=loader_id(loader).ok_or("Select a supported mod loader.")?;
 let key=std::env::var("CURSEFORGE_API_KEY").map_err(|_|"CurseForge API key not configured.")?;
 let key=key.trim();if key.is_empty(){return Err("CurseForge API key not configured.".into())}
 let client=reqwest::blocking::Client::builder().redirect(reqwest::redirect::Policy::none()).connect_timeout(std::time::Duration::from_secs(8)).timeout(std::time::Duration::from_secs(20)).build().map_err(|_|"Could not initialize CurseForge client")?;
 let response=client.get("https://api.curseforge.com/v1/mods/search").header("Accept","application/json").header("x-api-key",key).query(&[("gameId","432"),("classId","6"),("gameVersion",mc),("modLoaderType",kind),("searchFilter",query),("pageSize","20")]).send().map_err(|_|"CurseForge request failed.")?;
 if !response.status().is_success(){return Err(format!("CurseForge HTTP {}. Verify approved API access.",response.status().as_u16()))}
 let mut bytes=Vec::new();response.take(2*1024*1024+1).read_to_end(&mut bytes).map_err(|_|"Could not read CurseForge response.")?;
 if bytes.len()>2*1024*1024{return Err("CurseForge response too large.".into())}
 let value:Value=serde_json::from_slice(&bytes).map_err(|_|"Invalid CurseForge JSON.")?;render(&value)
}
#[cfg(test)]mod tests{use super::*;#[test]fn parses_bounded_project_titles(){let v=serde_json::json!({"data":[{"id":123,"name":"Example\nMod"},{"id":0,"name":"Invalid"}]});let r=render(&v).unwrap();assert!(r.contains("ExampleMod"));assert!(!r.contains("Invalid"));assert_eq!(loader_id("fabric"),Some("4"));assert_eq!(loader_id("vanilla"),None);}}

fn metadata(client:&reqwest::blocking::Client,key:&str,path:&str,params:&[(&str,&str)])->Result<Value,String>{
 let r=client.get(format!("https://api.curseforge.com/v1/{path}")).header("x-api-key",key).query(params).send().map_err(|_|"CurseForge request failed.")?;
 if !r.status().is_success(){return Err(format!("CurseForge HTTP {}",r.status().as_u16()))}
 let mut bytes=Vec::new();r.take(2*1024*1024+1).read_to_end(&mut bytes).map_err(|_|"Could not read CurseForge response")?;if bytes.len()>2*1024*1024{return Err("CurseForge response too large".into())}
 let value:Value=serde_json::from_slice(&bytes).map_err(|_|"Invalid CurseForge JSON")?;Ok(value["data"].clone())
}
fn official_download(raw:&str)->bool{reqwest::Url::parse(raw).is_ok_and(|u|u.scheme()=="https"&&matches!(u.host_str(),Some("edge.forgecdn.net"|"mediafilez.forgecdn.net"|"media.forgecdn.net"))&&u.username().is_empty()&&u.password().is_none()&&u.port().is_none())}
fn resolve(c:&reqwest::blocking::Client,key:&str,mc:&str,kind:&str,id:u64,selected:&mut std::collections::BTreeMap<u64,Value>)->Result<(),String>{
 if selected.contains_key(&id){return Ok(())}if selected.len()>=32||id==0{return Err("CurseForge dependency limit exceeded".into())}
 let project=metadata(c,key,&format!("mods/{id}"),&[])?;
 if project["id"].as_u64()!=Some(id)||project["gameId"].as_u64()!=Some(432)||project["classId"].as_u64()!=Some(6)||project["allowModDistribution"]==false{return Err("Project does not permit automatic mod distribution".into())}
 let files=metadata(c,key,&format!("mods/{id}/files"),&[("gameVersion",mc),("modLoaderType",kind),("pageSize","50")])?;
 let file=files.as_array().ok_or("Invalid file list")?.iter().find(|f|f["modId"].as_u64()==Some(id)&&f["releaseType"]==1&&f["isAvailable"]==true&&f["gameVersions"].as_array().is_some_and(|a|a.iter().any(|v|v==mc))).ok_or("No compatible stable release")?.clone();
 let deps=file["dependencies"].as_array().cloned().unwrap_or_default();selected.insert(id,file);
 for dep in deps{if dep["relationType"]==3{resolve(c,key,mc,kind,dep["modId"].as_u64().ok_or("Missing required dependency ID")?,selected)?}}
 Ok(())
}
pub fn install(dir:&std::path::Path,mc:&str,loader:&str,project:u64)->Result<String,String>{
 use crate::mod_library as lib;use std::{fs,collections::BTreeSet};
 let run=(||->Result<String,Box<dyn std::error::Error>>{
  crate::guardian::ensure_game_stopped(dir)?;if !crate::mod_sets::owned_instance(dir,&crate::base()){return Err("CurseForge installation requires a Venbu-owned instance".into())}
  let kind=loader_id(loader).ok_or("Select a mod loader")?;let key=std::env::var("CURSEFORGE_API_KEY").map_err(|_|"CurseForge API key not configured")?;
  let c=reqwest::blocking::Client::builder().redirect(reqwest::redirect::Policy::none()).timeout(std::time::Duration::from_secs(30)).build()?;
  let mut selected=std::collections::BTreeMap::new();resolve(&c,key.trim(),mc,kind,project,&mut selected)?;
  for f in selected.values(){for dep in f["dependencies"].as_array().into_iter().flatten(){if dep["relationType"]==5&&dep["modId"].as_u64().is_some_and(|id|selected.contains_key(&id)){return Err("Incompatible CurseForge dependency".into())}}}
  let mods=dir.join("mods");fs::create_dir_all(&mods)?;if !lib::plain(&mods)?.is_dir(){return Err("Invalid mods folder".into())}
  let rows=lib::scan(dir)?;let mut occupied:BTreeSet<_>=rows.iter().flat_map(|m|m.ids.iter().cloned()).collect();let mut hashes=BTreeSet::new();
  for m in rows.iter().filter(|m|m.enabled&&m.error.is_none()){hashes.insert(crate::engine::file_hash(&m.path)?);}
  let stage=tempfile::tempdir_in(dir)?;let mut pending=Vec::new();let mut buffer=[0;65536];
  for f in selected.values(){
   let name=f["fileName"].as_str().ok_or("Missing mod filename")?;crate::engine::safe_mod_filename(name)?;if !lib::active_name(name){return Err("Not a JAR".into())}
   let hash=f["hashes"].as_array().into_iter().flatten().find(|h|h["algo"]==1).and_then(|h|h["value"].as_str()).ok_or("Missing SHA-1; download refused")?;
   if hash.len()!=40||!hash.bytes().all(|b|b.is_ascii_hexdigit()){return Err("Invalid file hash".into())}if hashes.contains(&hash.to_ascii_lowercase()){continue}
   let raw=f["downloadUrl"].as_str().filter(|s|official_download(s)).ok_or("No author-approved official download URL")?;
   let size=f["fileLength"].as_u64().filter(|n|*n>0&&*n<=256*1024*1024).ok_or("Invalid file size")?;
   if rows.iter().any(|m|m.name.eq_ignore_ascii_case(name)||lib::disabled_base(&m.name).is_some_and(|n|n.eq_ignore_ascii_case(name)))||pending.iter().any(|p:&std::path::PathBuf|p.file_name().and_then(|n|n.to_str()).is_some_and(|n|n.eq_ignore_ascii_case(name))){return Err("Mod filename collision".into())}
   let target=stage.path().join(name);crate::engine::download_buffered(&c,||raw,&target,hash,Some(size),&mut buffer)?;
   let m=lib::describe(&target)?;if m.error.is_some()||!lib::supports(&m,loader)||lib::version_compatibility(&m,mc)==Some(false)||!occupied.is_disjoint(&m.ids)||lib::managed_component(&m){return Err("Incompatible or duplicate mod; existing files preserved".into())}occupied.extend(m.ids);pending.push(target);
  }
  let now=lib::scan(dir)?;let snapshot=|rs:&[lib::ModFile]|rs.iter().map(|m|(m.name.clone(),m.ids.clone(),m.enabled)).collect::<Vec<_>>();if snapshot(&rows)!=snapshot(&now){return Err("Mods changed during installation".into())}
  let count=lib::install_new(stage.path(),&mods,&pending)?;Ok(format!("CurseForge: installed {count} JARs, verified SHA-1; existing files preserved."))
 })();run.map_err(|e|e.to_string())
}
#[cfg(test)]mod url_tests{use super::*;#[test]fn only_official_https(){assert!(official_download("https://edge.forgecdn.net/files/a.jar"));assert!(!official_download("https://edge.forgecdn.net.evil.example/a.jar"));assert!(!official_download("http://edge.forgecdn.net/a.jar"));}}
