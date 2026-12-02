// Version-scoped mod folders copied from other launchers. Never alter the original launcher.
use std::{fs,path::{Path,PathBuf},collections::BTreeSet};
use crate::mod_library as lib;
type R<T>=Result<T,Box<dyn std::error::Error>>;
fn mod_name(name:&str)->bool{lib::active_name(name)||lib::disabled_base(name).is_some()}
fn collect(root:&Path,depth:u8,out:&mut Vec<PathBuf>,budget:&mut usize)->R<()>{
 if depth>40{return Err("Przekroczono limit 40 poziomów folderów modów".into())}if !lib::plain(root)?.is_dir(){return Ok(())}
 let mut has=false;let mut sub=Vec::new();
 for entry in fs::read_dir(root)?{let e=entry?;if *budget==0{return Err("Za dużo plików w podfolderach modów".into())}*budget-=1;
 let name=e.file_name().to_string_lossy().into_owned();let p=e.path();let Ok(meta)=lib::plain(&p)else{continue};if meta.is_file()&&mod_name(&name){has=true;}else if meta.is_dir(){sub.push(p);}
 }
 if has{out.push(root.to_path_buf());}for p in sub{collect(&p,depth+1,out,budget)?;}Ok(())
}
pub fn folders(dir:&Path)->R<Vec<PathBuf>>{
 let root=dir.join("mods");if !root.exists(){return Ok(vec![])}
 let mut out=Vec::new();let mut budget=150000;collect(&root,0,&mut out,&mut budget)?;
 out.retain(|p|p!=&root);out.sort();Ok(out)
}
// The read-only library already scanned every eligible JAR. Derive the
// visible set folders from that same snapshot instead of walking the disk twice.
pub fn folders_from_rows(dir:&Path,rows:&[lib::ModFile])->Vec<PathBuf>{
 let root=dir.join("mods");
 rows.iter().filter_map(|m|m.path.parent()).filter(|p|*p!=root.as_path()&&p.starts_with(&root)).map(Path::to_path_buf).collect::<BTreeSet<_>>().into_iter().collect()
}
pub fn matches_version(path:&Path,root:&Path,mc:&str)->bool{
 // Token boundaries prevent 1.21.4 from matching 1.21.40 or 1.21.4.1.
 path.strip_prefix(root).ok().is_some_and(|p|p.components().any(|c|c.as_os_str().to_string_lossy().split(|ch:char|!ch.is_ascii_digit()&&ch!='.').any(|token|token==mc)))
}
pub fn auto_choice(dir:&Path,mc:&str)->R<Option<PathBuf>>{
 let root=dir.join("mods");let choices=folders(dir)?;let matching=choices.into_iter().filter(|p|matches_version(p,&root,mc)).collect::<Vec<_>>();
 Ok(if matching.len()==1{matching.into_iter().next()}else{None})
}
pub fn owned_import(dir:&Path,imports:&Path)->bool{
 if !lib::plain(dir).is_ok_and(|m|m.is_dir()){return false}
 let (Ok(d),Ok(r))=(dir.canonicalize(),imports.canonicalize())else{return false};
 d.parent()==Some(r.as_path())&&d.file_name().is_some_and(|n|n.to_string_lossy().starts_with("import-"))
}

