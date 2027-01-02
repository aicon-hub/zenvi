//! Whether a model can fit in this device's memory, checked before the engine
//! is asked to load it. A load that runs out of memory fails deep inside the
//! library with a message that says nothing a person can act on, so the check
//! happens first and the sentence is ours.

/// Free memory the device can hand out, in bytes, from `/proc/meminfo`.
///
/// `MemAvailable` counts memory that can be reclaimed, so it is the figure a
/// new allocation can expect, not the smaller `MemFree`. None means the file
/// could not be read or the line was not there, and then nothing is claimed.
pub fn available_bytes() -> Option<u64> {
    let text = std::fs::read_to_string("/proc/meminfo").ok()?;
    mem_available_bytes(&text)
}

/// The same reading, from the file's text, so it can be tested without a device.
pub fn mem_available_bytes(meminfo: &str) -> Option<u64> {
    for line in meminfo.lines() {
        if let Some(rest) = line.strip_prefix("MemAvailable:") {
            let mut parts = rest.split_whitespace();
            let number: u64 = parts.next()?.parse().ok()?;
            return Some(match parts.next() {
                Some("kB") => number.saturating_mul(1024),
                Some("MB") => number.saturating_mul(1024 * 1024),
                _ => number,
            });
        }
    }
    None
}

/// Whether a model file of `model_bytes` can be loaded in `available` bytes.
///
/// Deliberately generous: it refuses only when the file alone is larger than
/// everything the device can free. Refusing a model that would have worked is
/// worse than letting the library try and reporting what it said.
pub fn fits(model_bytes: u64, available: u64) -> bool {
    model_bytes <= available
}

/// The sentence the chat shows instead of starting a load that cannot work, in
/// the language the interface is speaking. The figure left out of the sentence
/// is the free memory: it moves while the person reads, so it belongs in the log.
pub fn too_big_sentence(model_bytes: u64, available: u64, language: &str) -> String {
    let line = zenvi_core::strings::Key::ModelTooBig.text(language).replace("{}", &human(model_bytes));
    format!("{line} ({} free when this was checked)", human(available))
}

/// The engine's own words for a load that ran out of memory, replaced with a
/// sentence that says what to do. The library's message stays in the log, where
/// it is evidence; the screen is where it has to be usable.
///
/// None means the message is not about memory, and then it is shown unchanged,
/// because a failure this app cannot name is better in the engine's words than
/// in a guess of ours.
pub fn plain_failure(message: &str, language: &str) -> Option<String> {
    let lower = message.to_lowercase();
    let memory = [
        "out of memory",
        "failed to allocate",
        "cannot allocate",
        "couldn't allocate",
        "bad_alloc",
        "alloc_buffer",
        "not enough memory",
        "no memory",
    ];
    if memory.iter().any(|needle| lower.contains(needle)) {
        Some(zenvi_core::strings::Key::ModelOutOfMemory.text(language).to_string())
    } else {
        None
    }
}

/// Bytes as a person reads them, rounded, because the exact figure is in the log.
pub fn human(bytes: u64) -> String {
    let gb = bytes as f64 / (1024.0 * 1024.0 * 1024.0);
    if gb >= 1.0 {
        format!("{gb:.1} GB")
    } else {
        format!("{:.0} MB", bytes as f64 / (1024.0 * 1024.0))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_available_line_is_read_in_bytes() {
        let text = "MemTotal:        8000000 kB\nMemFree:          100000 kB\nMemAvailable:    3500000 kB\n";
        assert_eq!(mem_available_bytes(text), Some(3_500_000 * 1024));
    }

    #[test]
    fn a_missing_or_odd_line_claims_nothing() {
        assert_eq!(mem_available_bytes("MemTotal: 100 kB\n"), None);
        assert_eq!(mem_available_bytes("MemAvailable: lots kB\n"), None);
        assert_eq!(mem_available_bytes(""), None);
    }

    #[test]
    fn a_model_larger_than_the_free_memory_does_not_fit() {
        assert!(fits(500, 1000));
        assert!(fits(1000, 1000), "equal fits, so the boundary does not refuse");
        assert!(!fits(1001, 1000));
    }

    #[test]
    fn an_allocation_failure_becomes_a_sentence_with_a_next_step() {
        // The messages llama.cpp actually produces when a model does not fit.
        for message in [
            "llama_model_load: error loading model: failed to allocate buffer",
            "ggml_backend_cpu_buffer_type_alloc_buffer: cannot allocate 512.00 MB",
            "std::bad_alloc",
            "not enough memory for the model",
        ] {
            let line = plain_failure(message, "en").unwrap_or_else(|| panic!("not named: {message}"));
            assert!(line.contains("ran out of memory"), "{line}");
            assert!(line.contains("smaller model"), "{line}");
        }
        let malayalam = plain_failure("std::bad_alloc", "ml").expect("named in Malayalam too");
        assert_ne!(malayalam, plain_failure("std::bad_alloc", "en").unwrap());
    }

    #[test]
    fn a_failure_that_is_not_about_memory_is_left_in_the_engines_words() {
        for message in [
            "model file not found",
            "unsupported model architecture",
            "the engine is already answering",
        ] {
            assert_eq!(plain_failure(message, "en"), None, "wrongly named: {message}");
        }
    }

    #[test]
    fn the_sentence_names_both_figures() {
        let line = too_big_sentence(5 * 1024 * 1024 * 1024, 2 * 1024 * 1024 * 1024, "en");
        assert!(line.contains("5.0 GB"), "{line}");
        assert!(line.contains("2.0 GB"), "{line}");
        assert!(line.contains("smaller model"), "{line}");
        let malayalam = too_big_sentence(5 * 1024 * 1024 * 1024, 2 * 1024 * 1024 * 1024, "ml");
        assert_ne!(malayalam, line, "the line follows the interface language");
        assert!(!malayalam.contains("Choose a smaller model"), "{malayalam}");
    }
}
