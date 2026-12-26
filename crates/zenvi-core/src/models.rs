//! The model catalogue and the RAM recommendation.
//!
//! Every entry carries the repository, the pinned revision, the file names and
//! a SHA-256 per file, so a download is checked against a value fixed here and
//! not against whatever the host happens to serve today. The checksums come
//! from the publisher's own file metadata, not from a guess.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Licence {
    Apache2,
    Mit,
    /// Weights with their own terms, which the user must accept in the app.
    Custom(&'static str),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Format {
    Gguf,
    Safetensors,
}

/// One file of a model. Larger models are published in parts, and every part
/// has its own checksum, so a half-downloaded model cannot pass as whole.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ModelPart {
    pub filename: &'static str,
    pub size_bytes: u64,
    pub sha256: &'static str,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ModelEntry {
    pub id: &'static str,
    pub family: &'static str,
    pub params_b: f32,
    pub quant: &'static str,
    /// Hugging Face repository, for example `Qwen/Qwen2.5-1.5B-Instruct-GGUF`.
    pub repo: &'static str,
    /// Pinned commit, so a download cannot drift to a newer file.
    pub revision: &'static str,
    pub parts: &'static [ModelPart],
    pub ram_needed_mb: u32,
    pub licence: Licence,
    pub format: Format,
    pub supports_tools: bool,
    pub vision: bool,
    /// Language codes the model is worth recommending for.
    pub languages: &'static [&'static str],
}

impl ModelEntry {
    /// Total download size, summed from the parts so the number cannot drift
    /// away from the files.
    pub fn total_bytes(&self) -> u64 {
        self.parts.iter().map(|p| p.size_bytes).sum()
    }

    /// Where one part comes from. The revision is in the path, which is what
    /// makes the download reproducible.
    pub fn part_url(&self, part: &ModelPart) -> String {
        format!(
            "https://huggingface.co/{}/resolve/{}/{}",
            self.repo, self.revision, part.filename
        )
    }

    /// The name the model takes on disk, which is also what the engine is
    /// pointed at.
    pub fn local_name(&self) -> &'static str {
        self.parts.first().map(|p| p.filename).unwrap_or(self.id)
    }
}

/// Models whose licences allow this app to offer them. Qwen2.5-3B is not here:
/// its weights are non-commercial, so it cannot ship with a GPL application.
pub const CATALOGUE: &[ModelEntry] = &[
    ModelEntry {
        id: "qwen2.5-0.5b-instruct-q4_k_m",
        family: "Qwen2.5",
        params_b: 0.5,
        quant: "Q4_K_M",
        repo: "Qwen/Qwen2.5-0.5B-Instruct-GGUF",
        revision: "9217f5db79a29953eb74d5343926648285ec7e67",
        parts: &[ModelPart {
            filename: "qwen2.5-0.5b-instruct-q4_k_m.gguf",
            size_bytes: 491_400_032,
            sha256: "74a4da8c9fdbcd15bd1f6d01d621410d31c6fc00986f5eb687824e7b93d7a9db",
        }],
        ram_needed_mb: 900,
        licence: Licence::Apache2,
        format: Format::Gguf,
        supports_tools: false,
        vision: false,
        languages: &["en", "ml", "hi"],
    },
    ModelEntry {
        id: "qwen2.5-1.5b-instruct-q4_k_m",
        family: "Qwen2.5",
        params_b: 1.5,
        quant: "Q4_K_M",
        repo: "Qwen/Qwen2.5-1.5B-Instruct-GGUF",
        revision: "91cad51170dc346986eccefdc2dd33a9da36ead9",
        parts: &[ModelPart {
            filename: "qwen2.5-1.5b-instruct-q4_k_m.gguf",
            size_bytes: 1_117_320_736,
            sha256: "6a1a2eb6d15622bf3c96857206351ba97e1af16c30d7a74ee38970e434e9407e",
        }],
        ram_needed_mb: 2_100,
        licence: Licence::Apache2,
        format: Format::Gguf,
        supports_tools: false,
        vision: false,
        languages: &["en", "ml", "hi"],
    },
    ModelEntry {
        id: "qwen2.5-7b-instruct-q4_k_m",
        family: "Qwen2.5",
        params_b: 7.0,
        quant: "Q4_K_M",
        repo: "Qwen/Qwen2.5-7B-Instruct-GGUF",
        revision: "bb5d59e06d9551d752d08b292a50eb208b07ab1f",
        parts: &[
            ModelPart {
                filename: "qwen2.5-7b-instruct-q4_k_m-00001-of-00002.gguf",
                size_bytes: 3_993_201_344,
                sha256: "dfce12e3862a5283ccfb88221b48480e58745165de856439950d0f22590580db",
            },
            ModelPart {
                filename: "qwen2.5-7b-instruct-q4_k_m-00002-of-00002.gguf",
                size_bytes: 689_872_288,
                sha256: "539cf93f78e887edea1c04e2d7d8cdaca9d01dae9c9025bcb8accbe29df3d72a",
            },
        ],
        ram_needed_mb: 6_500,
        licence: Licence::Apache2,
        format: Format::Gguf,
        supports_tools: false,
        vision: false,
        languages: &["en", "ml", "hi"],
    },
];