fn version_token(name:&str)->Option<&str>{
 name.split(|c:char|!c.is_ascii_digit()&&c!='.').find(|s|{
  let mut t=s.split('.');let first=t.next();let second=t.next();
  first.and_then(|v|v.parse::<u32>().ok()).is_some_and(|v|v==1||(26..=99).contains(&v))&&second.is_some_and(|x|!x.is_empty()&&x.bytes().all(|b|b.is_ascii_digit()))&&t.all(|x|!x.is_empty()&&x.bytes().all(|b|b.is_ascii_digit()))
 })
}
fn group_for(root:&Path,path:&Path)->Option<(PathBuf,String)>{
 let rel=path.parent()?.strip_prefix(root).ok()?;let mut current=root.to_path_buf();
 for c in rel.components(){
  current.push(c.as_os_str());let name=c.as_os_str().to_string_lossy();
  if let Some(version)=version_token(&name){return Some((current,version.to_owned()))}
 }
 None
}
fn ignored(root:&Path,path:&Path)->bool{
 let Ok(rel)=path.strip_prefix(root)else{return true};
 rel.components().any(|c|{let n=c.as_os_str().to_string_lossy().to_ascii_lowercase();n.starts_with('.')||matches!(n.as_str(),"backup"|"backups"|"archive"|"archives"|"disabled"|"inactive"|"old"|"wyłączone"|"kopie")})
}
pub fn groups(dir:&Path,rows:&[lib::ModFile],mc:&str)->Vec<PathBuf>{
 let root=dir.join("mods");
 rows.iter().filter(|m|!ignored(&root,&m.path)).filter_map(|m|group_for(&root,&m.path)).filter(|(_,version)|version==mc).map(|(p,_)|p).collect::<BTreeSet<_>>().into_iter().collect()
}
fn selection_path(dir:&Path,mc:&str)->R<PathBuf>{
 if mc.is_empty()||mc.len()>80||!mc.bytes().all(|b|b.is_ascii_alphanumeric()||matches!(b,b'.'|b'-'|b'_'|b'+')){return Err("Nieprawidłowa wersja".into())}
 Ok(dir.join(format!("venbu-mod-selection-{mc}.json")))
}
pub fn choose(dir:&Path,rows:&[lib::ModFile],mc:&str,chosen:&Path)->R<String>{
 use std::io::Write;
 if !groups(dir,rows,mc).iter().any(|p|p==chosen){return Err("Zestaw nie pasuje do wybranej wersji".into())}
 let relative=chosen.strip_prefix(dir.join("mods"))?;
 let data=serde_json::to_vec(&relative)?;
 let mut tmp=tempfile::NamedTempFile::new_in(dir)?;tmp.write_all(&data)?;tmp.as_file().sync_all()?;tmp.persist(selection_path(dir,mc)?)?;
 Ok(format!("Wybrano zestaw {}. Nie przeniesiono żadnych plików.",relative.display()))
}
pub fn selected_group(dir:&Path,rows:&[lib::ModFile],mc:&str)->R<Option<PathBuf>>{
 let candidates=groups(dir,rows,mc);
 if candidates.len()<=1{return Ok(candidates.into_iter().next())}
 let path=selection_path(dir,mc)?;
 if lib::plain(&path).is_ok_and(|m|m.is_file()&&m.len()<=8192){
  if let Ok(rel)=serde_json::from_slice::<PathBuf>(&fs::read(path)?){
   if rel.components().all(|c|matches!(c,std::path::Component::Normal(_))){
    let selected=dir.join("mods").join(rel);if candidates.contains(&selected){return Ok(Some(selected))}
   }
  }
 }
 Err("Kilka zestawów dla tej wersji Minecraft. Wybierz zestaw w zakładce Mody.".into())
}
pub fn scoped_rows(dir:&Path,rows:&[lib::ModFile],mc:&str,loader:&str)->R<Vec<lib::ModFile>>{
 let root=dir.join("mods");
 if loader!="fabric"{return Ok(rows.iter().filter(|m|lib::is_root_mod(dir,m)).cloned().collect())}
 let chosen=selected_group(dir,rows,mc)?;
 Ok(rows.iter().filter(|m|{
  if ignored(&root,&m.path){return false}
  if lib::is_root_mod(dir,m){return true}
  if !lib::supports(m,loader){return false}
  if let Some((group,version))=group_for(&root,&m.path){
   if version!=mc||chosen.as_ref()!=Some(&group){return false}
   // Never include a different version nested below a matching group.
   if let Ok(rest)=m.path.parent().unwrap_or(&root).strip_prefix(&group){
    if rest.components().any(|c|version_token(&c.as_os_str().to_string_lossy()).is_some_and(|v|v!=mc)){return false}
   }
   true
  }else{true}
 }).cloned().collect())
}
pub fn install_directory(dir:&Path,mc:&str,loader:&str)->R<PathBuf>{
 let root=dir.join("mods");
 if loader!="fabric"{return Ok(root)}
 let rows=lib::scan_all(dir)?;
 if let Some(chosen)=selected_group(dir,&rows,mc)?{return Ok(chosen)}
 if rows.iter().any(|m|group_for(&root,&m.path).is_some()){
  if mc.is_empty()||mc.len()>80||!mc.as_bytes()[0].is_ascii_alphanumeric()||!mc.as_bytes()[mc.len()-1].is_ascii_alphanumeric()||!mc.bytes().all(|b|b.is_ascii_alphanumeric()||matches!(b,b'.'|b'-'|b'_'|b'+')){return Err("Nieprawidłowa wersja".into())}
  return Ok(root.join(mc))
 }
 Ok(root)
}
pub fn digest(p:&Path)->R<String>{
 use sha2::{Sha256,Digest};use std::io::Read;
 let mut f=fs::File::open(p)?;let mut h=Sha256::new();let mut b=[0u8;65536];
 loop{let n=f.read(&mut b)?;if n==0{break}h.update(&b[..n]);}Ok(format!("{:x}",h.finalize()))
}
pub fn effective(dir:&Path,mc:&str,loader:&str)->R<Vec<lib::ModFile>>{
 let all=if loader=="fabric"{lib::scan_all(dir)?}else{lib::scan(dir)?};
 effective_from_rows(dir,&all,mc,loader)
}
pub fn effective_from_rows(dir:&Path,all:&[lib::ModFile],mc:&str,loader:&str)->R<Vec<lib::ModFile>>{
 let mut candidates=scoped_rows(dir,all,mc,loader)?;
 candidates.sort_by_key(|m|(!lib::is_root_mod(dir,m),m.path.clone()));
 let mut result:Vec<lib::ModFile>=Vec::new();
 let mut occupied=std::collections::BTreeMap::<String,Vec<usize>>::new();
 for m in candidates{
  let hits=m.ids.iter().flat_map(|id|occupied.get(id).into_iter().flatten().copied()).collect::<BTreeSet<_>>();
  let mut copy=false;
  for i in hits{
   let old=&result[i];
   // The default Fabric directory scanner still sees both root JARs.
   // Require the user to disable duplicates inside that directory.
   let both_root=lib::is_root_mod(dir,old)&&lib::is_root_mod(dir,&m);
   if !both_root&&old.ids==m.ids&&digest(&old.path)?==digest(&m.path)?{copy=true;break}
   if old.enabled&&m.enabled{return Err(format!("Konflikt modów: {} i {}. Wyłącz jedną wersję.",old.path.strip_prefix(dir).unwrap_or(&old.path).display(),m.path.strip_prefix(dir).unwrap_or(&m.path).display()).into())}
  }
  if copy{continue}
  for id in &m.ids{occupied.entry(id.clone()).or_default().push(result.len());}
  result.push(m);
 }
 Ok(result)
}
// Fabric supports an @file of additional mod paths. Keep the default root
// mods directory for shared mods and add only selected nested JARs.
pub struct RuntimeList{_temp:tempfile::TempDir,pub args:[String;1],pub count:usize,pub rows:Vec<lib::ModFile>}
pub fn runtime_list(dir:&Path,mc:&str)->R<RuntimeList>{
 use std::io::Write;
 let rows=effective(dir,mc,"fabric")?;
 let temp=tempfile::Builder::new().prefix("venbu-runtime-").tempdir_in(dir)?;
 let folder=temp.path().file_name().and_then(|n|n.to_str()).ok_or("Nieprawidłowa nazwa manifestu")?.to_owned();
 let mut file=fs::File::create(temp.path().join("active-mods.txt"))?;
 let mut count=0;
 for m in rows.iter().filter(|m|m.enabled){
  count+=1;if lib::is_root_mod(dir,m){continue}
  let rel=m.path.strip_prefix(dir)?.to_str().ok_or("Nazwa moda nie jest UTF-8")?;
  if rel.contains(|c:char|c=='\n'||c=='\r')||rel.trim()!=rel{return Err("Nieprawidłowa ścieżka moda".into())}
  writeln!(file,"{}",rel.replace('\\',"/"))?;
 }
 file.sync_all()?;
 Ok(RuntimeList{_temp:temp,args:[format!("-Dfabric.addMods=@{folder}/active-mods.txt")],count,rows})
}
#[cfg(test)]mod scope_tests{
 use super::*;use std::io::Write;
 fn jar(p:&Path,id:&str){fs::create_dir_all(p.parent().unwrap()).unwrap();let mut z=zip::ZipWriter::new(fs::File::create(p).unwrap());z.start_file("fabric.mod.json",zip::write::SimpleFileOptions::default()).unwrap();z.write_all(&serde_json::to_vec(&serde_json::json!({"id":id,"version":"1"})).unwrap()).unwrap();z.finish().unwrap();}
 #[test]fn version_tree_not_flattened(){
  let d=tempfile::tempdir().unwrap();let p=d.path();
  jar(&p.join("mods/shared.jar"),"shared");jar(&p.join("mods/1.21.4/extra/perspective.jar"),"perspective");jar(&p.join("mods/1.21.4/hidden.jar.disabled"),"off");jar(&p.join("mods/1.21.40/wrong.jar"),"wrong");jar(&p.join("mods/1.21.4/1.21.1/wrong2.jar"),"wrong2");
  let list=runtime_list(p,"1.21.4").unwrap();assert_eq!(list.count,2);let raw=fs::read_to_string(list._temp.path().join("active-mods.txt")).unwrap();
  assert!(raw.contains("mods/1.21.4/extra/perspective.jar"));assert!(!raw.contains("shared.jar"));assert_eq!(install_directory(p,"1.21.4","fabric").unwrap(),p.join("mods/1.21.4"));assert!(!raw.contains("wrong"));assert!(!raw.contains("hidden"));assert!(!p.join("mods/perspective.jar").exists());
 }
 #[test]fn multiple_groups_need_selection_and_identical_duplicates_are_safe(){
  let d=tempfile::tempdir().unwrap();let p=d.path();
  jar(&p.join("mods/1.21.4 sodium/a.jar"),"a");jar(&p.join("mods/1.21.4 fabric/b.jar"),"b");
  assert!(effective(p,"1.21.4","fabric").is_err());
  choose(p,&lib::scan_all(p).unwrap(),"1.21.4",&p.join("mods/1.21.4 sodium")).unwrap();
  fs::copy(p.join("mods/1.21.4 sodium/a.jar"),p.join("mods/a.jar.disabled")).unwrap();
  let selected=effective(p,"1.21.4","fabric").unwrap();assert_eq!(selected.len(),1);assert!(!selected[0].enabled);
 }
}
