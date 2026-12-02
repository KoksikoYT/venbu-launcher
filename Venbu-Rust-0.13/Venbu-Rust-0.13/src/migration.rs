use std::{fs,io,path::{Path,PathBuf}};
const ROOTS:&[&str]=&["saves","mods","config","resourcepacks","shaderpacks","screenshots","options.txt","optionsof.txt","optionsshaders.txt","servers.dat","servers.dat_old","schematics","waypoints","XaeroWaypoints","XaeroWorldMap","journeymap","replay_recordings"];
const MAX_BYTES:u64=16*1024*1024*1024;
const MAX_FILES:usize=150_000;
fn invalid(s:&str)->io::Error{io::Error::new(io::ErrorKind::InvalidInput,s)}
fn excluded(name:&str)->bool{
 let n=name.to_ascii_lowercase();
 ["token","account","credential","session","password","secret"].iter().any(|x|n.contains(x))||
 matches!(n.as_str(),"logs"|"crash-reports"|"webcache"|".git"|".env"|"launcher_profiles.json"|"launcher_settings.json"|"usercache.json"|"session.lock")||
 [".exe",".dll",".bat",".cmd",".ps1",".lnk",".vbs",".scr",".msi"].iter().any(|x|n.ends_with(x))
}
fn safe_meta(p:&Path)->io::Result<fs::Metadata>{
 let m=fs::symlink_metadata(p)?;
 if m.file_type().is_symlink(){return Err(invalid("Dowiązanie symboliczne"))}
 #[cfg(windows)]{use std::os::windows::fs::MetadataExt;if m.file_attributes()&0x400!=0{return Err(invalid("Reparse point"))}}
 Ok(m)
}
fn looks_like_game(p:&Path)->bool{
 safe_meta(p).is_ok_and(|m|m.is_dir())&&ROOTS.iter().chain(["resource_packs","texturepacks"].iter()).any(|n|safe_meta(&p.join(n)).is_ok())
}
fn game_root(src:&Path)->io::Result<PathBuf>{
 if !safe_meta(src)?.is_dir(){return Err(invalid("Wybierz folder gry"))}
 if src.file_name().is_some_and(|n|n.to_string_lossy().eq_ignore_ascii_case("mods")){if let Some(parent)=src.parent(){if looks_like_game(parent){return parent.canonicalize()}}}
 if looks_like_game(src){return src.canonicalize()}
 let candidates=[".minecraft","minecraft","legacy-profile","legacy-profile/minecraft"].into_iter().map(|n|src.join(n)).filter(|p|looks_like_game(p)).collect::<Vec<_>>();
 match candidates.as_slice(){[p]=>p.canonicalize(),[]=>Err(invalid("Nie znaleziono danych gry. Wybierz folder zawierający saves, mods lub options.txt.")),_=>Err(invalid("Znaleziono kilka instancji. Wybierz konkretny folder gry."))}
}
fn copy(src:&Path,dst:&Path,depth:u8,files:&mut usize,bytes:&mut u64)->io::Result<()>{
 if excluded(&src.file_name().unwrap_or_default().to_string_lossy()){return Ok(())}
 if depth>40{return Err(invalid("Za głęboka struktura plików"))}
 let m=safe_meta(src)?;
 if m.is_dir(){fs::create_dir(dst)?;for e in fs::read_dir(src)?{let e=e?;copy(&e.path(),&dst.join(e.file_name()),depth+1,files,bytes)?;}}
 else if m.is_file(){
 if *files>=MAX_FILES||m.len()>MAX_BYTES.saturating_sub(*bytes){return Err(invalid("Przekroczono limit importu (16 GiB / 150 000 plików)"))}
 let mut input=fs::File::open(src)?;let mut output=fs::OpenOptions::new().write(true).create_new(true).open(dst)?;
 let limit=MAX_BYTES.saturating_sub(*bytes).min(m.len());let n=io::copy(&mut std::io::Read::take(&mut input,limit+1),&mut output)?;
 if n!=m.len()||n>limit{return Err(invalid("Plik zmienił się podczas importu"))}
 *files+=1;*bytes+=n;
 }else{return Err(invalid("Nieobsługiwany typ pliku"))}Ok(())
}
// Resolve the real game directory even when the user selected a deep mod folder.
fn source_root(src:&Path)->io::Result<PathBuf>{
 if !safe_meta(src)?.is_dir(){return Err(invalid("Wybierz folder gry"))}
 for ancestor in src.ancestors().take(41){
  if !safe_meta(ancestor).is_ok_and(|m|m.is_dir()){return Err(invalid("Nieprawidłowy folder nadrzędny importu"))}
  if ancestor.file_name().is_some_and(|n|n.to_string_lossy().eq_ignore_ascii_case("mods")){
   if let Some(parent)=ancestor.parent(){if looks_like_game(parent){return parent.canonicalize()}}
   break
  }
 }
 game_root(src)
}
fn safe_version(mc:&str)->bool{!mc.is_empty()&&mc.len()<=80&&mc.as_bytes()[0].is_ascii_alphanumeric()&&mc.as_bytes()[mc.len()-1].is_ascii_alphanumeric()&&mc.bytes().all(|b|b.is_ascii_alphanumeric()||matches!(b,b'.'|b'-'|b'_'|b'+'))}
fn valid_data_layer(p:&Path)->bool{
 safe_meta(p).is_ok_and(|m|m.is_dir())&&["options.txt","config","resourcepacks","resource_packs","texturepacks","shaderpacks"].iter().any(|name|safe_meta(&p.join(name)).is_ok())
}
fn layers(root:&Path,chosen:&Path,mc:&str)->Vec<PathBuf>{
 // Only known layouts, never a broad scan of private launcher data.
 let mut out=Vec::new();
 if safe_version(mc){
  let selected=chosen.canonicalize().ok();
  if let Some(p)=selected.filter(|p|p.starts_with(root.join("mods"))&&valid_data_layer(p)){out.push(p);}
  let mut matching=Vec::new();
  for parent in [root.join("mods"),root.join("versions"),root.join("instances"),root.to_owned()]{
   if !safe_meta(&parent).is_ok_and(|m|m.is_dir()){continue}
   if let Ok(entries)=fs::read_dir(&parent){for e in entries.flatten().take(1000){
    let name=e.file_name().to_string_lossy().into_owned();
    if !name.split(|c:char|!c.is_ascii_digit()&&c!='.').any(|token|token==mc)&&name!=mc{continue}
    let path=e.path();if !safe_meta(&path).is_ok_and(|m|m.is_dir()){continue}
    for p in [path.join(".minecraft"),path.join("minecraft"),path]{
     if valid_data_layer(&p){matching.push(p);break}
    }
   }}
  }
  matching.sort();matching.dedup();
  if matching.len()==1&&!out.contains(&matching[0]){out.push(matching.remove(0));}
 }
 out.push(root.to_owned());
 // Some wrappers keep global resource packs/config in one known child.
 let nested=[root.join(".minecraft"),root.join("minecraft")].into_iter().filter(|p|valid_data_layer(p)).collect::<Vec<_>>();
 if nested.len()==1&&!out.contains(&nested[0]){out.push(nested[0].clone());}
 out
}
fn merge_copy(src:&Path,dst:&Path,existing:Option<&Path>,depth:u8,n:&mut usize,bytes:&mut u64,skipped:&mut usize)->io::Result<()>{
 if excluded(&src.file_name().unwrap_or_default().to_string_lossy()){*skipped+=1;return Ok(())}
 if depth>40{return Err(invalid("Za głęboka struktura plików"))}
 let meta=match safe_meta(src){Ok(m)=>m,Err(e) if e.kind()==io::ErrorKind::InvalidInput=>{*skipped+=1;return Ok(())},Err(e)=>return Err(e)};
 if let Some(current)=existing{
  // Restoring a source filename must not undo an ON/OFF choice made in Venbu.
  let name=current.file_name().unwrap_or_default().to_string_lossy();
  if meta.is_file()&&(crate::mod_library::active_name(&name)||crate::mod_library::disabled_base(&name).is_some()){
   let key=crate::mod_library::disabled_base(&name).unwrap_or(&name);
   if let Some(parent)=current.parent(){
    if safe_meta(parent).is_ok_and(|m|m.is_dir()){
     for entry in fs::read_dir(parent)?{
      let entry=entry?;let candidate=entry.file_name();let candidate=candidate.to_string_lossy();
      if (crate::mod_library::active_name(&candidate)||crate::mod_library::disabled_base(&candidate).is_some())&&crate::mod_library::disabled_base(&candidate).unwrap_or(&candidate).eq_ignore_ascii_case(key){
       *skipped+=1;return Ok(())
      }
     }
    }
   }
  }
  match fs::symlink_metadata(current){
   Ok(_)=>{let current_meta=safe_meta(current)?;if !meta.is_dir()||!current_meta.is_dir(){*skipped+=1;return Ok(())}},
   Err(e) if e.kind()==io::ErrorKind::NotFound=>{},Err(e)=>return Err(e)
  }
 }
 if meta.is_dir(){
  match fs::symlink_metadata(dst){Ok(_)=>{if !safe_meta(dst)?.is_dir(){*skipped+=1;return Ok(())}},Err(e) if e.kind()==io::ErrorKind::NotFound=>{fs::create_dir(dst)?;},Err(e)=>return Err(e)}
  for e in fs::read_dir(src)?{let e=e?;let child=existing.map(|p|p.join(e.file_name()));merge_copy(&e.path(),&dst.join(e.file_name()),child.as_deref(),depth+1,n,bytes,skipped)?;}
 }else if meta.is_file(){
  if dst.exists(){*skipped+=1;return Ok(())}
  copy(src,dst,depth,n,bytes)?;
 }
 Ok(())
}
fn copy_root(src:&Path,stage:&Path,dest:Option<&Path>,name:&str,target:&str,n:&mut usize,bytes:&mut u64,skipped:&mut usize)->io::Result<()>{
 let path=src.join(name);
 match fs::symlink_metadata(&path){
  Ok(_)=>{let target_path=dest.map(|p|p.join(target));merge_copy(&path,&stage.join(target),target_path.as_deref(),0,n,bytes,skipped)},
  Err(e) if e.kind()==io::ErrorKind::NotFound=>Ok(()),Err(e)=>Err(e)
 }
}
fn stage_data(root:&Path,chosen:&Path,mc:&str,stage:&Path,dest:Option<&Path>)->io::Result<(usize,usize)>{
 let mut n=0;let mut bytes=0;let mut skipped=0;
 // Preserve the complete mods tree, including disabled JARs and all versions.
 copy_root(root,stage,dest,"mods","mods",&mut n,&mut bytes,&mut skipped)?;
 let sources=layers(root,chosen,mc);
 for source in &sources{
  for name in ROOTS{
   if *name=="mods"||(*name=="options.txt"&&dest.is_some_and(|p|p.join("options.txt").exists())){continue}
   // Do not merge individual files into a live/existing world.
   if *name=="saves"&&dest.is_some(){continue}
   copy_root(source,stage,dest,name,name,&mut n,&mut bytes,&mut skipped)?;
  }
  for alias in ["resource_packs","texturepacks"]{copy_root(source,stage,dest,alias,"resourcepacks",&mut n,&mut bytes,&mut skipped)?;}
  if source!=root&&!source.starts_with(root.join("mods"))&&safe_version(mc)&&safe_meta(&source.join("mods")).is_ok_and(|m|m.is_dir()){
   let target=format!("mods/{mc}");if !stage.join("mods").exists(){fs::create_dir(stage.join("mods"))?;}
   copy_root(source,stage,dest,"mods",&target,&mut n,&mut bytes,&mut skipped)?;
  }
 }
 Ok((n,skipped))
}
pub fn import(src:&Path,root:&Path)->Result<(usize,PathBuf),String>{import_for_version(src,root,"")}
pub fn import_for_version(src:&Path,root:&Path,mc:&str)->Result<(usize,PathBuf),String>{
 let run=||->io::Result<(usize,PathBuf)>{
  let game=source_root(src)?;fs::create_dir_all(root)?;safe_meta(root)?;let root=root.canonicalize()?;
  if root.starts_with(&game)||game.starts_with(&root){return Err(invalid("Foldery nie mogą się zawierać"))}
  let stamp=std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_nanos();
  let dst=root.join(format!("import-{}-{stamp}",std::process::id()));let stage=root.join(format!(".import-stage-{}-{stamp}",std::process::id()));fs::create_dir(&stage)?;
  let result=(||->io::Result<(usize,PathBuf)>{
   let(n,_)=stage_data(&game,src,mc,&stage,None)?;
   if let Some(chosen)=selected_source_group(&game,src,&stage,mc){
    let rows=crate::mod_library::scan_all(&stage).map_err(|e|invalid(&e.to_string()))?;
    crate::mod_sets::choose(&stage,&rows,mc,&chosen).map_err(|e|invalid(&e.to_string()))?;
   }
   if dst.exists(){return Err(invalid("Folder importu już istnieje"))}fs::rename(&stage,&dst)?;Ok((n,dst))
  })();
  if result.is_err(){let _=fs::remove_dir_all(&stage);}result
 };run().map_err(|e|e.to_string())
}
const OPTIONS_MAX:u64=2*1024*1024;
fn read_options(path:&Path)->io::Result<Option<String>>{
 use std::io::Read;
 match fs::symlink_metadata(path){Err(e) if e.kind()==io::ErrorKind::NotFound=>return Ok(None),Err(e)=>return Err(e),Ok(_)=>{}}
 let meta=safe_meta(path)?;if !meta.is_file()||meta.len()>OPTIONS_MAX{return Err(invalid("Za duży lub nieprawidłowy options.txt"))}
 let mut raw=String::new();fs::File::open(path)?.take(OPTIONS_MAX+1).read_to_string(&mut raw)?;
 if raw.len() as u64>OPTIONS_MAX{return Err(invalid("Za duże options.txt"))}Ok(Some(raw))
}
fn option_values(raw:&str)->std::collections::BTreeMap<String,String>{
 raw.lines().filter_map(|line|line.split_once(':')).map(|(k,v)|(k.to_owned(),v.to_owned())).collect()
}
fn pack_exists(dir:&Path,pack:&str)->bool{
 if let Some(name)=pack.strip_prefix("file/"){
  let path=Path::new(name);if path.components().count()!=1||!path.components().all(|c|matches!(c,std::path::Component::Normal(_))){return false}
  return safe_meta(&dir.join("resourcepacks").join(path)).is_ok()
 }
 true
}
fn merge_options(current:&str,source:&str,dir:&Path)->String{
 let old=option_values(current);let incoming=option_values(source);let mut changes=std::collections::BTreeMap::<String,String>::new();
 for(k,v)in &incoming{if k.starts_with("key_")&&k.len()<256&&v.len()<4096{changes.insert(k.clone(),v.clone());}}
 for key in ["resourcePacks","incompatibleResourcePacks"]{
  let Some(mut restored)=incoming.get(key).and_then(|v|serde_json::from_str::<Vec<String>>(v).ok())else{continue};
  restored.retain(|p|p.len()<4096&&pack_exists(dir,p));
  if let Some(existing)=old.get(key).and_then(|v|serde_json::from_str::<Vec<String>>(v).ok()){
   for p in existing{if !restored.contains(&p)&&pack_exists(dir,&p){restored.push(p)}}
  }
  if let Ok(value)=serde_json::to_string(&restored){changes.insert(key.to_owned(),value);}
 }
 let mut out=String::new();let mut written=std::collections::BTreeSet::new();for line in current.lines(){
  if let Some((key,_))=line.split_once(':'){
   if written.contains(key){continue}
   if let Some(value)=changes.remove(key){written.insert(key.to_owned());out.push_str(key);out.push(':');out.push_str(&value);out.push('\n');continue}
  }
  out.push_str(line);out.push('\n');
 }
 for(k,v)in changes{out.push_str(&k);out.push(':');out.push_str(&v);out.push('\n');}out
}
fn publish(stage:&Path,dest:&Path,created:&mut Vec<PathBuf>,dirs:&mut Vec<PathBuf>)->io::Result<()>{
 match fs::symlink_metadata(dest){
  Ok(_)=>{if !safe_meta(dest)?.is_dir(){return Err(invalid("Konflikt folderu podczas uzupełniania importu"))}},
  Err(e) if e.kind()==io::ErrorKind::NotFound=>{fs::create_dir(dest)?;dirs.push(dest.to_owned());},Err(e)=>return Err(e)
 }
 for entry in fs::read_dir(stage)?{
  let e=entry?;let src=e.path();let target=dest.join(e.file_name());
  let meta=safe_meta(&src)?;
  if meta.is_dir(){publish(&src,&target,created,dirs)?;}
  else if meta.is_file(){
   let mut output=fs::OpenOptions::new().write(true).create_new(true).open(&target)?;created.push(target);
   let copied=io::copy(&mut fs::File::open(&src)?,&mut output)?;
   if copied!=meta.len(){return Err(invalid("Plik zmienił się podczas uzupełniania importu"))}output.sync_all()?;
  }
 }
 Ok(())
}
fn selected_source_group(game:&Path,chosen:&Path,target:&Path,mc:&str)->Option<PathBuf>{
 let selected=chosen.canonicalize().ok()?;
 let relative=selected.strip_prefix(game.join("mods")).ok()?;
 let rows=crate::mod_library::scan_all(target).ok()?;
 crate::mod_sets::groups(target,&rows,mc).into_iter().find(|p|p.strip_prefix(target.join("mods")).is_ok_and(|r|relative.starts_with(r)))
}
fn prevent_new_conflicts(stage:&Path,dest:&Path,mc:&str)->io::Result<usize>{
 use crate::mod_library as lib;
 let existing=lib::scan_all(dest).map_err(|e|invalid(&e.to_string()))?;
 let present=crate::mod_sets::scoped_rows(dest,&existing,mc,"fabric").unwrap_or_else(|_|existing.iter().filter(|r|lib::is_root_mod(dest,r)).cloned().collect());
 let staged=lib::scan_all(stage).map_err(|e|invalid(&e.to_string()))?;
 // If the source has multiple sets, leave their files untouched and let the
 // user choose the exact set. They remain visible, not merged into root.
 let active=match crate::mod_sets::scoped_rows(stage,&staged,mc,"fabric"){Ok(r)=>r,Err(_)=>staged.iter().filter(|r|lib::is_root_mod(stage,r)).cloned().collect()};
 let mut disabled=0;
 for m in active.iter().filter(|m|m.enabled){
  let overlapping=present.iter().filter(|p|!p.ids.is_disjoint(&m.ids)).collect::<Vec<_>>();
  if overlapping.is_empty(){continue}
  let source_root=lib::is_root_mod(stage,m);
  let fingerprint=crate::mod_sets::digest(&m.path).ok();
  let same_enabled=overlapping.iter().any(|p|p.enabled&&p.ids==m.ids&&fingerprint.as_ref().is_some_and(|hash|crate::mod_sets::digest(&p.path).ok().as_ref()==Some(hash)));
  if same_enabled&&!source_root&&overlapping.iter().all(|p|p.enabled){continue}
  // Keep the new copy for inspection but never replace or enable over the user's existing mod.
  let relative=m.path.strip_prefix(stage).map_err(|_|invalid("Nieprawidłowa ścieżka kopii"))?;
  let mut chosen=None;
  for i in 0..1000{
   let name=if i==0{format!("{}.disabled",m.name)}else{format!("{}-import-{i}.jar.disabled",m.name.trim_end_matches(".jar"))};
   let candidate=m.path.with_file_name(&name);let live=dest.join(relative).with_file_name(&name);
   if !candidate.exists()&&!live.exists(){chosen=Some(candidate);break}
  }
  let disabled_path=chosen.ok_or_else(||invalid("Za dużo konfliktujących kopii moda"))?;
  fs::rename(&m.path,disabled_path)?;disabled+=1;
 }
 Ok(disabled)
}
pub fn supplement(src:&Path,dest:&Path,mc:&str)->Result<String,String>{
 use std::io::Write;
 let run=||->io::Result<String>{
  let root=source_root(src)?;if !safe_meta(dest)?.is_dir(){return Err(invalid("Nieprawidłowa instancja"))}
  let dest=dest.canonicalize()?;
  if root.starts_with(&dest)||dest.starts_with(&root){return Err(invalid("Źródło i instancja nie mogą się zawierać"))}
  // Do not change the original launcher or overwrite active mod files/configs.
  let stage=tempfile::Builder::new().prefix("venbu-import-repair-").tempdir_in(&dest)?;
  let(n,skipped)=stage_data(&root,src,mc,stage.path(),Some(&dest))?;
  let conflicts=prevent_new_conflicts(stage.path(),&dest,mc)?;
  let current=read_options(&dest.join("options.txt"))?;
  let mut incoming=None;for layer in layers(&root,src,mc){if let Some(raw)=read_options(&layer.join("options.txt"))?{incoming=Some(raw);break}}
  let mut created=Vec::new();let mut dirs=Vec::new();let mut restored=false;
  let result=(||->io::Result<()>{
   publish(stage.path(),&dest,&mut created,&mut dirs)?;
   if let(Some(old),Some(source))=(&current,&incoming){
    let merged=merge_options(old,source,&dest);
    if merged!=*old{
     if read_options(&dest.join("options.txt"))?.as_deref()!=Some(old.as_str()){return Err(invalid("options.txt zmienił się; zamknij Minecraft przed importem"))}
     let stamp=std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_nanos();
     let backup=dest.join(format!("venbu-options-import-{stamp}.bak"));
     let mut bak=fs::OpenOptions::new().write(true).create_new(true).open(backup)?;bak.write_all(old.as_bytes())?;bak.sync_all()?;
     let mut tmp=tempfile::NamedTempFile::new_in(&dest)?;tmp.write_all(merged.as_bytes())?;tmp.as_file().sync_all()?;tmp.persist(dest.join("options.txt"))?;restored=true;
    }
   }
   Ok(())
  })();
  if let Err(e)=result{for p in created.into_iter().rev(){let _=fs::remove_file(p);}for p in dirs.into_iter().rev(){let _=fs::remove_dir(p);}return Err(e)}
  Ok(format!("Przygotowano {n} brakujących plików; pominięto {skipped} istniejących lub chronionych wpisów. Konfliktujące nowe kopie modów: {conflicts} (nieaktywne). {}. Nie nadpisano modów, konfiguracji ani światów.",if restored{"Przywrócono bindy i listę paczek; zapisano kopię options.txt"}else{"Zachowano istniejące ustawienia"}))
 };run().map_err(|e|e.to_string())
}
#[cfg(test)]mod tests{use super::*;#[test]fn allowlist_and_nested_game(){let root=std::env::temp_dir().join(format!("venbu-import-test-{}",std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()));let source=root.join("other");let game=source.join("minecraft");fs::create_dir_all(game.join("saves")).unwrap();fs::write(game.join("options.txt"),b"settings").unwrap();fs::write(game.join("launcher_accounts.json"),b"private").unwrap();let(n,dst)=import(&source,&root.join("imports")).unwrap();assert_eq!(n,1);assert!(dst.join("options.txt").exists());assert!(!dst.join("launcher_accounts.json").exists());fs::remove_dir_all(root).unwrap();}}