/// Models that fit in the memory the device can spare, largest first.
///
/// `available_mb` is what the device can actually give the model, not the total
/// RAM, because the phone has to keep running the rest of itself.
pub fn recommend(available_mb: u32, language: &str) -> Vec<&'static ModelEntry> {
    let mut fits: Vec<&ModelEntry> = CATALOGUE
        .iter()
        .filter(|m| m.ram_needed_mb <= available_mb)
        .filter(|m| m.languages.iter().any(|l| *l == language))
        .collect();
    fits.sort_by(|a, b| b.ram_needed_mb.cmp(&a.ram_needed_mb));
    fits
}

/// Checks the format is one we accept before a download starts.
pub fn accepted_format(m: &ModelEntry) -> bool {
    matches!(m.format, Format::Gguf | Format::Safetensors)
}

/// A download is only usable when the checksum matches the pinned one.
pub fn checksum_matches(expected: &str, actual: &str) -> bool {
    !expected.is_empty() && expected.eq_ignore_ascii_case(actual)
}

/// True when every part has a pinned checksum of the right shape, so no entry
/// can offer a download nothing would verify.
pub fn all_parts_pinned(m: &ModelEntry) -> bool {
    !m.parts.is_empty()
        && m.parts.iter().all(|p| {
            p.sha256.len() == 64 && p.sha256.chars().all(|c| c.is_ascii_hexdigit()) && p.size_bytes > 0
        })
}

/// A size in words, rounded the way a person reads it. Kept decimal because
/// download sizes are quoted in decimal by the sites that serve them.
pub fn human_bytes(bytes: u64) -> String {
    const MB: f64 = 1_000_000.0;
    const GB: f64 = 1_000_000_000.0;
    let b = bytes as f64;
    if b >= GB {
        format!("{:.1} GB", b / GB)
    } else if b >= MB {
        format!("{:.0} MB", b / MB)
    } else {
        format!("{bytes} bytes")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_six_gigabyte_phone_gets_small_models_first() {
        // Roughly 2.5 GB is what a 6 GB phone can spare for a model.
        let fits = recommend(2500, "en");
        assert!(!fits.is_empty());
        assert!(fits.iter().all(|m| m.ram_needed_mb <= 2500));
        assert_eq!(fits[0].params_b, 1.5);
    }

    #[test]
    fn a_sixteen_gigabyte_laptop_can_get_the_seven_b() {
        let fits = recommend(12_000, "en");
        assert_eq!(fits[0].params_b, 7.0);
    }

    #[test]
    fn no_model_fits_on_a_tiny_device() {
        assert!(recommend(300, "en").is_empty());
    }

    #[test]
    fn malayalam_filter_keeps_only_models_listed_for_it() {
        let fits = recommend(12_000, "ml");
        assert!(fits.iter().all(|m| m.languages.contains(&"ml")));
    }

    #[test]
    fn an_empty_checksum_is_never_a_match() {
        assert!(!checksum_matches("", "abc"));
        assert!(!checksum_matches("", ""));
        assert!(checksum_matches("ABC", "abc"));
    }

    #[test]
    fn only_gguf_and_safetensors_are_accepted() {
        for m in CATALOGUE {
            assert!(accepted_format(m));
        }
    }

    #[test]
    fn every_offered_model_has_a_pinned_checksum_for_every_part() {
        for m in CATALOGUE {
            assert!(all_parts_pinned(m), "{} has an unpinned part", m.id);
        }
    }

    #[test]
    fn no_offered_model_has_a_non_commercial_licence() {
        for m in CATALOGUE {
            assert!(
                matches!(m.licence, Licence::Apache2 | Licence::Mit),
                "{} is not offered under a licence this app can use",
                m.id
            );
        }
    }

    #[test]
    fn the_total_size_is_the_sum_of_the_parts() {
        let seven = CATALOGUE.iter().find(|m| m.params_b == 7.0).unwrap();
        assert_eq!(seven.parts.len(), 2);
        assert_eq!(seven.total_bytes(), 3_993_201_344 + 689_872_288);
    }

    #[test]
    fn sizes_read_the_way_a_download_page_quotes_them() {
        assert_eq!(human_bytes(491_400_032), "491 MB");
        assert_eq!(human_bytes(3_993_201_344), "4.0 GB");
        assert_eq!(human_bytes(999), "999 bytes");
    }

    #[test]
    fn a_download_url_carries_the_pinned_revision() {
        let m = &CATALOGUE[0];
        let url = m.part_url(&m.parts[0]);
        assert!(url.starts_with("https://huggingface.co/"));
        assert!(url.contains(m.revision));
        assert!(url.ends_with(m.parts[0].filename));
    }
}
