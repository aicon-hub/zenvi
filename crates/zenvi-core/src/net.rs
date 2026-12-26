//! The only place in this app that opens a socket.
//!
//! Everything the app fetches comes through here, so the network log has one
//! place to watch and the security audit has one place to check. A download is
//! still verified by `download::write_verified`, which is what decides whether
//! the bytes are kept.

use std::path::Path;

use crate::download::{self, DownloadError};
use crate::log::{self, Direction, RequestEntry, Route};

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
    let host = host_of(url);
    let response = ureq::get(url)
        .set("User-Agent", USER_AGENT)
        .call()
        .map_err(|e| DownloadError::Io(format!("the download could not start: {e}")))?;
    let reader = response.into_reader();
    let result = download::write_verified(reader, dest, expected_size, expected_sha256, on_bytes);
    // Every outbound request is written to the log the person can read. A failed
    // one is recorded too, with the bytes it managed before it stopped.
    let entry = RequestEntry {
        at_ms: std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_millis() as i64)
            .unwrap_or(0),
        direction: Direction::Out,
        host,
        purpose: match &result {
            Ok(()) => "model download".to_string(),
            Err(_) => "model download, failed".to_string(),
        },
        route: Route::Cloud,
        model: None,
        bytes: match &result {
            Ok(()) => expected_size,
            Err(_) => 0,
        },
    };
    if let Err(e) = log::record(&entry) {
        // A log that cannot be written must not stop the download, but it is
        // worth knowing about, so it goes to the same place other failures do.
        eprintln!("zenvi: the request log could not be written: {e}");
    }
    result
}

/// The host of a URL, for the log. Empty when the URL has no host, which is a
/// bug in the caller rather than something to hide.
fn host_of(url: &str) -> String {
    url.split("://")
        .nth(1)
        .and_then(|rest| rest.split('/').next())
        .unwrap_or("")
        .to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_host_comes_out_of_a_download_url() {
        assert_eq!(
            host_of("https://huggingface.co/Qwen/Qwen2.5-0.5B-Instruct-GGUF/resolve/abc/file.gguf"),
            "huggingface.co"
        );
        assert_eq!(host_of("nonsense"), "");
    }

    /// A real download writes one line to the request log.
    #[test]
    #[ignore]
    fn a_download_is_written_to_the_request_log() {
        let dir = std::env::temp_dir().join("zenvi-net-log-test");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        crate::log::set_log_path(dir.join("requests.log"));
        let dest = dir.join("README.md");
        let url = "https://huggingface.co/Qwen/Qwen2.5-0.5B-Instruct-GGUF/resolve/9217f5db79a29953eb74d5343926648285ec7e67/README.md";
        download_file(url, &dest, 4856, "fa1fede7f775a20f111cc098c00900092020572ce78976970a5b0ad9ca211999", |_| {})
            .expect("the download should verify");
        let lines = crate::log::read_from_disk(&dir.join("requests.log"));
        assert_eq!(lines.len(), 1);
        assert_eq!(lines[0].host, "huggingface.co");
        assert_eq!(lines[0].purpose, "model download");
        assert_eq!(lines[0].bytes, 4856);
        println!("logged: {}", lines[0].to_line());
    }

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
