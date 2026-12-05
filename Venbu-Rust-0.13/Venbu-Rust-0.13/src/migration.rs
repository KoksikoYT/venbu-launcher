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
fn context(error:io::Error,operation:&str,path:&Path)->io::Error{
 io::Error::new(error.kind(),format!("{operation}: {}: {error}",path.display()))
}
fn discover_game_roots(src:&Path,mc:&str)->io::Result<Vec<PathBuf>>{
 let mut found=Vec::new();let mut queue=vec![(src.to_owned(),0usize)];let mut visited=0;
 while let Some((p,depth))=queue.pop(){
  if depth>4||!safe_meta(&p).is_ok_and(|m|m.is_dir()){continue}
  if looks_like_game(&p){found.push(p);continue}
  for entry in fs::read_dir(&p).map_err(|e|context(e,"Odczyt folderu launchera",&p))?{
   let e=entry?;visited+=1;if visited>4096{return Err(invalid("Za dużo katalogów; wybierz konkretny folder gry"))}
   let name=e.file_name();let n=name.to_string_lossy().to_ascii_lowercase();
   if excluded(&n)||matches!(n.as_str(),"assets"|"libraries"|"natives"|"runtime"|"java"|"jre"|"cache"|"logs"|"saves"|"mods"|"config"|"resourcepacks"|"shaderpacks"|"screenshots"){continue}
   if version_folder(&n).is_some_and(|v|v!=mc){continue}
   if safe_meta(&e.path()).is_ok_and(|m|m.is_dir()){queue.push((e.path(),depth+1));}
  }
 }
 found.sort();found.dedup();Ok(found)
}
fn game_root(src:&Path,mc:&str)->io::Result<PathBuf>{
 if !safe_meta(src)?.is_dir(){return Err(invalid("Wybierz folder gry"))}
 if src.file_name().is_some_and(|n|n.to_string_lossy().eq_ignore_ascii_case("mods")){if let Some(parent)=src.parent(){if looks_like_game(parent){return parent.canonicalize()}}}
 if looks_like_game(src){return src.canonicalize()}
 let candidates=[".minecraft","minecraft","game","instance","legacy-profile","legacy-profile/minecraft"].into_iter().map(|n|src.join(n)).filter(|p|looks_like_game(p)).collect::<Vec<_>>();
 let mut candidates=candidates;
 if candidates.is_empty(){candidates=discover_game_roots(src,mc)?;}
 if candidates.len()>1{
  let matching=candidates.iter().filter(|p|p.strip_prefix(src).ok().is_some_and(|r|r.components().any(|c|c.as_os_str().to_str().and_then(version_folder)==Some(mc)))).cloned().collect::<Vec<_>>();
  if matching.len()==1{candidates=matching;}
 }
 match candidates.as_slice(){[p]=>p.canonicalize(),[]=>Err(invalid("Nie znaleziono danych gry. Wybierz folder otwierany przez Minecraft w Opcje > Paczki zasobów, następnie cofnij się o jeden poziom.")),_=>Err(invalid(&format!("Znaleziono kilka instancji; wybierz konkretny folder gry: {}",candidates.iter().take(6).map(|p|p.display().to_string()).collect::<Vec<_>>().join("; "))))}
}
fn copy(src:&Path,dst:&Path,depth:u8,files:&mut usize,bytes:&mut u64,skipped:&mut Vec<String>)->io::Result<()>{
 if excluded(&src.file_name().unwrap_or_default().to_string_lossy()){if skipped.len()<1000{skipped.push(src.file_name().unwrap_or_default().to_string_lossy().into_owned());}return Ok(())}
 if depth>64{return Err(invalid("Za głęboka struktura plików"))}
 let m=match safe_meta(src){Ok(m)=>m,Err(e) if e.kind()==io::ErrorKind::InvalidInput=>{if skipped.len()<1000{skipped.push(format!("Pominięto dowiązanie: {}",src.file_name().unwrap_or_default().to_string_lossy()));}return Ok(())},Err(e)=>return Err(context(e,"Odczyt metadanych",src))};
 if m.is_dir(){fs::create_dir(dst).map_err(|e|context(e,"Tworzenie folderu",dst))?;for e in fs::read_dir(src).map_err(|e|context(e,"Odczyt folderu",src))?{let e=e?;copy(&e.path(),&dst.join(e.file_name()),depth+1,files,bytes,skipped)?;}}
 else if m.is_file(){
 if *files>=MAX_FILES||m.len()>MAX_BYTES.saturating_sub(*bytes){return Err(invalid("Przekroczono limit importu (128 GiB / 500 000 plików)"))}
 let mut input=fs::File::open(src).map_err(|e|context(e,"Otwieranie pliku źródłowego",src))?;let mut output=fs::OpenOptions::new().write(true).create_new(true).open(dst).map_err(|e|context(e,"Tworzenie pliku docelowego",dst))?;
 let limit=MAX_BYTES.saturating_sub(*bytes).min(m.len());let n=io::copy(&mut std::io::Read::take(&mut input,limit+1),&mut output).map_err(|e|context(e,"Kopiowanie pliku",src))?;
 if n!=m.len()||n>limit||safe_meta(src)?.modified().ok()!=m.modified().ok(){return Err(invalid(&format!("Plik zmienił się podczas importu: {}. Zamknij poprzedni launcher i Minecraft.",src.display())))}
 drop(output);drop(input);
 if src.extension().is_some_and(|x|matches!(x.to_str().unwrap_or("").to_ascii_lowercase().as_str(),"jar"|"zip"|"json"|"toml"|"properties"))&&!same_file(src,dst)?{return Err(invalid("Import: copied bytes do not match source"))}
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
// Match version folders without accidentally activating another version's packs.
fn version_folder(name:&str)->Option<&str>{
 let token=name.split_whitespace().next()?;
 let mut parts=token.split('.');
 let a=parts.next()?;let b=parts.next()?;
 if a!="1"||b.is_empty()||!parts.all(|p|!p.is_empty()&&p.bytes().all(|c|c.is_ascii_digit()))||!b.bytes().all(|c|c.is_ascii_digit()){return None}
 Some(token)
}
fn selected_version(game:&Path,selected:Option<&Path>,fallback:&str)->String{
 selected.and_then(|p|p.strip_prefix(game.join("mods")).ok()).and_then(|p|p.components().next()).and_then(|p|p.as_os_str().to_str()).and_then(version_folder).unwrap_or(fallback).to_owned()
}
fn safe_directory_under(root:&Path,path:&Path)->bool{
 path.starts_with(root)&&path.ancestors().take_while(|p|*p!=root).all(|p|safe_meta(p).is_ok_and(|m|m.is_dir()))
}
fn pack_sources(game:&Path,selected:Option<&Path>,mc:&str)->Vec<PathBuf>{
 let mut out=Vec::new();
 if !plain_component(mc){return out}
 for path in [game.join("resourcepacks"),game.join("resourcePacks"),game.join("texturepacks"),game.join("versions").join(mc).join("resourcepacks"),game.join("instances").join(mc).join("resourcepacks"),game.join(mc).join("resourcepacks")]{
  if !safe_directory_under(game,&path){continue}
  if let Ok(p)=path.canonicalize(){if !out.contains(&p){out.push(p)}}
 }
 if let Some(selected)=selected{if let Ok(relative)=selected.strip_prefix(game.join("mods")){if let Some(std::path::Component::Normal(folder))=relative.components().next(){for path in [game.join("versions").join(folder).join("resourcepacks"),game.join("instances").join(folder).join("resourcepacks"),selected.join("resourcepacks")]{if safe_directory_under(game,&path){if let Ok(p)=path.canonicalize(){if !out.contains(&p){out.push(p)}}}}}}}
 out
}
// Discover nested packs even when the user selected the entire launcher rather
// than a version-specific mods folder. Stop at pack roots; never traverse assets.
fn collect_pack_dirs(root:&Path,mc:&str)->io::Result<Vec<PathBuf>>{
 let mut out=Vec::new();let mut stack=vec![(root.to_owned(),0usize)];let mut visited=0usize;
 while let Some((dir,depth))=stack.pop(){
  if depth>8{continue}
  if !safe_directory_under(root,&dir){continue}
  let mut entries=fs::read_dir(&dir)?.collect::<Result<Vec<_>,_>>()?;
  entries.sort_by_key(|e|e.file_name());
  let mut has_pack=false;
  for e in entries{visited+=1;if visited>20_000{return Err(invalid("Przekroczono limit przeszukiwania paczek zasobów"))}
   let p=e.path();let Ok(meta)=safe_meta(&p)else{continue};
   let name=e.file_name();let name=name.to_string_lossy();
   if pack_entry(&p){has_pack=true;continue}
   if meta.is_dir()&&!excluded(&name)&&!version_folder(&name).is_some_and(|v|v!=mc){stack.push((p,depth+1));}
  }
  if has_pack{out.push(dir);}
 }
 out.sort_by_key(|p|p.components().count());Ok(out)
}
fn merge_pack_tree(source:&Path,dest:&Path,mc:&str,files:&mut usize,bytes:&mut u64,skipped:&mut Vec<String>)->io::Result<usize>{
 let mut count=0;for dir in collect_pack_dirs(source,mc)?{if dir==dest{continue}count+=add_packs(&dir,dest,files,bytes,skipped)?;}Ok(count)
}
fn read_options(path:&Path)->io::Result<Option<String>>{
 match safe_meta(path){Ok(m) if m.is_file()&&m.len()<=8*1024*1024=>fs::read_to_string(path).map(Some),Ok(_)=>Err(invalid("Nieprawidłowy plik options.txt")),Err(e) if e.kind()==io::ErrorKind::NotFound=>Ok(None),Err(e)=>Err(e)}
}
fn plain_component(name:&str)->bool{let p=Path::new(name);!name.contains(['/', '\\', ':'])&&p.components().count()==1&&matches!(p.components().next(),Some(std::path::Component::Normal(_)))}
fn option_value<'a>(text:&'a str,key:&str)->Option<&'a str>{text.lines().filter_map(|line|line.split_once(':')).find(|(k,_)|*k==key).map(|(_,v)|v)}
fn pack_options(source:&str,dest:&str,pack_dir:&Path)->io::Result<Option<String>>{
 let mut replacements=Vec::new();
 for key in ["resourcePacks","incompatibleResourcePacks"]{
  let Some(value)=option_value(source,key)else{continue};
  let Ok(mut names)=serde_json::from_str::<Vec<String>>(value)else{continue};
  // Keep the original order; only activate actual imported packs. A nested
  // file/relative/path reference becomes file/basename when flattened.
  for name in &mut names{if let Some(relative)=name.strip_prefix("file/"){
   let basename=relative.rsplit(['/', '\\']).next().unwrap_or("");
   if plain_component(basename)&&pack_entry(&pack_dir.join(basename)){*name=format!("file/{basename}");}
  }}
  names.retain(|name|name.strip_prefix("file/").is_none_or(|relative|{plain_component(relative)&&pack_entry(&pack_dir.join(relative))}));
  let mut seen=std::collections::HashSet::new();names.retain(|n|seen.insert(n.clone()));
  replacements.push((key,serde_json::to_string(&names).map_err(io::Error::other)?));
 }
 if replacements.is_empty(){return Ok(None)}
 let mut lines=Vec::new();let mut applied=std::collections::HashSet::new();
 for line in dest.lines(){if let Some((key,value))=replacements.iter().find(|(key,_)|line.split_once(':').is_some_and(|(k,_)|k==*key)){if applied.insert(*key){lines.push(format!("{key}:{value}"));}}else{lines.push(line.to_owned());}}
 for (key,value) in replacements{if applied.insert(key){lines.push(format!("{key}:{value}"));}}
 let updated=lines.join("\n")+"\n";
 Ok((updated!=dest).then_some(updated))
}
fn version_options(game:&Path,selected:Option<&Path>,mc:&str)->io::Result<Option<String>>{
 if !plain_component(mc){return Err(invalid("Nieprawidłowa wersja Minecraft"))}
 let mut dirs=Vec::new();
 if let Some(p)=selected{dirs.push(p.to_owned());if let Ok(relative)=p.strip_prefix(game.join("mods")){if let Some(folder)=relative.components().next(){dirs.push(game.join("mods").join(folder.as_os_str()));dirs.push(game.join("versions").join(folder.as_os_str()));}}}
 dirs.extend([game.join("versions").join(mc),game.join("instances").join(mc),game.join(mc),game.to_owned()]);
 for dir in dirs{if !safe_directory_under(game,&dir){continue}if let Some(text)=read_options(&dir.join("options.txt"))?{if option_value(&text,"resourcePacks").is_some(){return Ok(Some(text))}}}Ok(None)
}
fn write_pack_options(game:&Path,source:&str,backup:bool)->io::Result<bool>{
 let path=game.join("options.txt");
 let old=read_options(&path)?.unwrap_or_default();
 let Some(updated)=pack_options(source,&old,&game.join("resourcepacks"))?else{return Ok(false)};
 if backup&&path.exists(){let mut file=tempfile::Builder::new().prefix("venbu-options-before-packs-").suffix(".txt").tempfile_in(game)?;use std::io::Write;file.write_all(old.as_bytes())?;file.as_file().sync_all()?;file.keep().map_err(|e|e.error)?;}
 let mut tmp=tempfile::NamedTempFile::new_in(game)?;use std::io::Write;tmp.write_all(updated.as_bytes())?;tmp.as_file().sync_all()?;tmp.persist(path).map_err(|e|e.error)?;Ok(true)
}
pub fn repair_packs(source:&Path,game:&Path,mc:&str)->Result<String,String>{
 let run=||->io::Result<String>{
  if !safe_meta(source)?.is_dir()||!safe_meta(game)?.is_dir(){return Err(invalid("Wybierz folder źródłowy i prawidłową instancję"))}
  let source=source.canonicalize()?;let game=game.canonicalize()?;let dest=game.join("resourcepacks");
  if source.starts_with(&game)||game.starts_with(&source){return Err(invalid("Wybierz paczki z poprzedniego launchera, nie z obecnej instancji"))}
  let mut sources=pack_sources(&source,None,mc);
  let options_root=if source.file_name().is_some_and(|n|n.to_string_lossy().eq_ignore_ascii_case("resourcepacks")){source.parent().unwrap_or(&source).to_owned()}else{source.clone()};
  if sources.is_empty(){sources.push(source.clone());}
  let(mut files,mut bytes,mut skipped)=(0,0,Vec::new());let mut count=0;
  for dir in sources{count+=merge_pack_tree(&dir,&dest,mc,&mut files,&mut bytes,&mut skipped)?;}
  let options=version_options(&options_root,None,mc)?;
  let restored=match options{Some(text)=>write_pack_options(&game,&text,true)?,None=>false};
  Ok(format!("Zaimportowano {count} nowych paczek zasobów. {}. Istniejące pliki paczek zachowano.",if restored{"Przywrócono kolejność i aktywację paczek (kopia options.txt zachowana)"}else{"Nie zmieniono aktywacji; sprawdź listę paczek w Minecraft"}))
 };run().map_err(|e|e.to_string())
}
#[cfg(test)]pub fn import(src:&Path,root:&Path)->Result<(usize,PathBuf),String>{import_version(src,root,"1.21.4")}
pub fn import_version(src:&Path,root:&Path,mc:&str)->Result<(usize,PathBuf),String>{import_version_selected(src,root,mc,&ImportSelection::default())}
fn import_version_selected(src:&Path,root:&Path,mc:&str,selection:&ImportSelection)->Result<(usize,PathBuf),String>{
 let run=||->io::Result<(usize,PathBuf)>{
 fs::create_dir_all(root).map_err(|e|context(e,"Tworzenie katalogu importów Venbu",root))?;
 if !safe_meta(root)?.is_dir(){return Err(invalid("Nieprawidłowy katalog importów Venbu"))}
 // A selected version-specific subfolder under mods is also a valid import source.
 let chosen=if safe_meta(src).is_ok_and(|m|m.is_dir()){
  let mut selected=None;
  for ancestor in src.ancestors().skip(1).take(40){
   if !safe_meta(ancestor).is_ok_and(|m|m.is_dir()){break}
   if ancestor.file_name().is_some_and(|n|n.to_string_lossy().eq_ignore_ascii_case("mods")){
    if let Some(parent)=ancestor.parent(){if looks_like_game(parent){selected=Some((parent.canonicalize()?,src.canonicalize()?));}}break;
   }
  }selected
 }else{None};
 let src=if let Some((game,_))=&chosen{game.clone()}else{game_root(src,mc).map_err(|e|context(e,"Wybór instancji źródłowej",src))?};safe_meta(root)?;let root=root.canonicalize()?;
 if root.starts_with(&src)||src.starts_with(&root){return Err(invalid("Foldery nie mogą się zawierać"))}
 let stamp=std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_nanos();let dst=root.join(format!("import-{}-{stamp}",std::process::id()));let stage=root.join(format!(".import-stage-{}-{stamp}",std::process::id()));fs::create_dir(&stage).map_err(|e|context(e,"Tworzenie tymczasowej instancji",&stage))?;
 let result=(||->io::Result<(usize,PathBuf)>{let mut n=0;let mut bytes=0;let mut skipped=Vec::new();
 for entry in fs::read_dir(&src)?{
  let entry=entry?;let name=entry.file_name();let lower=name.to_string_lossy().to_ascii_lowercase();
  if excluded(&lower)||matches!(lower.as_str(),"assets"|"libraries"|"natives"|"runtime"|"java"|"jre"|"cache"|"webcache2"|"launcher"|"installers"|"venbu-game.log"|"venbu-game.previous.log"){
   skipped.push(name.to_string_lossy().into_owned());continue;
  }
  if !selection.includes(&lower){skipped.push(format!("Pominięto na życzenie: {}",name.to_string_lossy()));continue;}
  let p=if lower=="mods"{chosen.as_ref().map(|(_,p)|p.clone()).unwrap_or_else(||entry.path())}else{entry.path()};
  let target=stage.join(&name);let before=(n,bytes);
  if let Err(e)=copy(&p,&target,0,&mut n,&mut bytes,&mut skipped){
   // A locked optional launcher file must not discard the copied game data.
   // Core game directories and settings remain strict: report rather than silently lose them.
   if ROOTS.iter().any(|key|key.eq_ignore_ascii_case(&lower)){return Err(e)}
   if let Ok(meta)=fs::symlink_metadata(&target){if meta.is_dir(){fs::remove_dir_all(&target)?;}else{fs::remove_file(&target)?;}}
   (n,bytes)=before;skipped.push(format!("Pominięto opcjonalny wpis {}: {e}",name.to_string_lossy()));
  }
 }
 // Preserve original version-set tree when importing a selected nested mod folder,
 // without making other incompatible sets active.
 if chosen.is_some()&&selection.mods{
  copy(&src.join("mods"),&stage.join("venbu-imported-mod-sets"),0,&mut n,&mut bytes,&mut skipped)?;
 }
 // Merge only the selected version's nested packs into the directory Minecraft reads.
 let selected=chosen.as_ref().map(|(_,p)|p.as_path());let version=selected_version(&src,selected,mc);
 let mut extra_packs=0;
 if selection.packs{for source in pack_sources(&src,selected,&version){match merge_pack_tree(&source,&stage.join("resourcepacks"),&version,&mut n,&mut bytes,&mut skipped){Ok(count)=>extra_packs+=count,Err(e)=>skipped.push(format!("Nie udało się odzyskać wszystkich zagnieżdżonych paczek z {}: {e}",source.display()))}}}
 // Only normalize options when a valid pack was recovered or the source uses
 // a version-specific options file. Root-level ordinary imports stay byte exact.
 if selection.settings&&(extra_packs>0||selected.is_some()){match version_options(&src,selected,&version).and_then(|options|match options{Some(text)=>write_pack_options(&stage,&text,false),None=>Ok(false)}){Ok(_)=>{},Err(e)=>skipped.push(format!("Nie udało się odtworzyć aktywacji paczek: {e}"))}}
 apply_exclusions(&stage,selection,&mut skipped)?;
 if n==0{return Err(invalid("Nie znaleziono plików gry do skopiowania."))}
 let disabled=crate::mod_library::disable_foreign_launcher(&stage).map_err(|e|invalid(&format!("Nie udało się odłączyć moda poprzedniego launchera: {e}")))?;
 for name in disabled{skipped.push(format!("Wyłączono (zachowano plik): {name}"));}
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
  fs::write(game.join("options.txt"),b"keep").unwrap();assert!(repair_packs(&source,&game,"1.21.4").unwrap().contains("1 nowych"));assert_eq!(fs::read(game.join("resourcepacks/Existing/pack.mcmeta")).unwrap(),b"old");assert_eq!(fs::read(game.join("options.txt")).unwrap(),b"keep");assert!(game.join("resourcepacks/Missing/pack.mcmeta").is_file());
 }
}

#[cfg(test)]mod nested_pack_regression{
 use super::*;
 fn pack(p:&Path){fs::create_dir_all(p).unwrap();fs::write(p.join("pack.mcmeta"),b"{}").unwrap();}
 #[test]fn root_import_merges_nested_version_packs_and_restores_order(){
  let d=tempfile::tempdir().unwrap();let game=d.path().join("game");
  pack(&game.join("resourcepacks/1.21.4/PvP"));pack(&game.join("resourcepacks/collection/GUI"));pack(&game.join("resourcepacks/1.21.3/Other"));
  pack(&game.join("versions/1.21.4/resourcepacks/Blocks"));
  fs::write(game.join("options.txt"),b"fov:0.6\nresourcePacks:[\"vanilla\"]\n").unwrap();
  fs::write(game.join("versions/1.21.4/options.txt"),b"resourcePacks:[\"vanilla\",\"file/collection/GUI\",\"file/PvP\",\"file/Blocks\"]\nincompatibleResourcePacks:[]\n").unwrap();
  let(_,dest)=import_version(&game,&d.path().join("imports"),"1.21.4").unwrap();
  for name in ["GUI","PvP","Blocks"]{assert!(pack_entry(&dest.join("resourcepacks").join(name)));}
  assert!(!dest.join("resourcepacks/Other").exists());
  let options=fs::read_to_string(dest.join("options.txt")).unwrap();
  assert!(options.contains("fov:0.6"));assert!(options.contains("resourcePacks:[\"vanilla\",\"file/GUI\",\"file/PvP\",\"file/Blocks\"]"));
 }
 #[test]fn repair_keeps_graphics_and_backs_up_prior_options(){
  let d=tempfile::tempdir().unwrap();let src=d.path().join("source");let dst=d.path().join("dest");
  pack(&src.join("resourcepacks/1.21.4/PvP"));fs::create_dir_all(&dst).unwrap();
  fs::write(src.join("options.txt"),b"resourcePacks:[\"file/PvP\"]\n").unwrap();
  let before="fov:0.9\nresourcePacks:[\"vanilla\"]\n";fs::write(dst.join("options.txt"),before).unwrap();
  repair_packs(&src,&dst,"1.21.4").unwrap();
  assert!(pack_entry(&dst.join("resourcepacks/PvP")));
  assert!(fs::read_to_string(dst.join("options.txt")).unwrap().contains("fov:0.9\nresourcePacks:[\"file/PvP\"]"));
  assert!(fs::read_dir(&dst).unwrap().filter_map(Result::ok).any(|e|e.file_name().to_string_lossy().starts_with("venbu-options-before-packs-")&&fs::read_to_string(e.path()).unwrap()==before));
 }
}

