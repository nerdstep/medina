//! Small JSON files in the app's data folder.

use std::{fs, path::Path};

use anyhow::{Context, Result};
use serde::{Serialize, de::DeserializeOwned};

/// The saved value, or the default one if there's none or it can't be read.
pub fn load<T: DeserializeOwned + Default>(file: &Path) -> T {
    let Ok(saved) = fs::read(file) else { return T::default() }; // the first run
    serde_json::from_slice(&saved).unwrap_or_else(|e| {
        eprintln!("{} can't be read, so it starts over: {e}", file.display());
        T::default()
    })
}

/// Saves the value, replacing the old file.
pub fn save(file: &Path, value: &impl Serialize) -> Result<()> {
    // Through a second file, so a crash can't leave half of one.
    let new = file.with_extension("new");
    fs::write(&new, serde_json::to_vec_pretty(value)?)?;
    fs::rename(&new, file).context("replacing the old file")
}

#[cfg(test)]
mod tests {
    use serde::Deserialize;

    use super::*;

    #[derive(Debug, Default, PartialEq, Serialize, Deserialize)]
    struct Saved {
        name: String,
        count: u32,
    }

    #[test]
    fn a_saved_value_comes_back() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("saved.json");
        let value = Saved { name: "a".into(), count: 3 };
        save(&file, &value).unwrap();
        assert_eq!(load::<Saved>(&file), value);
    }

    #[test]
    fn a_missing_file_gives_the_default() {
        let dir = tempfile::tempdir().unwrap();
        assert_eq!(load::<Saved>(&dir.path().join("none.json")), Saved::default());
    }

    #[test]
    fn an_unreadable_file_gives_the_default() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("saved.json");
        fs::write(&file, b"not json {").unwrap();
        assert_eq!(load::<Saved>(&file), Saved::default());
    }

    #[test]
    fn saving_replaces_the_old_file_and_leaves_no_second_one() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("saved.json");
        save(&file, &Saved { name: "old".into(), count: 1 }).unwrap();
        let value = Saved { name: "new".into(), count: 2 };
        save(&file, &value).unwrap();
        assert_eq!(load::<Saved>(&file), value);
        assert!(!file.with_extension("new").exists());
        assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 1);
    }
}
