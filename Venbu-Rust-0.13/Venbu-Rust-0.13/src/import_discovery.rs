//! User-initiated, bounded launcher discovery. No account files are read.
use std::{collections::{BTreeSet,VecDeque},fs,path::{Path,PathBuf}};
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum Launcher{Ogulniega,Minecraft,CurseForge,Modrinth,Prism,MultiMC,Lunar,Custom}
impl Launcher{
 pub const ALL:[Self;8]=[Self::Ogulniega,Self::Minecraft,Self::CurseForge,Self::Modrinth,Self::Prism,Self::MultiMC,Self::Lunar,Self::Custom];
 pub fn label(self)->&'static str{match self{Self::Ogulniega=>"Ogulniega",Self::Minecraft=>"Minecraft",Self::CurseForge=>"CurseForge",Self::Modrinth=>"Modrinth",Self::Prism=>"Prism Launcher",Self::MultiMC=>"MultiMC",Self::Lunar=>"Lunar Client",Self::Custom=>"Własny folder"}}
 fn matches(self,name:&str)->bool{
  let normalized=name.to_lowercase().replace(['.',' ','-','_'],"");
  match self{Self::Ogulniega=>normalized.starts_with("ogulniega"),Self::Minecraft=>normalized=="minecraft",Self::CurseForge=>normalized=="curseforge",Self::Modrinth=>matches!(normalized.as_str(),"modrinth"|"modrinthapp"|"commodrinththeseus"|"theseus"),Self::Prism=>normalized=="prismlauncher",Self::MultiMC=>normalized=="multimc",Self::Lunar=>matches!(normalized.as_str(),"lunarclient"|"lunar"),Self::Custom=>false}
 }
 fn aliases(self)->&'static [&'static str]{match self{Self::Ogulniega=>&[".ogulniega","ogulniega","Ogulniega Launcher"],Self::Minecraft=>&[".minecraft"],Self::CurseForge=>&["curseforge","CurseForge"],Self::Modrinth=>&["com.modrinth.theseus","ModrinthApp","Modrinth"],Self::Prism=>&["PrismLauncher"],Self::MultiMC=>&["MultiMC"],Self::Lunar=>&[".lunarclient","Lunar Client"],Self::Custom=>&[]}}
}
#[derive(Clone,Debug)]
pub struct Candidate{pub source:PathBuf,pub mods:usize,pub packs:usize,pub worlds:usize,pub settings:bool}
#[derive(Default,Debug)]
pub struct Discovery{pub candidates:Vec<Candidate>,pub limited:bool}
fn directory(p:&Path)->bool{crate::mod_library::plain(p).is_ok_and(|m|m.is_dir())}
fn file(p:&Path)->bool{crate::mod_library::plain(p).is_ok_and(|m|m.is_file())}
fn game(p:&Path)->bool{directory(p)&&(file(&p.join("options.txt"))||file(&p.join("servers.dat"))||["mods","resourcepacks","saves","shaderpacks"].iter().any(|n|directory(&p.join(n))))}
fn ignore(n:&str)->bool{
 let n=n.to_ascii_lowercase();
 matches!(n.as_str(),"windows"|"programdata"|"system volume information"|"$recycle.bin"|"users"|"windowsapps"|"appdata"|"node_modules"|".git"|"venbu"|"assets"|"libraries"|"natives"|"runtime"|"java"|"jre"|"cache"|"logs"|"crash-reports"|"screenshots"|"saves"|"mods"|"resourcepacks"|"shaderpacks"|"config"|"defaultconfigs"|"webcache"|"documents"|"pictures"|"videos"|"music"|"onedrive")||n.contains("credential")||n.contains("password")||n.contains("token")||n.contains("account")
}
fn inspect_count(root:&Path,kind:u8)->usize{
 let mut stack=vec![(root.to_owned(),0usize)];let mut budget=12000;let mut count=0;
 while let Some((p,depth))=stack.pop(){
  if depth>8||!directory(&p){continue}
  let Ok(entries)=fs::read_dir(p)else{continue};
  for e in entries.flatten(){if budget==0{return count}budget-=1;let p=e.path();let Ok(m)=crate::mod_library::plain(&p)else{continue};
   let name=e.file_name();let n=name.to_string_lossy().to_ascii_lowercase();
   if kind==0&&m.is_file()&&crate::mod_library::active_name(&n){count+=1;}
   else if kind==1&&((m.is_file()&&n.ends_with(".zip"))||(m.is_dir()&&file(&p.join("pack.mcmeta")))){count+=1;}
   else if kind==2&&m.is_dir()&&file(&p.join("level.dat")){count+=1;}
   else if m.is_dir()&&kind!=2{stack.push((p,depth+1));}
  }
 }
 count
}
fn candidate(p:PathBuf)->Candidate{
 Candidate{mods:inspect_count(&p.join("mods"),0),packs:inspect_count(&p.join("resourcepacks"),1),worlds:inspect_count(&p.join("saves"),2),settings:file(&p.join("options.txt")),source:p}
}
fn inside_launcher(root:&Path,found:&mut BTreeSet<PathBuf>,budget:&mut usize,limited:&mut bool){
 let mut queue=VecDeque::from([(root.to_owned(),0usize)]);
 while let Some((p,depth))=queue.pop_front(){
  if depth>6||!directory(&p){continue}
  if game(&p){if let Ok(p)=p.canonicalize(){found.insert(p);}if found.len()>=64{*limited=true;return}}
  let Ok(entries)=fs::read_dir(&p)else{continue};
  for e in entries.flatten(){if *budget==0{*limited=true;return}*budget-=1;
   let name=e.file_name();if ignore(&name.to_string_lossy()){continue}
   let p=e.path();if directory(&p){queue.push_back((p,depth+1));}
  }
 }
}
fn discover_at(launcher:Launcher,known:&[PathBuf],search:&[PathBuf])->Discovery{
 let mut found=BTreeSet::new();let mut roots=BTreeSet::new();let mut budget=24000;let mut limited=false;
 for p in known{for alias in launcher.aliases(){let path=p.join(alias);if directory(&path){if let Ok(path)=path.canonicalize(){roots.insert(path);}}}}
 let mut queue=VecDeque::from_iter(search.iter().filter(|p|directory(p)).cloned().map(|p|(p,0usize)));
 let mut seen=BTreeSet::new();
 while let Some((p,depth))=queue.pop_front(){
  if depth>3{continue}
  let Ok(canon)=p.canonicalize()else{continue};if !seen.insert(canon.clone()){continue}
  if p.file_name().and_then(|n|n.to_str()).is_some_and(|n|launcher.matches(n)){roots.insert(canon);continue}
  let Ok(entries)=fs::read_dir(&p)else{continue};
  for e in entries.flatten(){if budget==0{limited=true;break}budget-=1;let name=e.file_name();let n=name.to_string_lossy();if ignore(&n){continue}
   let child=e.path();if !directory(&child){continue}
   if launcher.matches(&n){if let Ok(p)=child.canonicalize(){roots.insert(p);}}else if depth<3{queue.push_back((child,depth+1));}
  }
  if budget==0{break}
 }
 // Preserve a separate budget for candidate traversal even if the broad search hit its cap.
 let mut inner_budget=30000;for root in roots{inside_launcher(&root,&mut found,&mut inner_budget,&mut limited);if inner_budget==0||found.len()>=64{break}}
 Discovery{candidates:found.into_iter().take(64).map(candidate).collect(),limited}
}
#[cfg(windows)]fn fixed_drives()->Vec<PathBuf>{
 #[link(name="kernel32")]extern "system"{fn GetDriveTypeW(root:*const u16)->u32;}
 (b'C'..=b'Z').filter_map(|letter|{let path=format!("{}:\\",letter as char);let wide:Vec<u16>=path.encode_utf16().chain(Some(0)).collect();(unsafe{GetDriveTypeW(wide.as_ptr())}==3).then(||PathBuf::from(path))}).collect()
}
#[cfg(not(windows))]fn fixed_drives()->Vec<PathBuf>{vec![]}
pub fn discover(launcher:Launcher)->Discovery{
 let known=["APPDATA","LOCALAPPDATA","USERPROFILE","ProgramFiles","ProgramFiles(x86)"].into_iter().filter_map(std::env::var_os).map(PathBuf::from).collect::<Vec<_>>();
 let mut search=known.clone();search.extend(fixed_drives());discover_at(launcher,&known,&search)
}
pub fn manual(path:PathBuf)->Result<Discovery,String>{
 if !directory(&path){return Err("Wybierz prawidłowy folder gry.".into())}
 let mut found=BTreeSet::new();let mut budget=30000;let mut limited=false;
 inside_launcher(&path,&mut found,&mut budget,&mut limited);
 if found.is_empty(){return Err("Nie znaleziono folderu gry z modami, paczkami, zapisami lub options.txt. Wybierz folder otwarty przez Minecraft w menu paczek zasobów (jeden poziom wyżej).".into())}
 Ok(Discovery{candidates:found.into_iter().map(candidate).collect(),limited})
}
#[cfg(test)]mod tests{use super::*;
 #[test]fn selected_launcher_discovery_and_preview(){
  let d=tempfile::tempdir().unwrap();let a=d.path().join("AppData/Roaming");let g=a.join(".ogulniega/profiles/1.21.4/client");fs::create_dir_all(g.join("mods")).unwrap();fs::create_dir_all(g.join("resourcepacks/PvP")).unwrap();fs::create_dir_all(g.join("saves/world")).unwrap();
  fs::write(g.join("mods/a.jar"),b"test").unwrap();fs::write(g.join("resourcepacks/PvP/pack.mcmeta"),b"{}").unwrap();fs::write(g.join("saves/world/level.dat"),b"world").unwrap();fs::write(g.join("options.txt"),b"fov:0.5").unwrap();
  let unrelated=a.join(".minecraft");fs::create_dir_all(unrelated.join("mods")).unwrap();
  let result=discover_at(Launcher::Ogulniega,&[a.clone()],&[a]);assert_eq!(result.candidates.len(),1);let c=&result.candidates[0];assert_eq!(c.source,g.canonicalize().unwrap());assert_eq!((c.mods,c.packs,c.worlds,c.settings),(1,1,1,true));
 }
 #[test]fn manual_multiple_instances_are_not_silently_merged(){let d=tempfile::tempdir().unwrap();for v in ["a","b"]{fs::create_dir_all(d.path().join(v).join("mods")).unwrap();}assert_eq!(manual(d.path().to_owned()).unwrap().candidates.len(),2);}
 #[test]fn selected_launcher_custom_drive_path(){let d=tempfile::tempdir().unwrap();let p=d.path().join("Games/Ogulniega Launcher/game");fs::create_dir_all(p.join("resourcepacks")).unwrap();assert_eq!(discover_at(Launcher::Ogulniega,&[],&[d.path().to_owned()]).candidates[0].source,p.canonicalize().unwrap());}
}