#[cfg(test)]mod fresh_import_tests{use super::*;
 #[test]fn locate_versioned_game_under_launcher_on_fresh_install(){
  let d=tempfile::tempdir().unwrap();let src=d.path().join(".ogulniega");let game=src.join("profiles/1.21.4/client");fs::create_dir_all(game.join("mods")).unwrap();fs::write(game.join("options.txt"),b"fov:0.6").unwrap();let other=src.join("profiles/1.21.3/client");fs::create_dir_all(other.join("mods")).unwrap();fs::write(other.join("options.txt"),b"other").unwrap();
  let root=d.path().join("fresh/Venbu/imports");let(n,instance)=import_version(&src,&root,"1.21.4").unwrap();assert_eq!(n,1);assert_eq!(fs::read(instance.join("options.txt")).unwrap(),b"fov:0.6");assert!(instance.join("mods").is_dir());
 }
 #[test]fn invalid_source_creates_import_root_and_reports_reason(){
  let d=tempfile::tempdir().unwrap();let src=d.path().join("empty");fs::create_dir(&src).unwrap();let root=d.path().join("fresh/imports");let err=import_version(&src,&root,"1.21.4").unwrap_err();assert!(err.contains("Nie znaleziono danych gry"));assert!(root.is_dir());assert_eq!(fs::read_dir(root).unwrap().count(),0);
 }
}

