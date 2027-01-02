//! Languages Zenvi ships with, and how sure we are about each one.
//!
//! A language is `Tested` only after the interface, chat and voice have been
//! run in it. Everything else is `Beta` and the UI says so.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    Tested,
    Beta,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Language {
    pub code: &'static str,
    pub english_name: &'static str,
    pub native_name: &'static str,
    pub rtl: bool,
    pub status: Status,
}

pub const CATALOGUE: &[Language] = &[
    Language { code: "en", english_name: "English", native_name: "English", rtl: false, status: Status::Tested },
    Language { code: "ml", english_name: "Malayalam", native_name: "മലയാളം", rtl: false, status: Status::Beta },
    Language { code: "hi", english_name: "Hindi", native_name: "हिन्दी", rtl: false, status: Status::Beta },
    Language { code: "ta", english_name: "Tamil", native_name: "தமிழ்", rtl: false, status: Status::Beta },
    Language { code: "ar", english_name: "Arabic", native_name: "العربية", rtl: true, status: Status::Beta },
    Language { code: "ur", english_name: "Urdu", native_name: "اردو", rtl: true, status: Status::Beta },
    Language { code: "he", english_name: "Hebrew", native_name: "עברית", rtl: true, status: Status::Beta },
    Language { code: "es", english_name: "Spanish", native_name: "Español", rtl: false, status: Status::Beta },
    Language { code: "fr", english_name: "French", native_name: "Français", rtl: false, status: Status::Beta },
    Language { code: "de", english_name: "German", native_name: "Deutsch", rtl: false, status: Status::Beta },
    Language { code: "pt", english_name: "Portuguese", native_name: "Português", rtl: false, status: Status::Beta },
    Language { code: "ja", english_name: "Japanese", native_name: "日本語", rtl: false, status: Status::Beta },
    Language { code: "zh", english_name: "Chinese", native_name: "中文", rtl: false, status: Status::Beta },
];

/// The languages a person can actually use in this build: the script is drawn
/// correctly and there are words to draw. Both halves matter. Hindi's script
/// draws correctly but there are no Hindi strings yet, so offering it would
/// hand a Hindi speaker an English interface with nothing saying why. The
/// right-to-left languages fail the first half: the text layout has no
/// bidirectional ordering and no Arabic shaping. The others are in the
/// catalogue for later; a name in a list is a promise, and this list only
/// offers promises the build keeps.
pub const DRAWABLE: &[&str] = &["en", "ml"];

/// Whether the interface can draw this language's own name.
pub fn is_drawable(code: &str) -> bool {
    DRAWABLE.iter().any(|c| c.eq_ignore_ascii_case(code))
}

/// Finds a language by its primary subtag, so "ml-IN" and "ml" both work.
pub fn by_code(tag: &str) -> Option<&'static Language> {
    let primary = tag.split(['-', '_']).next().unwrap_or(tag);
    CATALOGUE.iter().find(|l| l.code.eq_ignore_ascii_case(primary))
}

/// Suggests a language from the device locale. Falls back to English, which is
/// a suggestion the user can change on the first screen.
pub fn suggest(device_locale: &str) -> &'static Language {
    by_code(device_locale).unwrap_or(&CATALOGUE[0])
}

pub fn is_rtl(code: &str) -> bool {
    by_code(code).map(|l| l.rtl).unwrap_or(false)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn device_locale_with_region_resolves() {
        assert_eq!(by_code("ml-IN").map(|l| l.code), Some("ml"));
        assert_eq!(by_code("en_GB").map(|l| l.code), Some("en"));
    }

    #[test]
    fn unknown_locale_falls_back_to_english() {
        assert_eq!(suggest("xx-YY").code, "en");
    }

    #[test]
    fn right_to_left_is_marked() {
        assert!(is_rtl("ar"));
        assert!(is_rtl("he"));
        assert!(!is_rtl("ml"));
    }

    #[test]
    fn only_english_is_tested_so_far() {
        // Nothing else has been run in the app yet, so nothing else may claim it.
        let tested: Vec<_> = CATALOGUE.iter().filter(|l| l.status == Status::Tested).collect();
        assert_eq!(tested.len(), 1);
        assert_eq!(tested[0].code, "en");
    }

    #[test]
    fn every_language_has_a_native_name() {
        for l in CATALOGUE {
            assert!(!l.native_name.is_empty(), "{} has no native name", l.code);
        }
    }
}