// Recover existing imports without copying or deleting them.
pub fn previous_imports(root:&Path)->Vec<PathBuf>{let mut out=Vec::new();if let Ok(entries)=fs::read_dir(root){for e in entries.flatten().take(1000){let p=e.path();if e.file_name().to_string_lossy().starts_with("import-")&&looks_like_game(&p){if let Ok(p)=p.canonicalize(){out.push(p)}}}}out.sort();out}
#[cfg(test)]mod integration_tests{use super::*;#[test]fn imported_mods_visible_and_pack_merge(){use std::io::Write;let root=std::env::temp_dir().join(format!("venbu-import-mods-{}",std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()));let source=root.join("other");fs::create_dir_all(source.join("mods")).unwrap();let jar=|p:&Path,id:&str|{let mut z=zip::ZipWriter::new(fs::File::create(p).unwrap());z.start_file("fabric.mod.json",zip::write::SimpleFileOptions::default()).unwrap();z.write_all(&serde_json::to_vec(&serde_json::json!({"id":id,"version":"1"})).unwrap()).unwrap();z.finish().unwrap();};jar(&source.join("mods/imported.jar"),"imported");let (_,dst)=import(&source.join("mods"),&root.join("imports")).unwrap();assert_eq!(crate::mod_library::scan(&dst).unwrap().len(),1);assert_eq!(previous_imports(&root.join("imports")),vec![dst.clone()]);let stage=root.join("stage");fs::create_dir(&stage).unwrap();jar(&stage.join("fps.jar"),"fps");crate::mod_library::install_new(&stage,&dst.join("mods"),&[stage.join("fps.jar")]).unwrap();let rows=crate::mod_library::scan(&dst).unwrap();assert_eq!(rows.len(),2);assert!(rows.iter().all(|r|r.enabled));fs::remove_dir_all(root).unwrap();}}