#[derive(Debug)]
pub struct ImportOutcome{
 pub files:usize,
 pub path:PathBuf,
 pub loader:Option<&'static str>,
 pub notes:Vec<String>,
}
pub fn import_ready(source:&Path,root:&Path,mc:&str)->Result<ImportOutcome,String>{import_selected(source,root,mc,&ImportSelection::default())}
pub fn import_selected(source:&Path,root:&Path,mc:&str,selection:&ImportSelection)->Result<ImportOutcome,String>{
 let(files,path)=import_version_selected(source,root,mc,selection)?;
 let mut notes=Vec::new();
 // Use only an unambiguous version group in the new Venbu-owned copy.
 match crate::mod_sets::folders(&path){
  Ok(sets) if !sets.is_empty()=>match crate::mod_sets::auto_choice(&path,mc){
   Ok(Some(group))=>match crate::mod_sets::activate(&path,&group,root){Ok(_)=>notes.push("Aktywowano zestaw modów wybranej wersji.".to_owned()),Err(e)=>notes.push(format!("Pliki skopiowano, ale nie udało się aktywować zestawu: {e}"))},
   Ok(None)=>notes.push("Wykryto kilka zestawów lub brak zgodnej wersji. Wybierz zestaw w zakładce Mody.".to_owned()),
   Err(e)=>notes.push(format!("Weryfikacja zestawu: {e}")),
  },
  Ok(_)=>{},
  Err(e)=>notes.push(format!("Weryfikacja folderów modów: {e}")),
 }
 let loader=match crate::mod_library::scan(&path){
  Ok(rows)=>crate::mod_library::detected_loader(rows.iter().filter(|m|m.enabled)),
  Err(e)=>{notes.push(format!("Odczyt metadanych modów: {e}"));None}
 };
 // Report partial pack/optional-file recovery instead of claiming all files moved.
 if let Ok(meta)=safe_meta(&path.join("venbu-import-report.txt")){
  if meta.len()<=1024*1024{
   if let Ok(report)=fs::read_to_string(path.join("venbu-import-report.txt")){
    if report.contains("Pominięto opcjonalny wpis")||report.contains("Nie udało się odzyskać")||report.contains("Nie udało się odtworzyć"){notes.push("Część dodatkowych danych nie została odzyskana. Sprawdź venbu-import-report.txt.".to_owned());}
   }
  }
 }
 Ok(ImportOutcome{files,path,loader,notes})
}
#[cfg(test)]mod ready_import_tests{use super::*;use std::io::Write;
 #[test]fn complete_import_from_auto_discovered_launcher_activates_version(){
  let d=tempfile::tempdir().unwrap();let game=d.path().join(".ogulniega");let mods=game.join("mods/1.21.4 sodium");
  fs::create_dir_all(&mods).unwrap();fs::create_dir_all(game.join("resourcepacks/1.21.4/PvP")).unwrap();fs::create_dir_all(game.join("saves/world")).unwrap();
  let original=mods.join("example.jar");let mut jar=zip::ZipWriter::new(fs::File::create(&original).unwrap());jar.start_file("fabric.mod.json",zip::write::SimpleFileOptions::default()).unwrap();jar.write_all(br#"{"id":"example","version":"1"}"#).unwrap();jar.finish().unwrap();
  fs::write(game.join("resourcepacks/1.21.4/PvP/pack.mcmeta"),b"{}").unwrap();fs::write(game.join("saves/world/level.dat"),b"world").unwrap();fs::write(game.join("options.txt"),b"resourcePacks:[\"file/PvP\"]\n").unwrap();
  let discovered=crate::import_discovery::manual(game.clone()).unwrap();assert_eq!(discovered.candidates.len(),1);
  let result=import_ready(&discovered.candidates[0].source,&d.path().join("fresh/Venbu/imports"),"1.21.4").unwrap();
  assert_eq!(result.loader,Some("fabric"));assert!(result.path.join("mods/example.jar").is_file());assert!(result.path.join("resourcepacks/PvP/pack.mcmeta").is_file());assert!(result.path.join("saves/world/level.dat").is_file());assert!(original.is_file());assert!(result.notes.iter().any(|n|n.contains("Aktywowano")));
 }
}

