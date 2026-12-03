use std::{fs,io,path::{Path,PathBuf}};
const ROOTS:&[&str]=&["saves","mods","config","resourcepacks","shaderpacks","screenshots","options.txt","optionsof.txt","servers.dat","optionsshaders.txt","defaultconfigs"];
const MAX_BYTES:u64=128*1024*1024*1024;
const MAX_FILES:usize=500_000;
fn invalid(s:&str)->io::Error{io::Error::new(io::ErrorKind::InvalidInput,s)}
fn excluded(name:&str)->bool{
 let n=name.to_ascii_lowercase();
 ["token","account","credential","session","password","secret"].iter().any(|x|n.contains(x))||
 matches!(n.as_str(),"logs"|"crash-reports"|"webcache"|".git"|".env"|"launcher_profiles.json"|"launcher_settings.json"|"usercache.json"|"session.lock"|"launcher_log.txt"|"launcher_msa_credentials.bin"|"authlib-injector"|"venbu-core-managed"|"venbu-import-report.txt")||
 [".exe",".dll",".bat",".cmd",".ps1",".lnk",".vbs",".scr",".msi",".com",".sys",".reg",".sh",".py",".jar.sig"].iter().any(|x|n.ends_with(x))
}
fn safe_meta(p:&Path)->io::Result<fs::Metadata>{
 let m=fs::symlink_metadata(p)?;
 if m.file_type().is_symlink(){return Err(invalid("Dowiązanie symboliczne"))}
 #[cfg(windows)]{use std::os::windows::fs::MetadataExt;if m.file_attributes()&0x400!=0{return Err(invalid("Reparse point"))}}
 Ok(m)
}
fn looks_like_game(p:&Path)->bool{
 safe_meta(p).is_ok_and(|m|m.is_dir())&&ROOTS.iter().any(|n|safe_meta(&p.join(n)).is_ok())
}
fn game_root(src:&Path)->io::Result<PathBuf>{
 if !safe_meta(src)?.is_dir(){return Err(invalid("Wybierz folder gry"))}
 if src.file_name().is_some_and(|n|n.to_string_lossy().eq_ignore_ascii_case("mods")){if let Some(parent)=src.parent(){if looks_like_game(parent){return parent.canonicalize()}}}
 if looks_like_game(src){return src.canonicalize()}
 let candidates=[".minecraft","minecraft","game","instance","legacy-profile","legacy-profile/minecraft"].into_iter().map(|n|src.join(n)).filter(|p|looks_like_game(p)).collect::<Vec<_>>();
 match candidates.as_slice(){[p]=>p.canonicalize(),[]=>Err(invalid("Nie znaleziono danych gry. Wybierz folder zawierający saves, mods lub options.txt.")),_=>Err(invalid("Znaleziono kilka instancji. Wybierz konkretny folder gry."))}
}
fn copy(src:&Path,dst:&Path,depth:u8,files:&mut usize,bytes:&mut u64,skipped:&mut Vec<String>)->io::Result<()>{
 if excluded(&src.file_name().unwrap_or_default().to_string_lossy()){if skipped.len()<1000{skipped.push(src.file_name().unwrap_or_default().to_string_lossy().into_owned());}return Ok(())}
 if depth>64{return Err(invalid("Za głęboka struktura plików"))}
 let m=safe_meta(src)?;
 if m.is_dir(){fs::create_dir(dst)?;for e in fs::read_dir(src)?{let e=e?;copy(&e.path(),&dst.join(e.file_name()),depth+1,files,bytes,skipped)?;}}
 else if m.is_file(){
 if *files>=MAX_FILES||m.len()>MAX_BYTES.saturating_sub(*bytes){return Err(invalid("Przekroczono limit importu (128 GiB / 500 000 plików)"))}
 let mut input=fs::File::open(src)?;let mut output=fs::OpenOptions::new().write(true).create_new(true).open(dst)?;
 let limit=MAX_BYTES.saturating_sub(*bytes).min(m.len());let n=io::copy(&mut std::io::Read::take(&mut input,limit+1),&mut output)?;
 if n!=m.len()||n>limit||safe_meta(src)?.modified().ok()!=m.modified().ok(){return Err(invalid("Plik zmienił się podczas importu"))}
 *files+=1;*bytes+=n;
 }else{return Err(invalid("Nieobsługiwany typ pliku"))}Ok(())
}
// Minecraft recognizes only top-level ZIP packs or folders containing pack.mcmeta.
// Import an explicitly selected version's nested packs without overwriting existing
// names, activating incompatible versions, or following junctions.
fn pack_entry(p:&Path)->bool{
 let Ok(meta)=safe_meta(p)else{return false};
 if meta.is_dir(){return safe_meta(&p.join("pack.mcmeta")).is_ok_and(|m|m.is_file())}
 if !meta.is_file()||!p.extension().is_some_and(|x|x.to_string_lossy().eq_ignore_ascii_case("zip")){return false}
 let Ok(file)=fs::File::open(p)else{return false};let Ok(mut zip)=zip::ZipArchive::new(file)else{return false};
 let valid=zip.by_name("pack.mcmeta").is_ok_and(|e|e.is_file()&&e.size()<=1024*1024);valid
}
fn add_packs(source:&Path,dest:&Path,files:&mut usize,bytes:&mut u64,skipped:&mut Vec<String>)->io::Result<usize>{
 if !safe_meta(source)?.is_dir(){return Err(invalid("Wybierz folder paczek zasobów"))}
 fs::create_dir_all(dest)?;if !safe_meta(dest)?.is_dir(){return Err(invalid("Nieprawidłowy folder resourcepacks"))}
 let mut count=0;
 for entry in fs::read_dir(source)?{let entry=entry?;let path=entry.path();if !pack_entry(&path){continue}
  let name=entry.file_name();if excluded(&name.to_string_lossy()){continue}
  let target=dest.join(&name);
  match fs::symlink_metadata(&target){Ok(_)=>continue,Err(e) if e.kind()==io::ErrorKind::NotFound=>{},Err(e)=>return Err(e)}
  // A temporary sibling prevents a failed copy from leaving half a pack visible.
  let stage=tempfile::Builder::new().prefix(".venbu-pack-").tempdir_in(dest)?;
  let candidate=stage.path().join(&name);copy(&path,&candidate,0,files,bytes,skipped)?;
  if !pack_entry(&candidate){return Err(invalid("Niepełna paczka zasobów"))}
  if fs::symlink_metadata(&target).is_ok(){continue}
  fs::rename(candidate,target)?;count+=1;
 }Ok(count)
}
fn selected_pack_sources(game:&Path,selected:&Path)->Vec<PathBuf>{
 let Ok(relative)=selected.strip_prefix(game.join("mods"))else{return vec![]};
 let Some(std::path::Component::Normal(folder))=relative.components().next()else{return vec![]};
 let name=folder.to_string_lossy();let mc=name.split_whitespace().next().unwrap_or("");
 let mut names=vec![folder.to_os_string()];
 if mc!=name&&mc.split('.').count()>=2&&mc.bytes().all(|b|b.is_ascii_digit()||b==b'.'){names.push(mc.into());}
 let mut out=Vec::new();
 for name in names{for path in [game.join("resourcepacks").join(&name),game.join("versions").join(&name).join("resourcepacks")]{
  if path.ancestors().take_while(|p|*p!=game).all(|p|safe_meta(p).is_ok_and(|m|m.is_dir()))&&!out.contains(&path){out.push(path);}
 }}
 out
}
pub fn repair_packs(source:&Path,game:&Path)->Result<String,String>{
 let run=||->io::Result<String>{
  if !safe_meta(source)?.is_dir()||!safe_meta(game)?.is_dir(){return Err(invalid("Wybierz folder źródłowy i prawidłową instancję"))}
  let source=source.canonicalize()?;let game=game.canonicalize()?;
  let nested=source.join("resourcepacks");let source=if safe_meta(&nested).is_ok_and(|m|m.is_dir()){nested}else{source};
  let dest=game.join("resourcepacks");
  if dest.exists()&&source==dest.canonicalize()?{return Err(invalid("Wybierz paczki z poprzedniego launchera, nie z obecnej instancji"))}
  let(mut files,mut bytes,mut skipped)=(0,0,Vec::new());let count=add_packs(&source,&dest,&mut files,&mut bytes,&mut skipped)?;
  Ok(format!("Zaimportowano {count} nowych paczek zasobów. Istniejące pliki i ustawienia pozostawiono bez zmian. Wybierz paczki w Minecraft."))
 };run().map_err(|e|e.to_string())
}
pub fn import(src:&Path,root:&Path)->Result<(usize,PathBuf),String>{
 let run=||->io::Result<(usize,PathBuf)>{
 // A selected version-specific subfolder under mods is also a valid import source.
 let chosen=if safe_meta(src).is_ok_and(|m|m.is_dir()){
  let mut selected=None;
  for ancestor in src.ancestors().skip(1).take(40){
   if !safe_meta(ancestor).is_ok_and(|m|m.is_dir()){return Err(invalid("Nieprawidłowy folder nadrzędny importu"))}
   if ancestor.file_name().is_some_and(|n|n.to_string_lossy().eq_ignore_ascii_case("mods")){
    if let Some(parent)=ancestor.parent(){if looks_like_game(parent){selected=Some((parent.canonicalize()?,src.canonicalize()?));}}break;
   }
  }selected
 }else{None};
 let src=if let Some((game,_))=&chosen{game.clone()}else{game_root(src)?};fs::create_dir_all(root)?;safe_meta(root)?;let root=root.canonicalize()?;
 if root.starts_with(&src)||src.starts_with(&root){return Err(invalid("Foldery nie mogą się zawierać"))}
 let stamp=std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_nanos();let dst=root.join(format!("import-{}-{stamp}",std::process::id()));let stage=root.join(format!(".import-stage-{}-{stamp}",std::process::id()));fs::create_dir(&stage)?;
 let result=(||->io::Result<(usize,PathBuf)>{let mut n=0;let mut bytes=0;let mut skipped=Vec::new();
 for entry in fs::read_dir(&src)?{
  let entry=entry?;let name=entry.file_name();let lower=name.to_string_lossy().to_ascii_lowercase();
  if excluded(&lower)||matches!(lower.as_str(),"assets"|"libraries"|"natives"|"runtime"|"java"|"jre"|"cache"|"webcache2"|"launcher"|"installers"|"venbu-game.log"|"venbu-game.previous.log"){
   skipped.push(name.to_string_lossy().into_owned());continue;
  }
  let p=if lower=="mods"{chosen.as_ref().map(|(_,p)|p.clone()).unwrap_or_else(||entry.path())}else{entry.path()};
  copy(&p,&stage.join(&name),0,&mut n,&mut bytes,&mut skipped)?;
 }
 // Preserve original version-set tree when importing a selected nested mod folder,
 // without making other incompatible sets active.
 if chosen.is_some(){
  copy(&src.join("mods"),&stage.join("venbu-imported-mod-sets"),0,&mut n,&mut bytes,&mut skipped)?;
 }
 // Merge only the selected version's nested packs into the directory Minecraft reads.
 let mut extra_packs=0;
 if let Some((game,selected))=&chosen{for source in selected_pack_sources(game,selected){extra_packs+=add_packs(&source,&stage.join("resourcepacks"),&mut n,&mut bytes,&mut skipped)?;}}
 // Keep the report out of the game config, and preserve the original source.
 let report=format!("Imported files: {n}\\nVersion-specific resource packs: {extra_packs}\\nBytes: {bytes}\\nExcluded entries (first 1000, filenames): {}\\nNested exclusions: credentials, executable files, logs and session locks.\\nRuntime libraries/assets are recreated by Venbu.\\n",skipped.join(", "));
 fs::write(stage.join("venbu-import-report.txt"),report.replace("\\n","\n"))?;
 if dst.exists(){return Err(invalid("Folder importu już istnieje"))}fs::rename(&stage,&dst)?;Ok((n,dst.clone()))})();
 if result.is_err(){let _=fs::remove_dir_all(&stage);}result
 };run().map_err(|e|e.to_string())
}
#[cfg(test)]mod tests{use super::*;#[test]fn allowlist_and_nested_game(){let root=std::env::temp_dir().join(format!("venbu-import-test-{}",std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()));let source=root.join("other");let game=source.join("minecraft");fs::create_dir_all(game.join("saves")).unwrap();fs::write(game.join("options.txt"),b"settings").unwrap();fs::write(game.join("launcher_accounts.json"),b"private").unwrap();let(n,dst)=import(&source,&root.join("imports")).unwrap();assert_eq!(n,1);assert!(dst.join("options.txt").exists());assert!(!dst.join("launcher_accounts.json").exists());fs::remove_dir_all(root).unwrap();}}

