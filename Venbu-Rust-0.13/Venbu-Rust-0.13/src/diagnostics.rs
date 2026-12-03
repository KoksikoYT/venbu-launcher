use std::{fs,io::{Read,Seek,SeekFrom},path::Path};
fn classify(log:&str)->Vec<&'static str>{
 let l=log.to_ascii_lowercase();let mut findings=Vec::new();
 for (patterns,msg) in [
  (&["outofmemoryerror","could not reserve enough space"][..],"Problem z pamięcią JVM; sprawdź plan RAM."),
  (&["unsupportedclassversionerror"][..],"Niezgodna wersja Javy lub moda."),
  (&["mixinapplyerror","invalidmixinexception","mixin transformation"][..],"Możliwy konflikt Mixin; sprawdź zgodność modów."),
  (&["unsatisfiedlinkerror","failed to load native library"][..],"Problem z biblioteką natywną."),
  (&["glfw error","opengl error"][..],"Problem z OpenGL lub sterownikiem graficznym."),
  (&["modresolutionexception","incompatible mod set","incompatible mods found"][..],"Niezgodny zestaw modów lub brak zależności."),
  (&["could not find or load main class","classnotfoundexception"][..],"Missing class or game library. Try Repair game files."),
  (&["nosuchmethoderror","nosuchfielderror"][..],"Binary-incompatible mod or API. Verify Minecraft, loader and dependency versions."),
  (&["duplicate mods","duplicate mod","duplicate fabric"][..],"Duplicate mod ID. Disable one copy in the mod library."),
  (&["accessdeniedexception","permission denied"][..],"File access denied. Close the game and check the instance folder permissions."),
  (&["zip exception","zipexception","invalid loc header"][..],"Corrupt archive. Repair official game files or reinstall the affected mod."),
  (&["exception_access_violation","fatal error has been detected"][..],"Native JVM crash. Check drivers, Java and hardware stability.")
 ]{if patterns.iter().any(|p|l.contains(p)){findings.push(msg);}}
 findings
}
pub fn inspect(dir:&Path)->Result<String,String>{
 let p=dir.join("venbu-game.log");
 let mut f=fs::File::open(&p).map_err(|e|format!("Brak dostępnego logu gry: {e}"))?;
 let size=f.metadata().map_err(|e|e.to_string())?.len();let start=size.saturating_sub(1024*1024);
 f.seek(SeekFrom::Start(start)).map_err(|e|e.to_string())?;
 let mut bytes=Vec::new();f.take(1024*1024).read_to_end(&mut bytes).map_err(|e|e.to_string())?;
 let findings=classify(&String::from_utf8_lossy(&bytes));
 // Do not display raw log lines, credentials, usernames or server addresses.
 Ok(if findings.is_empty(){format!("Nie rozpoznano typowych błędów w końcowych {} KB logu. To nie wyklucza awarii.",bytes.len()/1024)}else{findings.join("\n")})
}
#[cfg(test)]mod tests{use super::*;#[test]fn known_errors(){assert_eq!(classify("java.lang.OutOfMemoryError: Java heap space").len(),1);assert_eq!(classify("MixinApplyError and UnsupportedClassVersionError").len(),2);}#[test]fn no_raw_data(){assert!(classify("access_token=secret test name").is_empty());}}
