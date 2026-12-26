//! Writing a download to disk only when it is the file that was asked for.
//!
//! The bytes go to a `.part` file, hashed as they arrive, and only a file whose
//! size and SHA-256 match the pinned values is renamed into place. A failed or
//! interrupted download leaves nothing that the app could mistake for a model.

use std::fs::{self, File};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};

use sha2::{Digest, Sha256};

#[derive(Debug, PartialEq, Eq)]
pub enum DownloadError {
    Io(String),
    /// The source sent more than the pinned size, so it is not the pinned file.
    TooLarge { expected: u64, got: u64 },
    SizeMismatch { expected: u64, got: u64 },
    ChecksumMismatch { expected: String, got: String },
}

impl std::fmt::Display for DownloadError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            DownloadError::Io(e) => write!(f, "could not write the file: {e}"),
            DownloadError::TooLarge { expected, got } => write!(
                f,
                "the source sent more than the {expected} bytes expected, so the download was stopped at {got}"
            ),
            DownloadError::SizeMismatch { expected, got } => {
                write!(f, "the file is {got} bytes, expected {expected}")
            }
            DownloadError::ChecksumMismatch { expected, got } => write!(
                f,
                "the file does not match its checksum: expected {expected}, got {got}"
            ),
        }
    }
}

impl std::error::Error for DownloadError {}

/// Where the bytes go while they are still unverified.
pub fn part_path(dest: &Path) -> PathBuf {
    let mut name = dest.as_os_str().to_owned();
    name.push(".part");
    PathBuf::from(name)
}

/// Streams `reader` into `dest`, but only keeps the file when its size and
/// SHA-256 match. `on_bytes` is called with the running total so a screen can
/// show progress.
pub fn write_verified<R: Read>(
    mut reader: R,
    dest: &Path,
    expected_size: u64,
    expected_sha256: &str,
    mut on_bytes: impl FnMut(u64),
) -> Result<(), DownloadError> {
    let part = part_path(dest);
    if let Some(parent) = dest.parent() {
        fs::create_dir_all(parent).map_err(|e| DownloadError::Io(e.to_string()))?;
    }
    let mut file = File::create(&part).map_err(|e| DownloadError::Io(e.to_string()))?;
    let mut hasher = Sha256::new();
    let mut buf = vec![0u8; 64 * 1024];
    let mut total: u64 = 0;
    loop {
        let read = match reader.read(&mut buf) {
            Ok(0) => break,
            Ok(n) => n,
            Err(e) => {
                let _ = fs::remove_file(&part);
                return Err(DownloadError::Io(e.to_string()));
            }
        };
        total += read as u64;
        if total > expected_size {
            let _ = fs::remove_file(&part);
            return Err(DownloadError::TooLarge { expected: expected_size, got: total });
        }
        hasher.update(&buf[..read]);
        if let Err(e) = file.write_all(&buf[..read]) {
            let _ = fs::remove_file(&part);
            return Err(DownloadError::Io(e.to_string()));
        }
        on_bytes(total);
    }
    if let Err(e) = file.flush() {
        let _ = fs::remove_file(&part);
        return Err(DownloadError::Io(e.to_string()));
    }
    drop(file);

    if total != expected_size {
        let _ = fs::remove_file(&part);
        return Err(DownloadError::SizeMismatch { expected: expected_size, got: total });
    }
    let got = format!("{:x}", hasher.finalize());
    if !crate::models::checksum_matches(expected_sha256, &got) {
        let _ = fs::remove_file(&part);
        return Err(DownloadError::ChecksumMismatch {
            expected: expected_sha256.to_string(),
            got,
        });
    }
    fs::rename(&part, dest).map_err(|e| DownloadError::Io(e.to_string()))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    fn sha_of(bytes: &[u8]) -> String {
        let mut h = Sha256::new();
        h.update(bytes);
        format!("{:x}", h.finalize())
    }

    fn temp_dir(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("zenvi-dl-test-{name}"));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn a_matching_file_lands_at_its_destination() {
        let dir = temp_dir("ok");
        let dest = dir.join("model.gguf");
        let data = b"the whole model".to_vec();
        let mut seen = 0u64;
        write_verified(Cursor::new(data.clone()), &dest, data.len() as u64, &sha_of(&data), |n| seen = n).unwrap();
        assert!(dest.exists());
        assert!(!part_path(&dest).exists());
        assert_eq!(seen, data.len() as u64);
        assert_eq!(fs::read(&dest).unwrap(), data);
    }

    #[test]
    fn a_wrong_checksum_keeps_nothing() {
        let dir = temp_dir("badhash");
        let dest = dir.join("model.gguf");
        let data = b"not the file you asked for".to_vec();
        let err = write_verified(Cursor::new(data.clone()), &dest, data.len() as u64, &"0".repeat(64), |_| {}).unwrap_err();
        assert!(matches!(err, DownloadError::ChecksumMismatch { .. }));
        assert!(!dest.exists());
        assert!(!part_path(&dest).exists());
    }

    #[test]
    fn a_short_file_is_rejected() {
        let dir = temp_dir("short");
        let dest = dir.join("model.gguf");
        let data = b"half".to_vec();
        let err = write_verified(Cursor::new(data.clone()), &dest, 10_000, &sha_of(&data), |_| {}).unwrap_err();
        assert!(matches!(err, DownloadError::SizeMismatch { .. }));
        assert!(!dest.exists());
    }

    #[test]
    fn a_source_that_sends_too_much_is_stopped() {
        let dir = temp_dir("long");
        let dest = dir.join("model.gguf");
        let data = vec![7u8; 4096];
        let err = write_verified(Cursor::new(data), &dest, 1024, &"a".repeat(64), |_| {}).unwrap_err();
        assert!(matches!(err, DownloadError::TooLarge { .. }));
        assert!(!dest.exists());
        assert!(!part_path(&dest).exists());
    }

    #[test]
    fn the_part_name_is_the_destination_plus_a_suffix() {
        let p = part_path(Path::new("/tmp/x/model.gguf"));
        assert_eq!(p, PathBuf::from("/tmp/x/model.gguf.part"));
    }
}
