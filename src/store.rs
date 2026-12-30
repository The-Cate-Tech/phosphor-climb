// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Dennis Walter Godowsky
//! One file, only yours, written whole or not at all.
use crate::game::Save;
use std::io::Write;
use std::os::unix::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};

pub fn file() -> PathBuf {
    let set = std::env::var_os("XDG_DATA_HOME").map(PathBuf::from).filter(|p| p.is_absolute());
    let base = set.unwrap_or_else(|| PathBuf::from(std::env::var_os("HOME").unwrap_or_else(|| "/".into())).join(".local/share"));
    base.join("phosphor-climb/climb.json")
}

/// Add-on packs: your own camps, one JSON file each (docs/PACKS.md)
pub fn packs() -> PathBuf {
    file().with_file_name("packs")
}

/// For reading only: never moves a damaged file aside.
pub fn load_only(path: &Path) -> Result<Save, String> {
    match std::fs::read_to_string(path) {
        Ok(t) => serde_json::from_str(&t).map_err(|_| "The progress file can't be read.".to_string()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Save::default()),
        Err(e) => Err(e.to_string()),
    }
}

/// The save, and what to tell the user if the old one couldn't be read.
pub fn load(path: &Path) -> Result<(Save, Option<String>), String> {
    let text = match std::fs::read_to_string(path) {
        Ok(t) => t,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok((Save::default(), None)),
        // Starting empty here would overwrite a file that may be fine.
        Err(e) if e.kind() != std::io::ErrorKind::InvalidData => return Err(format!("{} can't be read: {e}", path.display())),
        Err(_) => String::new(),
    };
    match serde_json::from_str::<Save>(&text) {
        Ok(s) if s.version > crate::game::SAVE_VERSION => {
            Err(format!("{} was written by a newer Phosphor Climb. Update the app to open it.", path.display()))
        }
        Ok(s) => Ok((s, None)),
        Err(_) => {
            let mut n = 1;
            let aside = loop {
                let p = path.with_extension(format!("damaged-{n}.json"));
                if !p.exists() {
                    break p;
                }
                n += 1;
            };
            std::fs::rename(path, &aside).map_err(|e| format!("{} is damaged and can't be moved aside: {e}", path.display()))?;
            Ok((Save::default(), Some(format!("Your progress file was damaged. Nothing was deleted; the old one is {}.", aside.display()))))
        }
    }
}

pub fn save(path: &Path, s: &Save) -> std::io::Result<()> {
    std::fs::create_dir_all(path.parent().unwrap_or(Path::new("/")))?;
    let tmp = path.with_extension(format!("{}.new", std::process::id()));
    let mut f = std::fs::OpenOptions::new().create(true).truncate(true).write(true).mode(0o600).open(&tmp)?;
    f.write_all(serde_json::to_string_pretty(s)?.as_bytes())?;
    f.sync_all()?;
    std::fs::rename(&tmp, path)
}
