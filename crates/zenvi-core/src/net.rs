//! The only place in this app that opens a socket.
//!
//! Everything the app fetches comes through here, so the network log has one
//! place to watch and the security audit has one place to check. A download is
//! still verified by `download::write_verified`, which is what decides whether
//! the bytes are kept.

use std::path::Path;

use crate::download::{self, DownloadError};

const USER_AGENT: &str = concat!("Zenvi/", env!("CARGO_PKG_VERSION"), " (GPL-3.0-or-later)");

/// Downloads one file to `dest`, keeping it only when the pinned size and
/// checksum match. `on_bytes` reports the running total.
pub fn download_file(
    url: &str,
    dest: &Path,
    expected_size: u64,
    expected_sha256: &str,
    on_bytes: impl FnMut(u64),
) -> Result<(), DownloadError> {
    let response = ureq::get(url)
        .set("User-Agent", USER_AGENT)
        .call()
        .map_err(|e| DownloadError::Io(format!("the download could not start: {e}")))?;
    let reader = response.into_reader();
    download::write_verified(reader, dest, expected_size, expected_sha256, on_bytes)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A real download over TLS, of a small file with a known checksum. Ignored
    /// by default: the test gate runs without a network.
    #[test]
    #[ignore]
    fn downloads_a_small_file_and_verifies_it() {
        let dir = std::env::temp_dir().join("zenvi-net-test");
        let _ = std::fs::remove_dir_all(&dir);
        let dest = dir.join("README.md");
        // README.md of the 0.5B repository, pinned to the revision the
        // catalogue uses. Its size and SHA-256 were measured from the file the
        // publisher serves, not copied from memory.
        let url = "https://huggingface.co/Qwen/Qwen2.5-0.5B-Instruct-GGUF/resolve/9217f5db79a29953eb74d5343926648285ec7e67/README.md";
        let size = 4856u64;
        let sha = "fa1fede7f775a20f111cc098c00900092020572ce78976970a5b0ad9ca211999";
        download_file(url, &dest, size, sha, |_| {}).expect("the download should verify");
        let got = std::fs::read(&dest).expect("the file should be on disk");
        assert_eq!(got.len() as u64, size);
        println!("downloaded and verified {} bytes", got.len());

        // A wrong checksum must keep nothing.
        let other = dir.join("again.md");
        let err = download_file(url, &other, size, &"0".repeat(64), |_| {}).unwrap_err();
        assert!(matches!(err, DownloadError::ChecksumMismatch { .. }));
        assert!(!other.exists());
    }
}