// Recover existing imports without copying or deleting them.
pub fn previous_imports(root:&Path)->Vec<PathBuf>{let mut out=Vec::new();if let Ok(entries)=fs::read_dir(root){for e in entries.flatten().take(1000){let p=e.path();if e.file_name().to_string_lossy().starts_with("import-")&&looks_like_game(&p){if let Ok(p)=p.canonicalize(){out.push(p)}}}}out.sort();out}
#[cfg(test)]mod integration_tests{use super::*;#[test]fn imported_mods_visible_and_pack_merge(){use std::io::Write;let root=std::env::temp_dir().join(format!("venbu-import-mods-{}",std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()));let source=root.join("other");fs::create_dir_all(source.join("mods")).unwrap();let jar=|p:&Path,id:&str|{let mut z=zip::ZipWriter::new(fs::File::create(p).unwrap());z.start_file("fabric.mod.json",zip::write::SimpleFileOptions::default()).unwrap();z.write_all(&serde_json::to_vec(&serde_json::json!({"id":id,"version":"1"})).unwrap()).unwrap();z.finish().unwrap();};jar(&source.join("mods/imported.jar"),"imported");let (_,dst)=import(&source.join("mods"),&root.join("imports")).unwrap();assert_eq!(crate::mod_library::scan(&dst).unwrap().len(),1);assert_eq!(previous_imports(&root.join("imports")),vec![dst.clone()]);let stage=root.join("stage");fs::create_dir(&stage).unwrap();jar(&stage.join("fps.jar"),"fps");crate::mod_library::install_new(&stage,&dst.join("mods"),&[stage.join("fps.jar")]).unwrap();let rows=crate::mod_library::scan(&dst).unwrap();assert_eq!(rows.len(),2);assert!(rows.iter().all(|r|r.enabled));fs::remove_dir_all(root).unwrap();}}