#[cfg(test)]mod polish_tests{use super::*;#[test]fn incomplete_staging_is_not_discovered(){let d=tempfile::tempdir().unwrap();let stage=d.path().join(".import-stage-test");fs::create_dir_all(stage.join("mods")).unwrap();fs::write(stage.join("mods/a.jar"),b"partial").unwrap();assert!(previous_imports(d.path()).is_empty());let complete=d.path().join("import-complete");fs::rename(stage,&complete).unwrap();assert_eq!(previous_imports(d.path()),vec![complete.canonicalize().unwrap()]);}#[test]fn deep_mod_folder_and_session_lock(){let root=std::env::temp_dir().join(format!("venbu-polish-import-{}",std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()));let game=root.join("game");let chosen=game.join("mods/a/b/c/d/e/f");fs::create_dir_all(&chosen).unwrap();fs::create_dir_all(game.join("saves/world")).unwrap();fs::write(chosen.join("a.jar"),b"mod").unwrap();fs::write(game.join("mods/other.jar"),b"other").unwrap();fs::write(game.join("saves/world/session.lock"),b"lock").unwrap();let (_,dst)=import(&chosen,&root.join("imports")).unwrap();assert!(dst.join("mods/a/b/c/d/e/f/a.jar").is_file());assert!(dst.join("mods/other.jar").exists());assert!(!dst.join("mods/a.jar").exists());assert!(!dst.join("saves/world/session.lock").exists());fs::remove_dir_all(root).unwrap();}}

