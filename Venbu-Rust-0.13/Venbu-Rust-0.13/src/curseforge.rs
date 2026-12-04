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