#[cfg(test)]mod polish_tests{use super::*;#[test]fn incomplete_staging_is_not_discovered(){let d=tempfile::tempdir().unwrap();let stage=d.path().join(".import-stage-test");fs::create_dir_all(stage.join("mods")).unwrap();fs::write(stage.join("mods/a.jar"),b"partial").unwrap();assert!(previous_imports(d.path()).is_empty());let complete=d.path().join("import-complete");fs::rename(stage,&complete).unwrap();assert_eq!(previous_imports(d.path()),vec![complete.canonicalize().unwrap()]);}#[test]fn deep_mod_folder_and_session_lock(){let root=std::env::temp_dir().join(format!("venbu-polish-import-{}",std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()));let game=root.join("game");let chosen=game.join("mods/a/b/c/d/e/f");fs::create_dir_all(&chosen).unwrap();fs::create_dir_all(game.join("saves/world")).unwrap();fs::write(chosen.join("a.jar"),b"mod").unwrap();fs::write(game.join("mods/other.jar"),b"other").unwrap();fs::write(game.join("saves/world/session.lock"),b"lock").unwrap();let (_,dst)=import(&chosen,&root.join("imports")).unwrap();assert!(dst.join("mods/a.jar").is_file());assert!(!dst.join("mods/other.jar").exists());assert!(!dst.join("saves/world/session.lock").exists());fs::remove_dir_all(root).unwrap();}}