#[cfg(test)]mod repair_tests{
 use super::*;
 #[test]fn preserves_tree_and_recovers_assets_and_bindings(){
  let d=tempfile::tempdir().unwrap();let game=d.path().join("original");let dest=d.path().join("dest");
  fs::create_dir_all(game.join("mods/1.21.4/extra")).unwrap();fs::create_dir_all(game.join("mods/1.21.1")).unwrap();
  fs::create_dir_all(game.join("resource_packs")).unwrap();fs::create_dir_all(game.join("config")).unwrap();fs::create_dir_all(dest.join("config")).unwrap();
  fs::write(game.join("mods/1.21.4/extra/perspective.jar"),b"mod").unwrap();fs::write(game.join("mods/1.21.1/other.jar"),b"other").unwrap();
  fs::write(game.join("resource_packs/pack.zip"),b"pack").unwrap();fs::write(game.join("config/perspective.json"),b"source").unwrap();fs::write(dest.join("config/perspective.json"),b"current").unwrap();
  fs::write(game.join("options.txt"),"key_perspective:key.keyboard.v\nresourcePacks:[\"vanilla\",\"file/pack.zip\"]\nmaxFps:60\n").unwrap();
  fs::write(dest.join("options.txt"),"key_perspective:key.keyboard.p\nmaxFps:180\nresourcePacks:[\"vanilla\"]\n").unwrap();
  supplement(&game.join("mods/1.21.4/extra"),&dest,"1.21.4").unwrap();
  assert!(dest.join("mods/1.21.4/extra/perspective.jar").is_file());assert!(dest.join("mods/1.21.1/other.jar").is_file());assert!(dest.join("resourcepacks/pack.zip").is_file());
  assert_eq!(fs::read(dest.join("config/perspective.json")).unwrap(),b"current");
  let raw=fs::read_to_string(dest.join("options.txt")).unwrap();assert!(raw.contains("key_perspective:key.keyboard.v"));assert!(raw.contains("file/pack.zip"));assert!(raw.contains("maxFps:180"));
  assert!(fs::read_dir(&dest).unwrap().flatten().any(|e|e.file_name().to_string_lossy().starts_with("venbu-options-import-")));
  assert!(game.join("mods/1.21.4/extra/perspective.jar").exists());
 }
}

