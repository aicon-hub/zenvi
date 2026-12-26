//! The model catalogue and the RAM recommendation.
//!
//! A download is only offered after the user sees its size, licence and RAM
//! need, and the file is only used once its SHA-256 matches the pinned value.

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

#[derive(Debug, Clone, PartialEq)]
pub struct ModelEntry {
    pub id: &'static str,
    pub family: &'static str,
    pub params_b: f32,
    pub quant: &'static str,
    pub size_bytes: u64,
    pub ram_needed_mb: u32,
    pub licence: Licence,
    pub format: Format,
    /// Pinned revision, so a download cannot drift.
    pub revision: &'static str,
    /// Lower-case hex SHA-256 of the file.
    pub sha256: &'static str,
    pub supports_tools: bool,
    pub vision: bool,
    /// Language codes the model is worth recommending for.
    pub languages: &'static [&'static str],
}

pub const CATALOGUE: &[ModelEntry] = &[
    ModelEntry {
        id: "qwen2.5-0.5b-instruct-q4_k_m",
        family: "Qwen2.5",
        params_b: 0.5,
        quant: "Q4_K_M",
        size_bytes: 398_000_000,
        ram_needed_mb: 900,
        licence: Licence::Apache2,
        format: Format::Gguf,
        revision: "pinned-at-download",
        sha256: "",
        supports_tools: false,
        vision: false,
        languages: &["en", "ml", "hi"],
    },
    ModelEntry {
        id: "qwen2.5-1.5b-instruct-q4_k_m",
        family: "Qwen2.5",
        params_b: 1.5,
        quant: "Q4_K_M",
        size_bytes: 1_100_000_000,
        ram_needed_mb: 1_900,
        licence: Licence::Apache2,
        format: Format::Gguf,
        revision: "pinned-at-download",
        sha256: "",
        supports_tools: true,
        vision: false,
        languages: &["en", "ml", "hi"],
    },
    ModelEntry {
        id: "qwen2.5-3b-instruct-q4_k_m",
        family: "Qwen2.5",
        params_b: 3.0,
        quant: "Q4_K_M",
        size_bytes: 2_000_000_000,
        ram_needed_mb: 3_200,
        licence: Licence::Apache2,
        format: Format::Gguf,
        revision: "pinned-at-download",
        sha256: "",
        supports_tools: true,
        vision: false,
        languages: &["en", "ml", "hi"],
    },
    ModelEntry {
        id: "qwen2.5-7b-instruct-q4_k_m",
        family: "Qwen2.5",
        params_b: 7.0,
        quant: "Q4_K_M",
        size_bytes: 4_700_000_000,
        ram_needed_mb: 7_000,
        licence: Licence::Apache2,
        format: Format::Gguf,
        revision: "pinned-at-download",
        sha256: "",
        supports_tools: true,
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_six_gigabyte_phone_gets_small_models_first() {
        // Roughly 2.5 GB is what a 6 GB phone can spare for a model.
        let fits = recommend(2500, "en");
        assert!(!fits.is_empty());
        assert!(fits.iter().all(|m| m.ram_needed_mb <= 2500));
        // Largest that fits comes first.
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
}
