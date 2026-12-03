use std::{fs,io::{Read,Write},path::{Path,PathBuf},collections::{BTreeSet,HashMap}};
type R<T>=Result<T,Box<dyn std::error::Error>>;
#[derive(Debug,Clone)]
pub struct ModFile{pub path:PathBuf,pub name:String,pub enabled:bool,pub ids:BTreeSet<String>,pub loaders:BTreeSet<String>,pub error:Option<String>,stamp:Option<(u64,std::time::SystemTime)>}
pub fn disabled_base(name:&str)->Option<&str>{
 let lower=name.to_ascii_lowercase();
 for suffix in [".disabled",".off",".disable",".inactive"]{if lower.ends_with(suffix){let b=&name[..name.len()-suffix.len()];if b.to_ascii_lowercase().ends_with(".jar"){return Some(b)}}}
 None
}
pub fn active_name(name:&str)->bool{name.to_ascii_lowercase().ends_with(".jar")}
pub fn plain(p:&Path)->R<fs::Metadata>{
 let m=fs::symlink_metadata(p)?;
 if m.file_type().is_symlink(){return Err("Dowiązanie symboliczne w folderze modów".into())}
 #[cfg(windows)]{use std::os::windows::fs::MetadataExt;if m.file_attributes()&0x400!=0{return Err("Reparse point w folderze modów".into())}}
 Ok(m)
}
fn entry(z:&mut zip::ZipArchive<fs::File>,name:&str)->R<Option<String>>{
 match z.by_name(name){Ok(f)=>{let mut b=String::new();f.take(1024*1024+1).read_to_string(&mut b)?;if b.len()>1024*1024{return Err("Za duże metadane moda".into())}Ok(Some(b))},Err(zip::result::ZipError::FileNotFound)=>Ok(None),Err(e)=>Err(e.into())}
}
fn file_stamp(meta:&fs::Metadata)->Option<(u64,std::time::SystemTime)>{Some((meta.len(),meta.modified().ok()?))}
pub fn describe(path:&Path)->R<ModFile>{
 let name=path.file_name().and_then(|n|n.to_str()).ok_or("Nieprawidłowa nazwa moda")?.to_owned();
 let meta=plain(path)?;if !meta.is_file(){return Err("Mod nie jest zwykłym plikiem".into())}let before=file_stamp(&meta);
 let mut z=zip::ZipArchive::new(fs::File::open(path)?)?;
 let mut ids=BTreeSet::new();let mut loaders=BTreeSet::new();
 if let Some(raw)=entry(&mut z,"fabric.mod.json")?{let v:serde_json::Value=serde_json::from_str(&raw)?;if let Some(id)=v["id"].as_str(){ids.insert(id.to_owned());loaders.insert("fabric".into());}for p in v["provides"].as_array().into_iter().flatten(){if let Some(id)=p.as_str(){ids.insert(id.to_owned());}}}
 if let Some(raw)=entry(&mut z,"quilt.mod.json")?{let v:serde_json::Value=serde_json::from_str(&raw)?;if let Some(id)=v["quilt_loader"]["id"].as_str(){ids.insert(id.to_owned());loaders.insert("quilt".into());}}
 for (file,loader) in [("META-INF/mods.toml","forge"),("META-INF/neoforge.mods.toml","neoforge")]{
  if let Some(raw)=entry(&mut z,file)?{let v:toml::Value=toml::from_str(&raw)?;if let Some(mods)=v.get("mods").and_then(|x|x.as_array()){for m in mods{if let Some(id)=m.get("modId").and_then(|x|x.as_str()){ids.insert(id.to_owned());loaders.insert(loader.into());}}}}
 }
 let after=plain(path).ok().filter(|m|m.is_file()).and_then(|m|file_stamp(&m));let stamp=before.filter(|s|Some(*s)==after);
 Ok(ModFile{path:path.to_owned(),name:name.clone(),enabled:active_name(&name),error:if ids.is_empty(){Some("Nieznany modloader lub brak metadanych".into())}else{None},ids,loaders,stamp})
}
// Separate runtime files from the complete, recursive library.
pub fn is_root_mod(dir:&Path,m:&ModFile)->bool{m.path.parent()==Some(dir.join("mods").as_path())}
fn walk(root:&Path,recursive:bool,depth:usize,budget:&mut usize,rows:&mut Vec<ModFile>,previous:&HashMap<&Path,&ModFile>)->R<()>{
 if depth>64{return Err("Przekroczono limit 64 poziomów folderów modów".into())}
 if !plain(root)?.is_dir(){return Err("Nieprawidłowy folder mods".into())}
 for e in fs::read_dir(root)?{let e=e?;if *budget==0{return Err("Przekroczono limit 500 000 wpisów w folderze mods".into())}*budget-=1;
  let path=e.path();let name=e.file_name().to_string_lossy().into_owned();
  let meta=match plain(&path){Ok(m)=>m,Err(_)=>continue};
  if meta.is_dir(){if recursive{walk(&path,true,depth+1,budget,rows,previous)?;}continue}
  if !meta.is_file()||(!active_name(&name)&&disabled_base(&name).is_none()){continue}
  if rows.len()>=10000{return Err("Przekroczono limit 10 000 plików modów".into())}
  if let Some(old)=previous.get(path.as_path()){
   if old.stamp.is_some()&&old.stamp==file_stamp(&meta)&&old.error.is_none(){rows.push((**old).clone());continue}
  }
  match describe(&path){Ok(m)=>rows.push(m),Err(e)=>rows.push(ModFile{path,name:name.clone(),enabled:active_name(&name),ids:BTreeSet::new(),loaders:BTreeSet::new(),error:Some(e.to_string()),stamp:None})}
 }Ok(())
}
fn scan_impl(dir:&Path,recursive:bool,previous:&[ModFile])->R<Vec<ModFile>>{
 let root=dir.join("mods");
 let previous:HashMap<&Path,&ModFile>=previous.iter().map(|m|(m.path.as_path(),m)).collect();
 let mut rows=Vec::new();let mut budget=500000;
 match fs::symlink_metadata(&root){Ok(_)=>walk(&root,recursive,0,&mut budget,&mut rows,&previous)?,Err(e) if e.kind()==std::io::ErrorKind::NotFound=>{},Err(e)=>return Err(e.into())}
 if recursive&&dir.is_dir(){
  // Retain visibility of archived version sets after activation; these are not runtime mods.
  for e in fs::read_dir(dir)?{let e=e?;let name=e.file_name().to_string_lossy().into_owned();let p=e.path();
   if (name.starts_with("venbu-mod-sets-")||name=="venbu-imported-mod-sets")&&plain(&p).is_ok_and(|m|m.is_dir()){walk(&p,true,0,&mut budget,&mut rows,&previous)?;}
  }
 }
 rows.sort_by_cached_key(|m|(m.path.to_string_lossy().to_ascii_lowercase(),m.path.clone()));Ok(rows)
}
pub fn scan(dir:&Path)->R<Vec<ModFile>>{scan_impl(dir,false,&[])}
pub fn scan_all(dir:&Path)->R<Vec<ModFile>>{scan_impl(dir,true,&[])}
// Reuse only successful metadata reads for unchanged paths on passive refresh.
// Explicit refresh and operations that modify files always perform fresh reads.
pub fn scan_all_cached(dir:&Path,previous:&[ModFile])->R<Vec<ModFile>>{if previous.is_empty(){scan_all(dir)}else{scan_impl(dir,true,previous)}}
// Cached presentation data: rebuilding is necessary only when the scan
// snapshot or the user's filter changes, never on every GUI frame.
pub struct LibraryView{
 pub rows:std::sync::Arc<Vec<ModFile>>,
 root:PathBuf,
 query:String,
 filter:usize,
 pub visible:Vec<usize>,
 pub on:usize,
 pub off:usize,
 pub loader:Option<&'static str>,
}
impl LibraryView{
 pub fn new(rows:std::sync::Arc<Vec<ModFile>>,dir:&Path,query:&str,filter:usize)->Self{
  let root=dir.join("mods");
  let mut on=0;let mut off=0;let mut visible=Vec::with_capacity(rows.len());
  for (index,m) in rows.iter().enumerate(){
   let direct=m.path.parent()==Some(root.as_path());
   if direct{if m.enabled{on+=1}else{off+=1}}
   let matches_filter=match filter{0=>true,1=>direct&&m.enabled,2=>direct&&!m.enabled,3=>!direct,_=>false};
   if matches_filter&&(query.is_empty()||m.path.strip_prefix(&root).unwrap_or(&m.path).to_string_lossy().to_lowercase().contains(query)||m.ids.iter().any(|id|id.to_lowercase().contains(query))){visible.push(index);}
  }
  let loader=detected_loader(rows.iter().filter(|m|m.path.parent()==Some(root.as_path())));
  Self{rows,root,query:query.to_owned(),filter,visible,on,off,loader}
 }
 pub fn matches(&self,rows:&std::sync::Arc<Vec<ModFile>>,dir:&Path,query:&str,filter:usize)->bool{
  std::sync::Arc::ptr_eq(&self.rows,rows)&&self.root==dir.join("mods")&&self.query==query&&self.filter==filter
 }
}
pub fn supports(m:&ModFile,loader:&str)->bool{m.loaders.contains(loader)||(loader=="quilt"&&m.loaders.contains("fabric"))}
pub fn detected_loader<'a,I>(rows:I)->Option<&'static str> where I:IntoIterator<Item=&'a ModFile>,I::IntoIter:Clone{
 let rows=rows.into_iter();
 let mut possibilities:BTreeSet<&str>=["fabric","quilt","forge","neoforge"].into_iter().collect();let mut known=0;
 let active_known=rows.clone().any(|m|m.enabled&&!m.loaders.is_empty());
 for m in rows.filter(|m|(!active_known||m.enabled)&&!m.loaders.is_empty()){known+=1;possibilities.retain(|l|supports(m,l));}
 if known==0{return None}
 if possibilities.len()==1{return possibilities.into_iter().next()}
 if possibilities.len()==2&&possibilities.contains("fabric")&&possibilities.contains("quilt"){return Some("fabric")}
 None
}
pub fn enable_compatible(dir:&Path,loader:&str)->R<String>{
 let rows=scan(dir)?;let mut occupied:BTreeSet<String>=rows.iter().filter(|m|m.enabled).flat_map(|m|m.ids.iter().cloned()).collect();let mut done=0;let mut skipped=0;
 for m in rows.iter().filter(|m|!m.enabled){if m.error.is_some()||!supports(m,loader)||m.ids.iter().any(|id|occupied.contains(id)){skipped+=1;continue}
  match crate::instances::toggle_mod(dir,&m.path){Ok(_)=>{occupied.extend(m.ids.iter().cloned());done+=1},Err(_)=>skipped+=1}
 }Ok(format!("Włączono {done} modów; pominięto {skipped} (duplikaty, inny loader lub błędne metadane). Sprawdź zgodność wersji Minecraft."))
}
pub fn install_new(stage:&Path,dst:&Path,files:&[PathBuf])->R<usize>{
 if !plain(dst)?.is_dir()||!plain(stage)?.is_dir(){return Err("Nieprawidłowy folder mods lub staging".into())}
 let mut names=BTreeSet::new();
 for file in files{
  if file.parent()!=Some(stage)||!plain(file)?.is_file(){return Err("Nieprawidłowy plik staging".into())}
  let name=file.file_name().and_then(|n|n.to_str()).ok_or("Brak nazwy")?;
  if (!active_name(name)&&disabled_base(name).is_none())||!names.insert(name.to_ascii_lowercase()){return Err("Nieprawidłowa lub powielona nazwa moda".into())}
  match fs::symlink_metadata(dst.join(name)){Ok(_)=>return Err("Mod już istnieje".into()),Err(e) if e.kind()==std::io::ErrorKind::NotFound=>{},Err(e)=>return Err(e.into())}
 }
 let mut installed:Vec<PathBuf>=Vec::new();
 let r=(||->R<usize>{for file in files{
  if file.parent()!=Some(stage)||!plain(file)?.is_file(){return Err("Nieprawidłowy plik staging".into())}
  let target=dst.join(file.file_name().ok_or("Brak nazwy")?);
  let mut out=fs::OpenOptions::new().write(true).create_new(true).open(&target)?;
  installed.push(target);
  std::io::copy(&mut fs::File::open(file)?,&mut out)?;out.flush()?;out.sync_all()?;
 }Ok(installed.len())})();
 if r.is_err(){for path in installed{let _=fs::remove_file(path);}}r
}
#[cfg(test)]mod tests{
 use super::*;
 fn root()->PathBuf{let p=std::env::temp_dir().join(format!("venbu-mod-test-{}",std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()));fs::create_dir_all(p.join("mods")).unwrap();p}
 fn jar(path:&Path,id:&str){let mut z=zip::ZipWriter::new(fs::File::create(path).unwrap());z.start_file("fabric.mod.json",zip::write::SimpleFileOptions::default()).unwrap();z.write_all(&serde_json::to_vec(&serde_json::json!({"id":id,"version":"1"})).unwrap()).unwrap();z.finish().unwrap();}
 #[test]fn imported_disabled_and_duplicates(){let p=root();jar(&p.join("mods/a.jar"),"a");jar(&p.join("mods/b.jar.off"),"b");jar(&p.join("mods/a-copy.jar.disabled"),"a");let rows=scan(&p).unwrap();assert_eq!(detected_loader(&rows),Some("fabric"));enable_compatible(&p,"fabric").unwrap();assert!(p.join("mods/b.jar").exists());assert!(p.join("mods/a-copy.jar.disabled").exists());fs::remove_dir_all(p).unwrap();}
 #[test]fn recursive_library_separates_active_and_nested(){
 let p=root();let a=p.join("mods/1.21.4 sodium");let b=p.join("mods/1.20.6/extra/a/b/c/d");fs::create_dir_all(&a).unwrap();fs::create_dir_all(&b).unwrap();
 jar(&p.join("mods/same.jar"),"root");jar(&a.join("same.jar"),"nested");jar(&b.join("off.jar.disabled"),"off");fs::write(b.join("broken.jar"),b"not a zip").unwrap();fs::write(b.join("readme.txt"),b"not a mod").unwrap();
 let rows=scan_all(&p).unwrap();assert_eq!(rows.len(),4);assert_eq!(scan(&p).unwrap().len(),1);assert_eq!(rows.iter().filter(|r|is_root_mod(&p,r)).count(),1);
 assert!(rows.iter().any(|r|r.name=="off.jar.disabled"&&!r.enabled));assert!(rows.iter().any(|r|r.name=="broken.jar"&&r.error.is_some()));assert!(rows.iter().any(|r|r.ids.contains("nested")));assert!(a.join("same.jar").exists());fs::remove_dir_all(p).unwrap();
 }
 #[test]fn view_filters_and_invalidates_by_snapshot(){
  let p=root();let nested=p.join("mods/nested");fs::create_dir(&nested).unwrap();
  jar(&p.join("mods/a.jar"),"alpha");jar(&p.join("mods/b.jar.disabled"),"beta");jar(&nested.join("c.jar"),"gamma");
  let rows=std::sync::Arc::new(scan_all(&p).unwrap());
  let all=LibraryView::new(rows.clone(),&p,"",0);assert_eq!((all.on,all.off,all.visible.len()),(1,1,3));assert_eq!(all.loader,Some("fabric"));
  assert!(all.matches(&rows,&p,"",0));assert!(!all.matches(&rows,&p,"alpha",0));
  let view=LibraryView::new(rows.clone(),&p,"beta",2);assert_eq!(view.visible.len(),1);assert!(rows[view.visible[0]].ids.contains("beta"));
  assert_eq!(LibraryView::new(rows.clone(),&p,"",3).visible.len(),1);
  assert!(!all.matches(&std::sync::Arc::new((*rows).clone()),&p,"",0));fs::remove_dir_all(p).unwrap();
 }
 #[test]fn cached_refresh_tracks_changes_and_deletions(){
 let p=root();let a=p.join("mods/a.jar");let b=p.join("mods/b.jar");jar(&a,"first");jar(&b,"second");
 let old=scan_all(&p).unwrap();assert_eq!(scan_all_cached(&p,&old).unwrap().len(),2);
 std::fs::write(&a,b"broken archive").unwrap();std::fs::remove_file(&b).unwrap();
 let fresh=scan_all_cached(&p,&old).unwrap();assert_eq!(fresh.len(),1);assert!(fresh[0].error.is_some());
 jar(&a,"replacement");let fresh=scan_all_cached(&p,&fresh).unwrap();assert!(fresh[0].ids.contains("replacement"));
 std::fs::remove_dir_all(p).unwrap();
 }
 #[test]fn merging_never_overwrites(){let p=root();let d=p.join("mods");let stage=p.join("stage");fs::create_dir(&stage).unwrap();fs::write(d.join("old.jar"),b"old").unwrap();fs::write(stage.join("new.jar"),b"new").unwrap();fs::write(stage.join("old.jar"),b"bad").unwrap();assert!(install_new(&stage,&d,&[stage.join("new.jar"),stage.join("old.jar")]).is_err());assert_eq!(fs::read(d.join("old.jar")).unwrap(),b"old");assert!(!d.join("new.jar").exists());assert_eq!(install_new(&stage,&d,&[stage.join("new.jar")]).unwrap(),1);fs::remove_dir_all(p).unwrap();}
}

#[cfg(test)] mod polish_tests{use super::*;#[test]fn missing_and_invalid_mod_directory(){let p=std::env::temp_dir().join(format!("venbu-polish-scan-{}",std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()));fs::create_dir(&p).unwrap();assert!(scan_all(&p).unwrap().is_empty());fs::write(p.join("mods"),b"not a directory").unwrap();assert!(scan_all(&p).is_err());fs::remove_dir_all(p).unwrap();}}

#[cfg(test)]mod archived_library_tests{use super::*;#[test]fn archived_sets_visible_not_active(){let d=tempfile::tempdir().unwrap();let p=d.path().join("venbu-mod-sets-123/1.21.4");fs::create_dir_all(&p).unwrap();fs::write(p.join("old.jar"),"test").unwrap();assert_eq!(scan_all(d.path()).unwrap().len(),1);assert!(scan(d.path()).unwrap().is_empty());assert!(crate::mod_sets::folders_from_rows(d.path(),&scan_all(d.path()).unwrap()).is_empty());}}