#[cfg(test)]mod safety_tests{
 use super::*;
 #[test]fn disabled_and_existing_data_are_preserved(){
  let d=tempfile::tempdir().unwrap();let game=d.path().join("original");let dest=d.path().join("dest");
  fs::create_dir_all(game.join("mods")).unwrap();fs::create_dir_all(dest.join("mods")).unwrap();
  fs::write(game.join("mods/a.jar"),b"mod").unwrap();fs::write(dest.join("mods/a.jar.disabled"),b"mod").unwrap();
  fs::create_dir_all(game.join("resourcepacks")).unwrap();fs::create_dir_all(dest.join("resourcepacks")).unwrap();
  fs::write(game.join("resourcepacks/pack.zip"),b"original").unwrap();fs::write(dest.join("resourcepacks/pack.zip"),b"current").unwrap();
  supplement(&game,&dest,"1.21.4").unwrap();assert!(!dest.join("mods/a.jar").exists());
  assert_eq!(fs::read(dest.join("mods/a.jar.disabled")).unwrap(),b"mod");
  assert_eq!(fs::read(dest.join("resourcepacks/pack.zip")).unwrap(),b"current");
 }
 #[test]fn version_specific_assets_are_recovered(){
  let d=tempfile::tempdir().unwrap();let game=d.path().join("game");let version=game.join("versions/1.21.4/.minecraft");
  fs::create_dir_all(game.join("mods")).unwrap();fs::create_dir_all(version.join("resourcepacks")).unwrap();fs::create_dir_all(version.join("mods")).unwrap();
  fs::write(version.join("resourcepacks/p.zip"),b"pack").unwrap();fs::write(version.join("mods/p.jar"),b"mod").unwrap();fs::write(version.join("options.txt"),b"maxFps:180").unwrap();
  let(_,dst)=import_for_version(&game,&d.path().join("imports"),"1.21.4").unwrap();
  assert!(dst.join("resourcepacks/p.zip").is_file());assert!(dst.join("mods/1.21.4/p.jar").is_file());
  assert_eq!(fs::read(dst.join("options.txt")).unwrap(),b"maxFps:180");
 }
}

