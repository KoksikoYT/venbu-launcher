use std::{fs,io::{Read,Seek,SeekFrom},path::Path};
fn classify(log:&str)->Vec<&'static str>{
 let l=log.to_ascii_lowercase();let mut findings=Vec::new();
 for (patterns,msg) in [
  (&["illegalclassloaderror","defined mixin package"][..],"Błąd przestrzeni nazw Mixin: klasa pomocnicza w pakiecie Mixin. Zaktualizuj Core."),
  (&["venbu_safe_retry"][..],"Poprzedni start nie powiódł się; wykonano próbę z wyłączonymi aktywnymi modułami Core."),
  (&["venbu.core","pl.venbu.core"][..],"Log zawiera odniesienie do Venbu Core; sprawdź komunikaty Mixin i tryb awaryjny."),
  (&["outofmemoryerror","could not reserve enough space"][..],"Problem z pamięcią JVM; sprawdź plan RAM."),
  (&["unsupportedclassversionerror"][..],"Niezgodna wersja Javy lub moda."),
  (&["mixinapplyerror","invalidmixinexception","mixin transformation"][..],"Możliwy konflikt Mixin; sprawdź zgodność modów."),
  (&["unsatisfiedlinkerror","failed to load native library"][..],"Problem z biblioteką natywną."),
  (&["glfw error","opengl error"][..],"Problem z OpenGL lub sterownikiem graficznym."),
  (&["modresolutionexception","incompatible mod set","incompatible mods found"][..],"Niezgodny zestaw modów lub brak zależności."),
  (&["could not find or load main class","classnotfoundexception"][..],"Brakująca klasa lub biblioteka gry.")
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

pub fn dependency_failure(dir:&Path)->bool{
 let Ok(mut f)=fs::File::open(dir.join("venbu-game.log"))else{return false};
 let Ok(meta)=f.metadata()else{return false};
 if f.seek(SeekFrom::Start(meta.len().saturating_sub(1024*1024))).is_err(){return false}
 let mut bytes=Vec::new();if f.take(1024*1024).read_to_end(&mut bytes).is_err(){return false}
 let log=String::from_utf8_lossy(&bytes).to_ascii_lowercase();
 ["modresolutionexception","incompatible mod set","incompatible mods found","incompatible mods","some of your mods are incompatible"].iter().any(|p|log.contains(p))
}

#[cfg(test)]mod dependency_failure_tests{use super::*;#[test]fn fabric_error_is_not_a_core_retry(){let dir=tempfile::tempdir().unwrap();fs::write(dir.path().join("venbu-game.log"),"Incompatible mods found!").unwrap();assert!(dependency_failure(dir.path()));fs::write(dir.path().join("venbu-game.log"),"MixinApplyError").unwrap();assert!(!dependency_failure(dir.path()));}}
