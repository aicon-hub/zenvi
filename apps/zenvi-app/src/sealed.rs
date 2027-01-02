//! One encrypted file, and the key that opens it.
//!
//! Memory and tasks both need the same three things: a key created on first use,
//! a file sealed with AES-256-GCM, and a write that leaves either the old file
//! or the new one. This is that, once.
//!
//! The key is 32 random bytes. Where it lives depends on the platform:
//!
//! - On Android it is written only as `data.key.enc`, wrapped by an AES key that
//!   the Android Keystore holds and the app can use but never read. A rooted
//!   device or a copy of the data directory then yields a blob that cannot be
//!   opened anywhere else.
//! - If the Keystore cannot be used, the key falls back to `data.key` beside the
//!   data with owner-only permissions, and the app says which one it used. A
//!   phone that cannot open its own data would be worse than the weakness.
//! - On desktop the key file is the only option, because there is no Keystore.
//!
//! A key written by an earlier version in `data.key` is wrapped on first open,
//! and the plaintext file is removed only after the wrapped copy has been read
//! back and compared, so a Keystore that misbehaves leaves the old key in place.
//! AUDIT.md records that none of this has run on a device.

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

use zenvi_core::store;

const KEY_FILE: &str = "data.key";
const WRAPPED_KEY_FILE: &str = "data.key.enc";

/// Which key store the last open used, in words for the diagnostics log.
static PROVIDER: std::sync::OnceLock<String> = std::sync::OnceLock::new();

/// Where the data key is kept, for the diagnostics log. Empty until a file has
/// been opened, because before that there is nothing to say.
pub fn key_provider() -> &'static str {
    PROVIDER.get().map(|s| s.as_str()).unwrap_or("")
}

fn note_provider(text: &str) {
    let _ = PROVIDER.set(text.to_string());
}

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
        let key = load_or_create_key(dir)?;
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

/// The key, from the Keystore-wrapped file where it can be, and from the key
/// file where it cannot. The order matters: a wrapped key that exists and will
/// not open is reported rather than replaced, because replacing it would make
/// the saved data unreadable.
fn load_or_create_key(dir: &Path) -> Result<[u8; 32], String> {
    let wrapped = dir.join(WRAPPED_KEY_FILE);
    let plain = dir.join(KEY_FILE);

    if wrapped.exists() {
        match read_wrapped(&wrapped) {
            Ok(key) => {
                note_provider("the Android Keystore holds the key that wraps the data key");
                return Ok(key);
            }
            Err(e) if plain.exists() => {
                // The wrapped copy cannot be opened but the file is still here:
                // use the file and say why, rather than lose the data.
                note_provider("the data key is a file beside the data; the Keystore copy could not be opened");
                crate::record(&format!("data key: {e}; using the key file instead"));
            }
            Err(e) => return Err(e),
        }
    }

    if let Some(key) = read_plain(&plain)? {
        migrate_to_wrapped(&plain, &wrapped, &key);
        if PROVIDER.get().is_none() {
            note_provider("the data key is a file beside the data");
        }
        return Ok(key);
    }

    // A fresh install: make a key and keep it wrapped where the platform has a
    // Keystore, and in a file where it does not.
    let key = store::random_key();
    if crate::keyring::available() {
        match crate::keyring::wrap(&key) {
            Ok(blob) => match write_wrapped(&wrapped, &blob) {
                Ok(()) => {
                    note_provider("the Android Keystore holds the key that wraps the data key");
                    return Ok(key);
                }
                Err(e) => crate::record(&format!("data key: {e}; writing a key file instead")),
            },
            Err(e) => crate::record(&format!("data key: {e}; writing a key file instead")),
        }
    }
    write_plain(&plain, &key)?;
    note_provider("the data key is a file beside the data");
    Ok(key)
}

fn read_wrapped(path: &Path) -> Result<[u8; 32], String> {
    let blob = fs::read(path).map_err(|e| format!("the wrapped key could not be read: {e}"))?;
    let key = crate::keyring::unwrap(&blob)?;
    if key.len() != 32 {
        return Err("the wrapped key is the wrong length, so the saved data cannot be opened".to_string());
    }
    let mut out = [0u8; 32];
    out.copy_from_slice(&key);
    Ok(out)
}