// Merge a user-confirmed list into one new owned instance. All work happens in
// temporary directories beside the final destination; the source games are read only.
pub fn merge_ready(sources:&[PathBuf],root:&Path,mc:&str,preferred_loader:&str)->Result<ImportOutcome,String>{merge_selected(sources,root,mc,preferred_loader,&ImportSelection::default())}
pub fn merge_selected(sources:&[PathBuf],root:&Path,mc:&str,preferred_loader:&str,selection:&ImportSelection)->Result<ImportOutcome,String>{
 use std::collections::{BTreeMap,BTreeSet};
 use crate::mod_library as lib;
 let run=||->io::Result<ImportOutcome>{
  if sources.len()<2||sources.len()>64{return Err(invalid("Wybierz od 2 do 64 instancji."))}
  if !plain_component(mc){return Err(invalid("Nieprawidłowa wersja Minecraft"))}
  fs::create_dir_all(root)?;if !safe_meta(root)?.is_dir(){return Err(invalid("Nieprawidłowy katalog importów"))}
  let root=root.canonicalize()?;
  let mut unique=Vec::new();
  for src in sources{
   let src=game_root(src,mc)?;
   if root.starts_with(&src)||src.starts_with(&root){return Err(invalid("Folder źródłowy i importów nie mogą się zawierać"))}
   if !unique.contains(&src){unique.push(src);}
  }
  if unique.len()<2{return Err(invalid("Wykryto tylko jedną unikalną instancję."))}
  let work=tempfile::Builder::new().prefix(".merge-work-").tempdir_in(&root)?;
  let stage=work.path().join("merged");fs::create_dir(&stage)?;
  let normalized=work.path().join("sources");fs::create_dir(&normalized)?;
  let mut files=0usize;let mut bytes=0u64;let mut skipped=Vec::new();let mut report=Vec::new();
  let mut ids=BTreeSet::<String>::new();let mut names=BTreeSet::<String>::new();
  let mut active=0usize;let mut archived=0usize;let mut packs=0usize;let mut worlds=0usize;
  let mut loader:Option<&'static str>=None;let mut all_packs=Vec::<String>::new();let mut incompatible=Vec::<String>::new();
  let mut options=BTreeMap::<String,String>::new();let mut order=Vec::<String>::new();let mut option_extras=Vec::<String>::new();
  for (index,source) in unique.iter().enumerate(){
   let number=index+1;
   let imported=import_selected(source,&normalized,mc,selection).map_err(|e|invalid(&format!("Instancja {number}: {e}")))?;
   let game=imported.path;
   report.push(format!("Źródło {number}: {}",source.display()));
   report.extend(imported.notes);
   let archive=stage.join("venbu-merge-conflicts").join(format!("source-{number:02}"));
   let rows=lib::scan_all(&game).map_err(|e|invalid(&format!("Odczyt modów: {e}")))?;
   // Prefer primary instance's detected loader; otherwise adopt the first
   // unambiguous source with active mods. Mixed loaders use the chosen target.
   if loader.is_none(){
    loader=imported.loader.or_else(||{
     let candidates=rows.iter().filter(|m|m.enabled&&m.error.is_none()&&!lib::foreign_launcher(m)&&lib::version_compatibility(m,mc)!=Some(false));
     ["fabric","quilt","forge","neoforge"].into_iter().find(|l|*l==preferred_loader&&candidates.clone().any(|m|lib::supports(m,l)))
      .or_else(||["fabric","quilt","forge","neoforge"].into_iter().find(|l|candidates.clone().any(|m|lib::supports(m,l))))
    });
   }
   if selection.mods{fs::create_dir_all(stage.join("mods"))?;}
   // Root mods win over nested candidates. Retain every rejected file outside
   // the runtime mods directory rather than replacing an existing working JAR.
   let mut rows=rows;rows.sort_by_key(|m|(!lib::is_root_mod(&game,m),!m.enabled,m.path.clone()));
   for m in rows{
    let key=lib::disabled_base(&m.name).unwrap_or(&m.name).to_ascii_lowercase();
    let root_mod=lib::is_root_mod(&game,&m);
    let version_ok=if root_mod{lib::version_compatibility(&m,mc)!=Some(false)}else{lib::version_matches(&game,&m,mc)};
    let compatible=m.error.is_none()&&!lib::foreign_launcher(&m)&&!m.ids.contains("venbu_core")&&version_ok&&loader.is_some_and(|l|lib::supports(&m,l));
    let conflict=names.contains(&key)||!m.ids.is_disjoint(&ids);
    if m.enabled&&compatible&&!conflict{
     let target=stage.join("mods").join(&m.name);
     copy(&m.path,&target,0,&mut files,&mut bytes,&mut skipped)?;
     names.insert(key);ids.extend(m.ids.iter().cloned());active+=1;
    }else if !m.enabled&&compatible&&!conflict{
     // Disabled source mods remain disabled. They do not occupy active IDs.
     let target=stage.join("mods").join(&m.name);
     if !target.exists(){copy(&m.path,&target,0,&mut files,&mut bytes,&mut skipped)?;}
     else{merge_archive_file(&m.path,&archive,&game,&mut files,&mut bytes,&mut skipped)?;archived+=1;}
    }else{
     merge_archive_file(&m.path,&archive,&game,&mut files,&mut bytes,&mut skipped)?;archived+=1;
     report.push(format!("Mod poza aktywnym zestawem: {} ({})",m.name,if conflict{"duplikat nazwy/ID"}else{"wersja, modloader, metadane lub komponent launchera"}));
    }
   }
   // Treat packs/worlds as indivisible items: never merge two worlds' region
   // files or overwrite a different pack sharing a filename.
   let mut pack_map=BTreeMap::<String,String>::new();
   for category in ["resourcepacks","shaderpacks","saves"]{
    let src=game.join(category);if !safe_meta(&src).is_ok_and(|m|m.is_dir()){continue}
    let dst=stage.join(category);fs::create_dir_all(&dst)?;
    let mut entries=fs::read_dir(&src)?.collect::<Result<Vec<_>,_>>()?;entries.sort_by_key(|e|e.file_name());
    for entry in entries{
     let path=entry.path();let name=entry.file_name().to_string_lossy().into_owned();
     if excluded(&name)||!plain_component(&name){continue}
     let Ok(meta)=safe_meta(&path)else{continue};
     if category=="resourcepacks"&&!pack_entry(&path){merge_archive_file(&path,&archive,&game,&mut files,&mut bytes,&mut skipped)?;continue}
     if category=="saves"&&!meta.is_dir(){merge_archive_file(&path,&archive,&game,&mut files,&mut bytes,&mut skipped)?;continue}
     let mut target=dst.join(&name);
     if target.exists(){
      if meta.is_file()&&same_file(&path,&target)?{
       if category=="resourcepacks"{pack_map.insert(name.clone(),name.clone());}continue
      }
      target=merge_unique(&dst,&name,number)?;
      report.push(format!("Zachowano osobno {} / {} jako {}",category,name,target.file_name().unwrap_or_default().to_string_lossy()));
     }
     copy(&path,&target,0,&mut files,&mut bytes,&mut skipped)?;
     if category=="resourcepacks"&&pack_entry(&target){pack_map.insert(name,target.file_name().unwrap_or_default().to_string_lossy().into_owned());packs+=1;}
     if category=="saves"{worlds+=1;}
    }
   }
   // Union active pack references, remapping renamed conflicting packs.
   if let Some(text)=read_options(&game.join("options.txt"))?{
    for (key,output) in [("resourcePacks",&mut all_packs),("incompatibleResourcePacks",&mut incompatible)]{
     if let Some(value)=option_value(&text,key){
      if let Ok(list)=serde_json::from_str::<Vec<String>>(value){
       for name in list{
        let name=if let Some(relative)=name.strip_prefix("file/"){
         let base=relative.rsplit(['/', '\\']).next().unwrap_or("");
         match pack_map.get(base){Some(mapped)=>format!("file/{mapped}"),None=>continue}
        }else{name};
        if !output.contains(&name){output.push(name);}
       }
      }
     }
    }
    for line in text.lines(){
     if let Some((k,v))=line.split_once(':'){
      if k=="resourcePacks"||k=="incompatibleResourcePacks"{continue}
      if !options.contains_key(k){order.push(k.to_owned());options.insert(k.to_owned(),v.to_owned());}
     }else if index==0{option_extras.push(line.to_owned());}
    }
    // Preserve each original options file separately for recovery.
    merge_archive_file(&game.join("options.txt"),&archive,&game,&mut files,&mut bytes,&mut skipped)?;
   }
   // Configs and other allowlisted data: primary wins per conflicting path;
   // unique files from every instance are included, alternatives kept for review.
   for category in ROOTS.iter().copied().filter(|n|!matches!(*n,"mods"|"resourcepacks"|"shaderpacks"|"saves"|"options.txt")){
    let src=game.join(category);
    if safe_meta(&src).is_ok(){merge_tree(&src,&stage.join(category),&archive,&game,0,&mut files,&mut bytes,&mut skipped,&mut report)?;}
   }
   // Preserve original import report when available without treating it as game data.
   if let Ok(text)=fs::read_to_string(game.join("venbu-import-report.txt")){report.push(text);}
   fs::remove_dir_all(&game)?;
  }
  if !options.is_empty()||!all_packs.is_empty()||!incompatible.is_empty()||!option_extras.is_empty(){
   let mut lines=option_extras;for key in order{lines.push(format!("{key}:{}",options[&key]));}
   lines.push(format!("resourcePacks:{}",serde_json::to_string(&all_packs).map_err(io::Error::other)?));
   lines.push(format!("incompatibleResourcePacks:{}",serde_json::to_string(&incompatible).map_err(io::Error::other)?));
   fs::write(stage.join("options.txt"),lines.join("\n")+"\n")?;
  }
  if files==0{return Err(invalid("Nie znaleziono plików do scalenia"))}
  let notes=vec![format!("Połączono {} instancji. Aktywne mody: {active}, paczki zasobów: {packs}, światy: {worlds}.",unique.len()),format!("Mody wyłączone z powodu konfliktów lub zgodności: {archived}. Priorytet ustawień: pierwsza wybrana instancja. Alternatywy: venbu-merge-conflicts."),"Sprawdź zależności i zgodność modów przed uruchomieniem. Oryginały nie zostały zmienione.".to_owned()];
  report.splice(0..0,notes.iter().cloned());
  report.push(format!("Pominięte wpisy: {}",skipped.join(", ")));
  fs::write(stage.join("venbu-import-report.txt"),report.join("\n"))?;
  let stamp=std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_nanos();
  let final_path=root.join(format!("import-{}-{stamp}",std::process::id()));
  if final_path.exists(){return Err(invalid("Folder docelowy już istnieje"))}
  fs::rename(&stage,&final_path)?;
  Ok(ImportOutcome{files,path:final_path,loader,notes})
 };run().map_err(|e|e.to_string())
}
fn same_file(a:&Path,b:&Path)->io::Result<bool>{
 let ma=safe_meta(a)?;let mb=safe_meta(b)?;if !ma.is_file()||!mb.is_file()||ma.len()!=mb.len(){return Ok(false)}
 use std::io::Read;let mut a=fs::File::open(a)?;let mut b=fs::File::open(b)?;let mut x=[0u8;65536];let mut y=[0u8;65536];let mut left=ma.len();
 while left>0{let n=left.min(x.len() as u64)as usize;a.read_exact(&mut x[..n])?;b.read_exact(&mut y[..n])?;if x[..n]!=y[..n]{return Ok(false)}left-=n as u64;}
 let mut extra=[0u8;1];if a.read(&mut extra)?!=0||b.read(&mut extra)?!=0||a.metadata()?.len()!=ma.len()||b.metadata()?.len()!=mb.len(){return Ok(false)}
 Ok(true)
}
fn merge_unique(dst:&Path,name:&str,index:usize)->io::Result<PathBuf>{
 let p=Path::new(name);let stem=p.file_stem().unwrap_or_default().to_string_lossy();let ext=p.extension().map(|e|format!(".{}",e.to_string_lossy())).unwrap_or_default();
 for n in 1..=1000{let candidate=dst.join(format!("{stem}-import-{index}-{n}{ext}"));if !candidate.exists(){return Ok(candidate)}}
 Err(invalid("Za dużo konfliktów nazw"))
}
fn merge_archive_file(src:&Path,archive:&Path,game:&Path,files:&mut usize,bytes:&mut u64,skipped:&mut Vec<String>)->io::Result<()>{
 let relative=src.strip_prefix(game).map_err(|_|invalid("Nieprawidłowa ścieżka archiwum"))?;
 let mut target=archive.join(relative);
 if target.exists(){target=merge_unique(target.parent().ok_or_else(||invalid("Nieprawidłowy folder"))?,target.file_name().unwrap_or_default().to_string_lossy().as_ref(),1)?;}
 if let Some(parent)=target.parent(){fs::create_dir_all(parent)?;}
 copy(src,&target,0,files,bytes,skipped)
}
fn merge_tree(src:&Path,dst:&Path,archive:&Path,game:&Path,depth:u8,files:&mut usize,bytes:&mut u64,skipped:&mut Vec<String>,report:&mut Vec<String>)->io::Result<()>{
 if depth>64{return Err(invalid("Za głęboka struktura plików"))}
 if excluded(&src.file_name().unwrap_or_default().to_string_lossy()){return Ok(())}
 let meta=match safe_meta(src){Ok(m)=>m,Err(e) if e.kind()==io::ErrorKind::InvalidInput=>return Ok(()),Err(e)=>return Err(e)};
 match fs::symlink_metadata(dst){
  Err(e) if e.kind()==io::ErrorKind::NotFound=>{if let Some(parent)=dst.parent(){fs::create_dir_all(parent)?;}copy(src,dst,depth,files,bytes,skipped)},
  Err(e)=>Err(e),
  Ok(old) if meta.is_dir()&&old.is_dir()=>{for entry in fs::read_dir(src)?{let entry=entry?;merge_tree(&entry.path(),&dst.join(entry.file_name()),archive,game,depth+1,files,bytes,skipped,report)?;}Ok(())},
  Ok(old) if meta.is_file()&&old.is_file()&&same_file(src,dst)?=>Ok(()),
  Ok(_)=>{report.push(format!("Konflikt ustawień: {} — zachowano priorytet pierwszego źródła",src.strip_prefix(game).unwrap_or(src).display()));merge_archive_file(src,archive,game,files,bytes,skipped)}
 }
}
#[cfg(test)]mod merge_tests{
 use super::*;use std::io::Write;
 fn jar(p:&Path,id:&str){let mut z=zip::ZipWriter::new(fs::File::create(p).unwrap());z.start_file("fabric.mod.json",zip::write::SimpleFileOptions::default()).unwrap();z.write_all(&serde_json::to_vec(&serde_json::json!({"id":id,"version":"1","depends":{"minecraft":"1.21.4"}})).unwrap()).unwrap();z.finish().unwrap();}
 #[test]fn combines_packs_mods_worlds_and_settings_without_overwriting_sources(){
  let d=tempfile::tempdir().unwrap();let a=d.path().join("a");let b=d.path().join("b");
  for src in [&a,&b]{fs::create_dir_all(src.join("mods")).unwrap();fs::create_dir_all(src.join("resourcepacks/PvP")).unwrap();fs::create_dir_all(src.join("saves/world")).unwrap();fs::create_dir_all(src.join("config")).unwrap();fs::write(src.join("resourcepacks/PvP/pack.mcmeta"),b"{}").unwrap();}
  fs::write(a.join("saves/world/level.dat"),b"first").unwrap();fs::write(b.join("saves/world/level.dat"),b"second").unwrap();
  fs::write(a.join("config/shared.json"),b"first").unwrap();fs::write(b.join("config/shared.json"),b"second").unwrap();fs::write(b.join("config/extra.json"),b"extra").unwrap();
  fs::write(a.join("options.txt"),b"resourcePacks:[\"file/PvP\"]\nfov:70\n").unwrap();fs::write(b.join("options.txt"),b"resourcePacks:[\"file/PvP\"]\nfov:90\nkey_key.jump:key.keyboard.space\n").unwrap();
  jar(&a.join("mods/one.jar"),"one");jar(&b.join("mods/two.jar"),"two");jar(&b.join("mods/duplicate.jar"),"one");
  let o=merge_ready(&[a.clone(),b.clone()],&d.path().join("imports"),"1.21.4","fabric").unwrap();
  assert_eq!(o.loader,Some("fabric"));assert!(o.path.join("mods/one.jar").is_file());assert!(o.path.join("mods/two.jar").is_file());assert!(!o.path.join("mods/duplicate.jar").exists());
  assert!(o.path.join("venbu-merge-conflicts/source-02/mods/duplicate.jar").is_file());
  assert_eq!(fs::read(o.path.join("config/shared.json")).unwrap(),b"first");assert_eq!(fs::read(o.path.join("config/extra.json")).unwrap(),b"extra");
  assert!(o.path.join("saves/world-import-2-1/level.dat").is_file());
  let text=fs::read_to_string(o.path.join("options.txt")).unwrap();assert!(text.contains("fov:70"));assert!(text.contains("key_key.jump"));assert!(text.contains("file/PvP-import-2-1"));
  assert!(a.join("mods/one.jar").is_file()&&b.join("mods/duplicate.jar").is_file());
  assert_eq!(fs::read_dir(d.path().join("imports")).unwrap().count(),1);
 }
 #[test]fn merges_texture_only_profile_with_two_hundred_mods(){
  let d=tempfile::tempdir().unwrap();let textures=d.path().join("textures");let modded=d.path().join("modded");
  let mut names=Vec::new();
  for i in 0..4{let name=format!("pack-{i}");let path=textures.join("resourcepacks").join(&name);fs::create_dir_all(&path).unwrap();fs::write(path.join("pack.mcmeta"),b"{}").unwrap();names.push(format!("file/{name}"));}
  fs::write(textures.join("options.txt"),format!("resourcePacks:{}\n",serde_json::to_string(&names).unwrap())).unwrap();
  fs::create_dir_all(modded.join("mods")).unwrap();
  for i in 0..200{jar(&modded.join("mods").join(format!("mod-{i}.jar")),&format!("testmod_{i}"));}
  let out=merge_ready(&[textures.clone(),modded.clone()],&d.path().join("imports"),"1.21.4","vanilla").unwrap();
  assert_eq!(out.loader,Some("fabric"));
  assert_eq!(crate::mod_library::scan(&out.path).unwrap().iter().filter(|m|m.enabled).count(),200);
  assert_eq!(fs::read_dir(out.path.join("resourcepacks")).unwrap().count(),4);
  let options=fs::read_to_string(out.path.join("options.txt")).unwrap();
  let selected:Vec<String>=serde_json::from_str(option_value(&options,"resourcePacks").unwrap()).unwrap();assert_eq!(selected,names);
  assert_eq!(fs::read_dir(modded.join("mods")).unwrap().count(),200);
 }
 #[test]fn duplicate_sources_and_failed_source_do_not_publish_partial_merge(){
  let d=tempfile::tempdir().unwrap();let a=d.path().join("a");fs::create_dir_all(a.join("mods")).unwrap();jar(&a.join("mods/a.jar"),"a");
  let root=d.path().join("imports");assert!(merge_ready(&[a.clone(),a.clone()],&root,"1.21.4","fabric").is_err());assert!(merge_ready(&[a,d.path().join("missing")],&root,"1.21.4","fabric").is_err());assert_eq!(fs::read_dir(root).unwrap().count(),0);
 }
}

