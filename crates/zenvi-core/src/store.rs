//! Encrypted local storage.
//!
//! The key never lives here: the platform crate supplies 32 bytes from the
//! Android Keystore or the desktop keychain. This module only seals and opens
//! blobs, and writes them without leaving a half-written file behind.

use std::fs;
use std::io::Write;
use std::path::Path;

use aes_gcm::aead::{Aead, KeyInit, OsRng};
use aes_gcm::{AeadCore, Aes256Gcm, Key, Nonce};

pub const NONCE_LEN: usize = 12;

/// Thirty-two random bytes from the operating system, for a key that has to be
/// created rather than supplied by the platform.
pub fn random_key() -> [u8; 32] {
    use aes_gcm::aead::rand_core::RngCore;
    let mut out = [0u8; 32];
    OsRng.fill_bytes(&mut out);
    out
}

/// Seals plaintext as `nonce || ciphertext`. A fresh nonce is generated for
/// every call, so sealing the same bytes twice gives different output.
pub fn seal(key: &[u8; 32], plaintext: &[u8]) -> Result<Vec<u8>, String> {
    let cipher = Aes256Gcm::new(Key::<Aes256Gcm>::from_slice(key));
    let nonce = Aes256Gcm::generate_nonce(&mut OsRng);
    let ciphertext = cipher
        .encrypt(&nonce, plaintext)
        .map_err(|_| "encryption failed".to_string())?;
    let mut out = Vec::with_capacity(NONCE_LEN + ciphertext.len());
    out.extend_from_slice(nonce.as_slice());
    out.extend_from_slice(&ciphertext);
    Ok(out)
}

/// Opens a blob produced by `seal`. A wrong key and a modified blob both fail
/// the same way, which is what we want: no detail about why.
pub fn open(key: &[u8; 32], blob: &[u8]) -> Result<Vec<u8>, String> {
    if blob.len() <= NONCE_LEN {
        return Err("blob too short".to_string());
    }
    let cipher = Aes256Gcm::new(Key::<Aes256Gcm>::from_slice(key));
    let (nonce_bytes, ciphertext) = blob.split_at(NONCE_LEN);
    let nonce = Nonce::from_slice(nonce_bytes);
    cipher
        .decrypt(nonce, ciphertext)
        .map_err(|_| "cannot open blob".to_string())
}

/// Writes through a temporary file and renames, so a crash leaves either the old
/// file or the new one and never half of each.
pub fn write_atomic(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    let tmp = path.with_extension("tmp");
    {
        let mut f = fs::File::create(&tmp)?;
        f.write_all(bytes)?;
        f.sync_all()?;
    }
    fs::rename(&tmp, path)
}

pub fn read(path: &Path) -> std::io::Result<Vec<u8>> {
    fs::read(path)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn key() -> [u8; 32] {
        [7u8; 32]
    }

    #[test]
    fn round_trip_returns_the_same_bytes() {
        let blob = seal(&key(), b"hello zenvi").unwrap();
        assert_eq!(open(&key(), &blob).unwrap(), b"hello zenvi");
    }

    #[test]
    fn ciphertext_does_not_contain_the_plaintext() {
        let blob = seal(&key(), b"secret memory text").unwrap();
        assert!(!blob.windows(18).any(|w| w == b"secret memory text"));
    }

    #[test]
    fn the_same_plaintext_seals_differently_each_time() {
        let a = seal(&key(), b"same").unwrap();
        let b = seal(&key(), b"same").unwrap();
        assert_ne!(a, b, "nonce is being reused");
    }

    #[test]
    fn a_wrong_key_cannot_open_the_blob() {
        let blob = seal(&key(), b"private").unwrap();
        assert!(open(&[9u8; 32], &blob).is_err());
    }

    #[test]
    fn a_modified_blob_is_refused() {
        let mut blob = seal(&key(), b"private").unwrap();
        let last = blob.len() - 1;
        blob[last] ^= 0x01;
        assert!(open(&key(), &blob).is_err());
    }

    #[test]
    fn a_truncated_blob_is_refused() {
        let blob = seal(&key(), b"private").unwrap();
        assert!(open(&key(), &blob[..4]).is_err());
    }

    #[test]
    fn atomic_write_leaves_no_temporary_file() {
        let dir = std::env::temp_dir().join(format!("zenvi-store-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("state.bin");
        write_atomic(&path, b"first").unwrap();
        write_atomic(&path, b"second").unwrap();
        assert_eq!(read(&path).unwrap(), b"second");
        assert!(!path.with_extension("tmp").exists());
        fs::remove_dir_all(&dir).ok();
    }
}