#[cfg(test)]mod full_import_tests{use super::*;
 #[test]fn settings_packs_unknown_game_data_and_versions(){
  let d=tempfile::tempdir().unwrap();let game=d.path().join("game");
  for sub in ["mods/1.21.4/deep","resourcepacks/folder/assets","shaderpacks","config/custom","versions/1.21.4","journeymap/data","replay_recordings","libraries","saves/world"]{fs::create_dir_all(game.join(sub)).unwrap();}
  let values=[("options.txt","fov:0.6\nkey_key.jump:key.keyboard.space\nresourcePacks:[\"file/test.zip\"]\n"),("optionsof.txt","ofFogType:1"),("optionsshaders.txt","shaderPack:test.zip"),("resourcepacks/test.zip","pack"),("resourcepacks/folder/assets/test.png","texture"),("shaderpacks/test.zip","shader"),("config/custom/value.json","{}"),("versions/1.21.4/1.21.4.json","{}"),("mods/1.21.4/deep/mod.jar","mod"),("journeymap/data/map","map"),("replay_recordings/demo.mcpr","replay"),("servers.dat","server")];
  for (p,s) in values{fs::write(game.join(p),s).unwrap();}
  fs::write(game.join("launcher_accounts.json"),"secret").unwrap();fs::write(game.join("libraries/cache.jar"),"cache").unwrap();fs::write(game.join("saves/world/session.lock"),"lock").unwrap();
  let (_,dst)=import(&game,&d.path().join("imports")).unwrap();
  for (p,s) in values{assert_eq!(fs::read(dst.join(p)).unwrap(),s.as_bytes(),"{p}");}
  assert!(!dst.join("launcher_accounts.json").exists());assert!(!dst.join("libraries").exists());assert!(!dst.join("saves/world/session.lock").exists());assert!(dst.join("venbu-import-report.txt").exists());
 }
}