#[derive(Clone,Debug)]
pub struct ImportSelection{pub mods:bool,pub packs:bool,pub worlds:bool,pub settings:bool,pub servers:bool,pub other:bool,pub exclusions:String}
impl Default for ImportSelection{fn default()->Self{Self{mods:true,packs:true,worlds:true,settings:true,servers:true,other:true,exclusions:String::new()}}}
impl ImportSelection{
 fn includes(&self,name:&str)->bool{match name{
  "mods"|"venbu-imported-mod-sets"=>self.mods,
  "resourcepacks"|"texturepacks"|"shaderpacks"=>self.packs,
  "saves"=>self.worlds,
  "config"|"defaultconfigs"|"options.txt"|"optionsof.txt"|"optionsshaders.txt"=>self.settings,
  "servers.dat"|"servers.dat_old"=>self.servers,
  _=>self.other
 }}
 pub fn any(&self)->bool{self.mods||self.packs||self.worlds||self.settings||self.servers||self.other}
}
pub fn preview(sources:&[PathBuf],mc:&str,loader:&str,selection:&ImportSelection)->Result<String,String>{
 use std::collections::BTreeMap;
 let mut out=Vec::new();let mut ids=BTreeMap::<String,String>::new();let mut names=BTreeMap::<String,String>::new();let mut active_mods=0usize;let mut flagged_mods=0usize;
 if sources.is_empty()||sources.len()>64{return Err("Wybierz od 1 do 64 źródeł".into())}
 for (i,src) in sources.iter().enumerate(){
  let game=game_root(src,mc).map_err(|e|e.to_string())?;
  out.push(format!("Źródło {}: {}",i+1,game.display()));
  for n in ROOTS{if selection.includes(n)&&safe_meta(&game.join(n)).is_ok(){out.push(format!("  + {n}"));if matches!(*n,"resourcepacks"|"shaderpacks"|"saves"|"config"|"defaultconfigs"){if let Ok(entries)=fs::read_dir(game.join(n)){for e in entries.flatten().take(500){if out.len()>=2000{out.push("Raport ograniczony do 2000 pozycji.".into());return Ok(out.join("\n"))}out.push(format!("    + {n}/{}",e.file_name().to_string_lossy()));}}}}}
  if selection.mods{
   for m in crate::mod_library::scan_all(&game).map_err(|e|e.to_string())?{
    if !m.enabled{continue}
    active_mods+=1;
    let mut why=Vec::new();
    if m.error.is_some(){why.push("nieczytelne metadane".to_owned());}
    if crate::mod_library::foreign_launcher(&m){why.push("integracja innego launchera".into());}
    if crate::mod_library::version_compatibility(&m,mc)==Some(false){why.push(format!("wymaga innej wersji niż {mc}"));}
    if !m.loaders.is_empty()&&!crate::mod_library::supports(&m,loader){why.push(format!("niezgodny loader: {loader}"));}
    let label=format!("{}: {}",i+1,m.name);
    if let Some(old)=names.insert(m.name.to_ascii_lowercase(),label.clone()){why.push(format!("duplikat nazwy: {old}"));}
    for id in &m.ids{if let Some(old)=ids.insert(id.clone(),label.clone()){why.push(format!("duplikat ID {id}: {old}"));}}
    if !why.is_empty(){flagged_mods+=1;out.push(format!("  ! mods/{} — {}",m.name,why.join("; ")));}else{out.push(format!("  + mods/{}",m.name));}
    if out.len()>=2000{out.push("Raport ograniczony do 2000 pozycji.".into());return Ok(out.join("\n"))}
   }
  }
 }
 out.insert(0,format!("Źródła: {} · aktywne mody: {active_mods} · wymagające uwagi: {flagged_mods}",sources.len()));
 out.push("Podgląd jest odczytem metadanych. Scalanie zachowa konflikty poza aktywnym zestawem; nie potwierdza pełnej zgodności runtime.".into());Ok(out.join("\n"))
}
#[cfg(test)]mod selection_tests{use super::*;#[test]fn selected_categories_preserve_source(){
 let d=tempfile::tempdir().unwrap();let src=d.path().join("src");fs::create_dir_all(src.join("saves/world")).unwrap();fs::write(src.join("saves/world/level.dat"),b"world").unwrap();fs::write(src.join("options.txt"),b"key_key.jump:key.keyboard.space").unwrap();
 let sel=ImportSelection{worlds:false,..Default::default()};let result=import_selected(&src,&d.path().join("imports"),"1.21.4",&sel).unwrap();
 assert!(!result.path.join("saves").exists());assert!(result.path.join("options.txt").is_file());assert!(src.join("saves/world/level.dat").is_file());
}}

