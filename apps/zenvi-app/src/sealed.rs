//! One encrypted file, and the key that opens it.
//!
//! Memory and tasks both need the same three things: a key created on first use,
//! a file sealed with AES-256-GCM, and a write that leaves either the old file
//! or the new one. This is that, once.
//!
//! The key is 32 random bytes in `data.key` beside the data, created with
//! owner-only permissions. On Android the app's private directory is sandboxed
//! and the manifest sets `allowBackup="false"`, so another app cannot read the
//! key and a cloud backup does not carry it. What that does not cover: a rooted
//! device, or anyone who extracts the app's data, can read the key and then the
//! files. The Android Keystore is where this key belongs and is not wired yet;
//! PLAN.md §14 and AUDIT.md say so.

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

use zenvi_core::store;

const KEY_FILE: &str = "data.key";

pub struct SealedFile {
    path: PathBuf,
    key: [u8; 32],
}

impl SealedFile {
    /// Opens a sealed file in a folder, creating the key on first use. A file
    /// that cannot be opened is reported rather than replaced: losing what
    /// somebody saved because the key went missing would be worse than saying
    /// so.
    pub fn open(dir: &Path, name: &str) -> Result<SealedFile, String> {
        fs::create_dir_all(dir).map_err(|e| format!("no folder for {name}: {e}"))?;
        let key = load_or_create_key(&dir.join(KEY_FILE))?;
        Ok(SealedFile { path: dir.join(name), key })
    }

    /// The lines in the file, or none when it does not exist yet.
    pub fn read_lines(&self) -> Result<Vec<String>, String> {
        match store::read(&self.path) {
            Ok(blob) => {
                let plain = store::open(&self.key, &blob)?;
                Ok(String::from_utf8_lossy(&plain)
                    .lines()
                    .map(|l| l.to_string())
                    .collect())
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Vec::new()),
            Err(e) => Err(format!("{} could not be read: {e}", self.name())),
        }
    }

    pub fn write_lines(&self, lines: &[String]) -> Result<(), String> {
        let mut text = String::new();
        for line in lines {
            text.push_str(line);
            text.push('\n');
        }
        let blob = store::seal(&self.key, text.as_bytes())?;
        store::write_atomic(&self.path, &blob)
            .map_err(|e| format!("{} could not be saved: {e}", self.name()))
    }

    fn name(&self) -> String {
        self.path
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_else(|| "the file".to_string())
    }
}

/// The key, or a new one written with the tightest permissions this platform
/// offers. A file of the wrong length is refused rather than padded: a
/// half-written key would silently make the saved data unreadable.
fn load_or_create_key(path: &Path) -> Result<[u8; 32], String> {
    match fs::read(path) {
        Ok(bytes) if bytes.len() == 32 => {
            let mut key = [0u8; 32];
            key.copy_from_slice(&bytes);
            Ok(key)
        }
        Ok(_) => Err("the key is the wrong length, so the saved data cannot be opened".to_string()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            let key = store::random_key();
            let mut options = fs::OpenOptions::new();
            options.write(true).create_new(true);
            #[cfg(unix)]
            {
                use std::os::unix::fs::OpenOptionsExt;
                options.mode(0o600);
            }
            let mut file = options
                .open(path)
                .map_err(|e| format!("the key could not be created: {e}"))?;
            file.write_all(&key)
                .map_err(|e| format!("the key could not be written: {e}"))?;
            file.sync_all()
                .map_err(|e| format!("the key could not be flushed: {e}"))?;
            Ok(key)
        }
        Err(e) => Err(format!("the key could not be read: {e}")),
    }
}

/// Escapes the separator and the line break, so a saved line with a line break
/// in it is still one record.
pub fn escape(text: &str) -> String {
    text.replace('\\', "\\\\").replace('\n', "\\n").replace('\r', "\\r")
}

pub fn unescape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut chars = text.chars();
    while let Some(c) = chars.next() {
        if c != '\\' {
            out.push(c);
            continue;
        }
        match chars.next() {
            Some('n') => out.push('\n'),
            Some('r') => out.push('\r'),
            Some(other) => out.push(other),
            None => out.push('\\'),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dir(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("zenvi-sealed-{name}"));
        let _ = fs::remove_dir_all(&dir);
        dir
    }

    #[test]
    fn lines_round_trip_and_are_not_readable_on_disk() {
        let d = dir("roundtrip");
        let file = SealedFile::open(&d, "thing.bin").unwrap();
        assert!(file.read_lines().unwrap().is_empty());
        file.write_lines(&["one".to_string(), "two".to_string()]).unwrap();
        assert_eq!(file.read_lines().unwrap(), vec!["one", "two"]);
        let raw = fs::read(d.join("thing.bin")).unwrap();
        assert!(!String::from_utf8_lossy(&raw).contains("one"));
    }

    #[test]
    fn a_key_of_the_wrong_length_is_refused() {
        let d = dir("shortkey");
        fs::create_dir_all(&d).unwrap();
        fs::write(d.join(KEY_FILE), [1u8; 8]).unwrap();
        assert!(SealedFile::open(&d, "thing.bin").is_err());
    }

    #[test]
    fn a_line_break_survives_escaping() {
        assert_eq!(unescape(&escape("a\nb\\c")), "a\nb\\c");
    }
}
