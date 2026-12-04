use serde::{de::DeserializeOwned, Serialize};
use std::fs::{self, File};
use std::io::{self, ErrorKind, Read, Seek, Write};
use std::path::Path;
use tempfile::{Builder, NamedTempFile};

const MAX: u64 = 2 * 1024 * 1024;

fn open_regular(path:&Path)->io::Result<File>{
 let meta=fs::symlink_metadata(path)?;
 if !meta.is_file()||meta.file_type().is_symlink(){return Err(io::Error::new(ErrorKind::InvalidData,"Settings path is not a regular file"))}
 #[cfg(windows)]{use std::os::windows::fs::MetadataExt;if meta.file_attributes()&0x400!=0{return Err(io::Error::new(ErrorKind::InvalidData,"Settings reparse point"))}}
 File::open(path)
}
fn decode<T: DeserializeOwned>(source: impl Read) -> io::Result<T> {
    let mut data = Vec::new();
    source.take(MAX + 1).read_to_end(&mut data)?;
    if data.len() as u64 > MAX {
        return Err(io::Error::new(ErrorKind::InvalidData, "Settings exceed size limit"));
    }
    serde_json::from_slice(&data).map_err(|error| io::Error::new(ErrorKind::InvalidData, error))
}

pub fn load<T: DeserializeOwned + Default>(root: &Path) -> (T, Option<String>) {
    let current_error = match open_regular(&root.join("settings.json")).and_then(decode) {
        Ok(value) => return (value, None),
        Err(error) => error,
    };
    match open_regular(&root.join("settings.previous.json")).and_then(decode) {
        Ok(value) => (value, Some("Przywrócono ostatnią poprawną kopię ustawień. Kolejna zmiana zostanie zapisana automatycznie.".into())),
        Err(error) if error.kind() == ErrorKind::NotFound && current_error.kind() == ErrorKind::NotFound => (T::default(), None),
        Err(_) => (T::default(), Some("Nie można odczytać ustawień. Użyto wartości domyślnych. Poprzednie pliki pozostają na dysku.".into())),
    }
}

// Stage the exact old bytes before publishing the replacement. Only a file that
// the loader can actually deserialize may replace the known-good backup.
fn preserve_current<T: DeserializeOwned>(root: &Path, mut current: File) -> io::Result<()> {
    let mut copy = Builder::new().prefix("settings-recovery-").suffix(".json").tempfile_in(root)?;
    if current.metadata()?.len()>MAX{return Err(io::Error::new(ErrorKind::InvalidData,"Oversized settings preserved; move them before saving"))}
    let copied=io::copy(&mut (&mut current).take(MAX+1), &mut copy)?;
    if copied>MAX{return Err(io::Error::new(ErrorKind::InvalidData,"Settings changed during backup"))}
    copy.as_file().sync_all()?;
    copy.rewind()?;
    match decode::<T>(&mut copy) {
        Ok(_) => { copy.persist(root.join("settings.previous.json"))?; }
        Err(error) if error.kind() == ErrorKind::InvalidData => { copy.keep()?; }
        Err(error) => return Err(error),
    }
    Ok(())
}

pub fn save<T: Serialize + DeserializeOwned>(root: &Path, value: &T) -> io::Result<()> {
    let data = serde_json::to_vec_pretty(value)?;
    if data.len() as u64 > MAX {
        return Err(io::Error::new(ErrorKind::InvalidData, "Settings exceed size limit"));
    }

    fs::create_dir_all(root)?;
    let current = root.join("settings.json");
    // Avoid replacing a known-good backup or syncing unchanged settings.
    if let Ok(mut old) = open_regular(&current) {
        if old.metadata()?.len() == data.len() as u64 {
            let mut existing = Vec::with_capacity(data.len());
            (&mut old).take(MAX + 1).read_to_end(&mut existing)?;
            if existing == data {
                return Ok(());
            }
        }
    }
    let mut next = NamedTempFile::new_in(root)?;
    next.write_all(&data)?;
    next.as_file().sync_all()?;

    match open_regular(&current) {
        Ok(file) => preserve_current::<T>(root, file)?,
        Err(error) if error.kind() == ErrorKind::NotFound => {}
        Err(error) => return Err(error),
    }
    next.persist(current)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn unchanged_settings_keep_previous_backup() {
        let dir = tempdir().unwrap();
        let root = dir.path();
        save(root, &vec![1]).unwrap();
        save(root, &vec![2]).unwrap();
        save(root, &vec![2]).unwrap();
        fs::remove_file(root.join("settings.json")).unwrap();
        assert_eq!(load::<Vec<i32>>(root).0, [1]);
    }

    #[test]
    fn recover_previous() {
        let dir = tempdir().unwrap();
        let root = dir.path();
        save(root, &vec![1]).unwrap();
        save(root, &vec![2]).unwrap();
        assert_eq!(load::<Vec<i32>>(root).0, [2]);
        fs::write(root.join("settings.json"), b"broken").unwrap();
        let (values, notice) = load::<Vec<i32>>(root);
        assert_eq!(values, [1]);
        assert!(notice.is_some());
    }

    #[test]
    fn saving_recovered_config_preserves_the_typed_backup() {
        let dir = tempdir().unwrap();
        let root = dir.path();
        save(root, &vec![1]).unwrap();
        save(root, &vec![2]).unwrap();
        fs::write(root.join("settings.json"), b"{}").unwrap();
        let (recovered, notice) = load::<Vec<i32>>(root);
        assert_eq!(recovered, [1]);
        assert!(notice.is_some());

        save(root, &recovered).unwrap();
        fs::remove_file(root.join("settings.json")).unwrap();
        assert_eq!(load::<Vec<i32>>(root).0, [1]);
        assert!(fs::read_dir(root).unwrap().flatten().any(|entry|
            entry.file_name().to_string_lossy().starts_with("settings-recovery-")
            && fs::read(entry.path()).unwrap() == b"{}"));
    }

    #[test]
    fn backup_failure_leaves_current_settings_intact_and_retry_works() {
        let dir = tempdir().unwrap();
        let root = dir.path();
        save(root, &vec![1]).unwrap();
        let backup = root.join("settings.previous.json");
        fs::create_dir(&backup).unwrap();
        assert!(save(root, &vec![2]).is_err());
        assert_eq!(load::<Vec<i32>>(root).0, [1]);
        assert_eq!(fs::read_dir(root).unwrap().count(), 2);

        fs::remove_dir(&backup).unwrap();
        save(root, &vec![2]).unwrap();
        assert_eq!(load::<Vec<i32>>(root).0, [2]);
        fs::remove_file(root.join("settings.json")).unwrap();
        assert_eq!(load::<Vec<i32>>(root).0, [1]);
    }
}

#[cfg(test)]mod guardian_tests{use super::*;#[test]fn oversized_current_preserved(){let d=tempfile::tempdir().unwrap();let p=d.path().join("settings.json");fs::write(&p,vec![0u8;MAX as usize+1]).unwrap();assert!(save(d.path(),&vec![1]).is_err());assert_eq!(fs::metadata(&p).unwrap().len(),MAX+1);}}