fn apply_exclusions(stage:&Path,selection:&ImportSelection,report:&mut Vec<String>)->io::Result<()>{
 let mut rules=std::collections::BTreeSet::new();
 for line in selection.exclusions.lines().map(str::trim).filter(|s|!s.is_empty()){
  let (category,name)=line.split_once('/').ok_or_else(||invalid("Wykluczenie: wpisz kategoria/nazwa, np. mods/example.jar"))?;
  if !matches!(category,"mods"|"resourcepacks"|"shaderpacks"|"saves"|"config"|"defaultconfigs")||!plain_component(name){return Err(invalid("Nieprawidłowe wykluczenie"))}
  rules.insert((category.to_owned(),name.to_ascii_lowercase()));if rules.len()>2000{return Err(invalid("Zbyt wiele wykluczeń"))}
 }
 if rules.is_empty(){return Ok(())}
 let mut queue=vec![];for category in ["mods","venbu-imported-mod-sets","resourcepacks","shaderpacks","saves","config","defaultconfigs"]{
  let dir=stage.join(category);if safe_meta(&dir).is_ok_and(|m|m.is_dir()){queue.push((dir,if category=="venbu-imported-mod-sets"{"mods"}else{category},0u8));}
 }
 let mut count=0;
 while let Some((dir,category,depth))=queue.pop(){
  if depth>64{return Err(invalid("Za głęboka struktura wykluczeń"))}
  for entry in fs::read_dir(dir)?{
   let e=entry?;let p=e.path();let m=safe_meta(&p)?;count+=1;if count>MAX_FILES{return Err(invalid("Za dużo wpisów do filtrowania"))}
   let name=e.file_name().to_string_lossy().to_ascii_lowercase();let normalized=crate::mod_library::disabled_base(&name).unwrap_or(&name);
   if rules.contains(&(category.to_owned(),name.clone()))||rules.contains(&(category.to_owned(),normalized.to_owned())){
    if m.is_dir(){fs::remove_dir_all(&p)?;}else if m.is_file(){fs::remove_file(&p)?;}
    if report.len()<1000{report.push(format!("Pominięto na życzenie: {category}/{name}"));}
   }else if m.is_dir()&&matches!(category,"mods"|"resourcepacks"|"shaderpacks"|"config"|"defaultconfigs"){queue.push((p,category,depth+1));}
  }
 }
 Ok(())
}

