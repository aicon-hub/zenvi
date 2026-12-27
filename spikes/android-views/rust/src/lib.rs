//! The Rust core, reached from the test app across JNI.
//!
//! The only job here is to be honest about text: Android hands over UTF-16,
//! this converts it to a Rust string and back, and any loss shows up as a
//! difference on the screen. A lossy conversion is deliberately not used,
//! because a lossy conversion would hide exactly the fault the test is for.

use std::os::raw::c_long;

/// Converts UTF-16 in, to a Rust string, and back out as UTF-16.
///
/// Returns the number of units written, or the negative number needed when
/// `out` is too small or null, or -1 when the input is not valid UTF-16.
///
/// # Safety
/// `units` must point at `len` readable units; `out` must point at `cap`
/// writable units or be null.
#[no_mangle]
pub unsafe extern "C" fn zenvi_roundtrip(
    units: *const u16,
    len: usize,
    out: *mut u16,
    cap: usize,
) -> c_long {
    if units.is_null() || len == 0 {
        return 0;
    }
    let slice = std::slice::from_raw_parts(units, len);
    let text = match String::from_utf16(slice) {
        Ok(t) => t,
        Err(_) => return -1,
    };
    let encoded: Vec<u16> = text.encode_utf16().collect();
    if out.is_null() || cap < encoded.len() {
        return -(encoded.len() as c_long);
    }
    std::ptr::copy_nonoverlapping(encoded.as_ptr(), out, encoded.len());
    encoded.len() as c_long
}

#[cfg(test)]
mod tests {
    use super::*;

    fn roundtrip(s: &str) -> String {
        let units: Vec<u16> = s.encode_utf16().collect();
        let mut out = vec![0u16; units.len() + 8];
        let n = unsafe { zenvi_roundtrip(units.as_ptr(), units.len(), out.as_mut_ptr(), out.len()) };
        assert!(n > 0, "round trip failed with {n}");
        String::from_utf16(&out[..n as usize]).unwrap()
    }

    #[test]
    fn malayalam_survives_the_round_trip() {
        let s = "എന്റെ ഫോണിൽ എല്ലാം ഓടണം";
        assert_eq!(roundtrip(s), s);
    }

    #[test]
    fn arabic_survives_the_round_trip() {
        let s = "كل شيء يعمل على الهاتف";
        assert_eq!(roundtrip(s), s);
    }

    #[test]
    fn a_word_is_not_cut_mid_character() {
        // Combining marks and a zero-width joiner, the characters a naive
        // byte-wise bridge would separate.
        let s = "क्षि‍തി";
        assert_eq!(roundtrip(s), s);
        assert_eq!(roundtrip(s).chars().count(), s.chars().count());
    }

    #[test]
    fn a_small_buffer_asks_for_the_size_instead_of_truncating() {
        let units: Vec<u16> = "മലയാളം".encode_utf16().collect();
        let mut out = [0u16; 2];
        let n = unsafe { zenvi_roundtrip(units.as_ptr(), units.len(), out.as_mut_ptr(), out.len()) };
        assert_eq!(n, -(units.len() as c_long));
    }
}
