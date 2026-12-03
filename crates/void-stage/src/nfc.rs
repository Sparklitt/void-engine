//! E19: a source in another Unicode normalization than NFC is refused. Without the normalization tables (a
//! dependency), this refuses every character from the blocks where NFC composes or replaces text: combining marks,
//! conjoining Hangul jamo, CJK compatibility ideographs and the singletons NFC maps elsewhere. That is stricter than
//! NFC (a lone combining mark may be valid NFC) and covers the scripts our sources use: ASCII, CJK and emoji.

use crate::constants::nfc::REFUSED;

/// `Err` with the byte offset of the first refused character.
///
/// # Errors
/// The offset, when `text` holds a character from [`REFUSED`].
pub fn check(text: &str) -> Result<(), usize> {
    match text
        .char_indices()
        .find(|(_, c)| REFUSED.iter().any(|r| r.contains(&u32::from(*c))))
    {
        Some((at, _)) => Err(at),
        None => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::check;

    #[test]
    fn refuses_what_nfc_would_change() {
        assert_eq!(check("cafe\u{301}"), Err(4));
        assert_eq!(check("\u{F900}"), Err(0));
        assert_eq!(check("\u{212B}"), Err(0));
        assert_eq!(check("\u{1100}\u{1161}"), Err(0));
    }

    #[test]
    fn keeps_nfc_text() {
        assert_eq!(check("吾有一言。曰「「問天地好在。」」。書之。 café 🐉"), Ok(()));
    }
}
