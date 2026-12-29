//! Null-terminated UTF-16 constants from `&str` constants. `w!` takes only a
//! literal, so names built from the brand with `concat!` go through `wide!`.

/// UTF-16 code units in `s`, plus the terminating null.
pub(crate) const fn len(s: &str) -> usize {
    let bytes = s.as_bytes();
    let mut i = 0;
    let mut units = 1;
    while i < bytes.len() {
        let (code, next) = decode(bytes, i);
        units += if code >= 0x10000 { 2 } else { 1 };
        i = next;
    }
    units
}

/// `s` as null-terminated UTF-16; `N` must be `len(s)`.
pub(crate) const fn encode<const N: usize>(s: &str) -> [u16; N] {
    let bytes = s.as_bytes();
    let mut out = [0u16; N];
    let mut i = 0;
    let mut o = 0;
    while i < bytes.len() {
        let (code, next) = decode(bytes, i);
        if code >= 0x10000 {
            let code = code - 0x10000;
            out[o] = 0xD800 | (code >> 10) as u16;
            out[o + 1] = 0xDC00 | (code & 0x3FF) as u16;
            o += 2;
        } else {
            out[o] = code as u16;
            o += 1;
        }
        i = next;
    }
    assert!(o + 1 == N, "wide: wrong length");
    out
}

/// The scalar value starting at `i` in valid UTF-8, and where the next starts.
const fn decode(bytes: &[u8], i: usize) -> (u32, usize) {
    let b = bytes[i] as u32;
    if b < 0x80 {
        (b, i + 1)
    } else if b < 0xE0 {
        (((b & 0x1F) << 6) | (bytes[i + 1] as u32 & 0x3F), i + 2)
    } else if b < 0xF0 {
        (
            ((b & 0x0F) << 12) | ((bytes[i + 1] as u32 & 0x3F) << 6) | (bytes[i + 2] as u32 & 0x3F),
            i + 3,
        )
    } else {
        (
            ((b & 0x07) << 18)
                | ((bytes[i + 1] as u32 & 0x3F) << 12)
                | ((bytes[i + 2] as u32 & 0x3F) << 6)
                | (bytes[i + 3] as u32 & 0x3F),
            i + 4,
        )
    }
}

/// A `PCWSTR` for a constant `&str` expression, such as
/// `wide!(concat!(haskone_brand::token!(), "TaskbarMonitor"))`.
macro_rules! wide {
    ($s:expr) => {{
        const INPUT: &str = $s;
        const OUTPUT: &[u16; $crate::wide::len(INPUT)] =
            &$crate::wide::encode::<{ $crate::wide::len(INPUT) }>(INPUT);
        ::windows::core::PCWSTR::from_raw(OUTPUT.as_ptr())
    }};
}
pub(crate) use wide;

#[cfg(test)]
mod tests {
    #[test]
    fn matches_the_literal_macro() {
        for (built, literal) in [
            (wide!("haskone"), windows::core::w!("haskone")),
            (wide!(""), windows::core::w!("")),
            (wide!("Ärger 任务 🙂"), windows::core::w!("Ärger 任务 🙂")),
        ] {
            assert_eq!(unsafe { built.as_wide() }, unsafe { literal.as_wide() });
        }
        assert_eq!(
            unsafe { wide!(concat!(haskone_brand::token!(), "TaskbarMonitor")).to_string() }
                .unwrap(),
            format!("{}TaskbarMonitor", haskone_brand::token!())
        );
    }
}