fn write_wrapped(path: &Path, blob: &[u8]) -> Result<(), String> {
    let temp = path.with_extension("enc.tmp");
    fs::write(&temp, blob).map_err(|e| format!("the wrapped key could not be written: {e}"))?;
    fs::rename(&temp, path).map_err(|e| format!("the wrapped key could not be put in place: {e}"))
}

/// Reads the key file. None means there is none, which is a fresh install and
/// not an error; a file of the wrong length is an error, because a half-written
/// key would silently make the saved data unreadable.
fn read_plain(path: &Path) -> Result<Option<[u8; 32]>, String> {
    match fs::read(path) {
        Ok(bytes) if bytes.len() == 32 => {
            let mut key = [0u8; 32];
            key.copy_from_slice(&bytes);
            Ok(Some(key))
        }
        Ok(_) => Err("the key is the wrong length, so the saved data cannot be opened".to_string()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(format!("the key could not be read: {e}")),
    }
}

fn write_plain(path: &Path, key: &[u8; 32]) -> Result<(), String> {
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
    file.write_all(key)
        .map_err(|e| format!("the key could not be written: {e}"))?;
    file.sync_all()
        .map_err(|e| format!("the key could not be flushed: {e}"))?;
    Ok(())
}

/// Wraps an existing key file and removes it, but only once the wrapped copy has
/// been opened again and compared. A Keystore that returns something else, or
/// nothing, leaves the plaintext file exactly where it was.
fn migrate_to_wrapped(plain: &Path, wrapped: &Path, key: &[u8; 32]) {
    if !crate::keyring::available() || wrapped.exists() {
        return;
    }
    let blob = match crate::keyring::wrap(key) {
        Ok(blob) => blob,
        Err(e) => {
            crate::record(&format!("data key: {e}; the key file stays"));
            return;
        }
    };
    if crate::keyring::unwrap(&blob).map(|back| back == key).unwrap_or(false) == false {
        crate::record("data key: the wrapped copy did not read back the same; the key file stays");
        return;
    }
    if let Err(e) = write_wrapped(wrapped, &blob) {
        crate::record(&format!("data key: {e}; the key file stays"));
        return;
    }
    if let Err(e) = fs::remove_file(plain) {
        crate::record(&format!("data key: the wrapped copy is in place but the key file could not be removed: {e}"));
        return;
    }
    note_provider("the Android Keystore holds the key that wraps the data key");
    crate::record("data key: moved from a plaintext file to a Keystore-wrapped one");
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

    #[test]
    fn a_wrapped_key_that_cannot_be_opened_falls_back_to_the_key_file() {
        // The Keystore copy is unreadable but the key file is still there: the
        // data has to open, and the reason has to be recorded rather than hidden.
        let d = dir("wrapped-broken");
        fs::create_dir_all(&d).unwrap();
        let key = [7u8; 32];
        write_plain(&d.join(KEY_FILE), &key).unwrap();
        fs::write(d.join(WRAPPED_KEY_FILE), b"not a wrapped key").unwrap();
        let file = SealedFile::open(&d, "thing.bin").expect("the key file opens the data");
        file.write_lines(&["a".to_string()]).unwrap();
        assert_eq!(file.read_lines().unwrap(), vec!["a".to_string()]);
    }

    #[test]
    fn a_wrapped_key_with_no_key_file_is_an_error_and_not_a_new_key() {
        // Nothing else can open the data, so a new key would only look like it
        // worked. Saying so is the only honest answer.
        let d = dir("wrapped-only");
        fs::create_dir_all(&d).unwrap();
        fs::write(d.join(WRAPPED_KEY_FILE), b"not a wrapped key").unwrap();
        assert!(SealedFile::open(&d, "thing.bin").is_err());
    }

    #[test]
    fn a_fresh_install_writes_the_key_file_and_nothing_else_on_this_platform() {
        // On desktop there is no Keystore, so the file is the key store. The test
        // fails if a wrapped file appears that nothing here can open.
        let d = dir("fresh-provider");
        let file = SealedFile::open(&d, "thing.bin").unwrap();
        file.write_lines(&["x".to_string()]).unwrap();
        assert!(d.join(KEY_FILE).exists());
        assert!(!d.join(WRAPPED_KEY_FILE).exists());
        assert!(key_provider().contains("file beside the data"), "{}", key_provider());
    }
}