// Add only new entries to an owned existing profile. Existing files are never
// overwritten. Stage the complete plan first, then move entries and roll back
// already moved additions if a subsequent operation fails.
pub fn supplement(sources:&[PathBuf],target:&Path,base:&Path,mc:&str,loader:&str,selection:&ImportSelection)->Result<String,String>{
 use crate::mod_library as lib;
 let run=||->io::Result<String>{
  if !crate::mod_sets::owned_instance(target,base){return Err(invalid("Uzupełnianie wymaga instancji należącej do Venbu"))}
  crate::guardian::ensure_game_stopped(target).map_err(|e|invalid(&e.to_string()))?;
  let target=target.canonicalize()?;
  for source in sources{let source=game_root(source,mc)?;if source.starts_with(&target)||target.starts_with(&source){return Err(invalid("Źródło i cel nie mogą się zawierać"))}}
  let work=tempfile::Builder::new().prefix(".supplement-").tempdir_in(base)?;
  let root=work.path().join("normalized");
  let imported=if sources.len()==1{import_selected(&sources[0],&root,mc,selection)}else{merge_selected(sources,&root,mc,loader,selection)}.map_err(|e|invalid(&e))?;
  let game=imported.path;let stage=work.path().join("stage");fs::create_dir(&stage)?;
  let mut files=0;let mut bytes=0;let mut skipped=Vec::new();let mut report=Vec::new();let mut moves=Vec::<(PathBuf,PathBuf)>::new();let mut folders=Vec::new();
  let existing=lib::scan(&target).map_err(|e|invalid(&e.to_string()))?;
  let mut ids=existing.iter().filter(|m|m.enabled).flat_map(|m|m.ids.iter().cloned()).collect::<std::collections::BTreeSet<_>>();
  let mut names=existing.iter().map(|m|lib::disabled_base(&m.name).unwrap_or(&m.name).to_ascii_lowercase()).collect::<std::collections::BTreeSet<_>>();
  for category in ROOTS.iter().copied().filter(|n|selection.includes(n)){
   let src=game.join(category);let Ok(meta)=safe_meta(&src)else{continue};let dst=target.join(category);
   if meta.is_file(){if fs::symlink_metadata(&dst).is_ok(){report.push(format!("Zachowano istniejący {category}"));continue}let temp=stage.join(category);copy(&src,&temp,0,&mut files,&mut bytes,&mut skipped)?;if temp.is_file(){moves.push((temp,dst));}continue}
   if !meta.is_dir(){continue}
   match fs::symlink_metadata(&dst){Ok(_)=>{if !safe_meta(&dst)?.is_dir(){report.push(format!("Pominięto konflikt folderu {category}"));continue}},Err(e) if e.kind()==io::ErrorKind::NotFound=>folders.push(dst.clone()),Err(e)=>return Err(e)}
   let sub=stage.join(category);fs::create_dir(&sub)?;
   let mut entries=fs::read_dir(&src)?.collect::<Result<Vec<_>,_>>()?;entries.sort_by_key(|e|e.file_name());
   for entry in entries{
    let p=entry.path();let name=entry.file_name();let n=name.to_string_lossy();let dest=dst.join(&name);
    if fs::symlink_metadata(&dest).is_ok(){report.push(format!("Zachowano istniejący {category}/{n}"));continue}
    if category=="mods"{
     let Ok(m)=lib::describe(&p)else{report.push(format!("Pominięto {category}/{n}: brak metadanych lub zestaw zagnieżdżony"));continue};
     let key=lib::disabled_base(&m.name).unwrap_or(&m.name).to_ascii_lowercase();
     if m.error.is_some()||lib::foreign_launcher(&m)||m.ids.contains("venbu_core")||!lib::supports(&m,loader)||lib::version_compatibility(&m,mc)==Some(false)||names.contains(&key)||!m.ids.is_disjoint(&ids){report.push(format!("Pominięto konflikt lub niezgodność {n}"));continue}
     names.insert(key);if m.enabled{ids.extend(m.ids);}
    }
    let temp=sub.join(&name);copy(&p,&temp,0,&mut files,&mut bytes,&mut skipped)?;if fs::symlink_metadata(&temp).is_ok(){moves.push((temp,dest));}
   }
  }
  if moves.is_empty(){return Ok(format!("Nie znaleziono nowych danych do uzupełnienia.\n{}",report.join("\n")))}
  let mut created=Vec::new();let mut installed=Vec::new();
  let result=(||->io::Result<()>{for f in folders{fs::create_dir(&f)?;created.push(f);}
   for (src,dst) in moves{if fs::symlink_metadata(&dst).is_ok(){return Err(invalid("Pliki zmieniły się podczas uzupełniania"))}fs::rename(&src,&dst)?;installed.push((src,dst));}
   Ok(())})();
  if let Err(e)=result{let mut failed=false;for (src,dst) in installed.into_iter().rev(){failed|=fs::rename(dst,src).is_err();}for p in created.into_iter().rev(){let _=fs::remove_dir(p);}return Err(invalid(&format!("Uzupełnianie przerwane: {e}; cofnięcie niepełne: {failed}")))}
  report.insert(0,format!("Uzupełniono istniejącą instancję: {}. Nowe pliki: {files}. Nie nadpisano istniejących danych.",target.display()));
  report.extend(skipped);Ok(report.join("\n"))
 };run().map_err(|e|e.to_string())
}