#[cfg(test)]mod resource_pack_tests{
 use super::*;
 fn pack(p:&Path,content:&str){fs::create_dir_all(p).unwrap();fs::write(p.join("pack.mcmeta"),content).unwrap();}
 #[test]fn selected_version_packs_become_visible_without_copying_other_versions(){
  let d=tempfile::tempdir().unwrap();let game=d.path().join("game");let selected=game.join("mods/1.21.4 sodium");
  fs::create_dir_all(&selected).unwrap();fs::write(selected.join("test.jar"),b"mod").unwrap();
  pack(&game.join("resourcepacks/1.21.4/PackA"),"a");
  pack(&game.join("versions/1.21.4/resourcepacks/PackB"),"b");
  pack(&game.join("resourcepacks/1.21.3/Wrong"),"wrong");
  fs::write(game.join("options.txt"),b"resourcePacks:[\"file/PackA\"]\n").unwrap();
  let(_,dst)=import(&selected,&d.path().join("imports")).unwrap();
  assert!(dst.join("resourcepacks/PackA/pack.mcmeta").is_file());assert!(dst.join("resourcepacks/PackB/pack.mcmeta").is_file());assert!(!dst.join("resourcepacks/Wrong").exists());assert_eq!(fs::read(dst.join("options.txt")).unwrap(),b"resourcePacks:[\"file/PackA\"]\n");
 }
 #[test]fn repair_does_not_replace_packs_or_options(){
  let d=tempfile::tempdir().unwrap();let source=d.path().join("source");let game=d.path().join("game");
  pack(&source.join("resourcepacks/Existing"),"new");pack(&source.join("resourcepacks/Missing"),"missing");pack(&game.join("resourcepacks/Existing"),"old");
  fs::write(game.join("options.txt"),b"keep").unwrap();assert!(repair_packs(&source,&game).unwrap().contains("1 nowych"));assert_eq!(fs::read(game.join("resourcepacks/Existing/pack.mcmeta")).unwrap(),b"old");assert_eq!(fs::read(game.join("options.txt")).unwrap(),b"keep");assert!(game.join("resourcepacks/Missing/pack.mcmeta").is_file());
 }
}