#[cfg(test)]mod conflict_repair_tests{
 use super::*;use std::io::Write;
 fn jar(p:&Path,id:&str,version:&str){fs::create_dir_all(p.parent().unwrap()).unwrap();let mut z=zip::ZipWriter::new(fs::File::create(p).unwrap());z.start_file("fabric.mod.json",zip::write::SimpleFileOptions::default()).unwrap();z.write_all(&serde_json::to_vec(&serde_json::json!({"id":id,"version":version})).unwrap()).unwrap();z.finish().unwrap();}
 #[test]fn supplementary_duplicate_does_not_replace_working_mod(){
  let d=tempfile::tempdir().unwrap();let source=d.path().join("source");let target=d.path().join("target");
  jar(&source.join("mods/1.21.4/old.jar"),"perspective","1");jar(&target.join("mods/current.jar"),"perspective","2");
  jar(&source.join("mods/1.21.1/old.jar"),"perspective","0");
  supplement(&source,&target,"1.21.4").unwrap();
  assert!(target.join("mods/current.jar").exists());assert!(target.join("mods/1.21.4/old.jar.disabled").exists());
  assert!(target.join("mods/1.21.1/old.jar").exists());
  assert_eq!(crate::mod_sets::effective(&target,"1.21.4","fabric").unwrap().iter().filter(|m|m.enabled).count(),1);
 }
}