#[cfg(test)]mod supplement_tests{
 use super::*;
 #[test]fn named_exclusions_and_supplement_never_replace_existing(){
  let d=tempfile::tempdir().unwrap();let base=d.path().join("Venbu");let target=base.join("instances/instance-test");let src=d.path().join("source");
  fs::create_dir_all(target.join("saves/old")).unwrap();fs::create_dir_all(src.join("saves/old")).unwrap();fs::create_dir_all(src.join("saves/new")).unwrap();fs::create_dir_all(src.join("saves/skip")).unwrap();
  for (p,v) in [(target.join("saves/old/level.dat"),b"original".as_slice()),(src.join("saves/old/level.dat"),b"different".as_slice()),(src.join("saves/new/level.dat"),b"new".as_slice()),(src.join("saves/skip/level.dat"),b"skip".as_slice())]{fs::write(p,v).unwrap();}
  let selection=ImportSelection{exclusions:"saves/skip".into(),..Default::default()};
  supplement(&[src.clone()],&target,&base,"1.21.4","fabric",&selection).unwrap();
  assert_eq!(fs::read(target.join("saves/old/level.dat")).unwrap(),b"original");assert!(target.join("saves/new/level.dat").is_file());assert!(!target.join("saves/skip").exists());assert!(src.join("saves/skip/level.dat").is_file());
 }
}

#[cfg(test)]mod final_import_compare_tests{use super::*;#[test]fn comparisons_are_exact(){let d=tempfile::tempdir().unwrap();let a=d.path().join("a");let b=d.path().join("b");fs::write(&a,b"same").unwrap();fs::write(&b,b"same").unwrap();assert!(same_file(&a,&b).unwrap());fs::write(&b,b"same!").unwrap();assert!(!same_file(&a,&b).unwrap());fs::write(&b,b"diff").unwrap();assert!(!same_file(&a,&b).unwrap());}}
