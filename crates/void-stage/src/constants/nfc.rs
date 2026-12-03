use std::ops::RangeInclusive;

/// The code points refused, by block.
pub(crate) const REFUSED: [RangeInclusive<u32>; 14] = [
    0x0300..=0x036F,   // combining diacritical marks
    0x0374..=0x0374,   // Greek numeral sign, NFC: U+02B9
    0x037E..=0x037E,   // Greek question mark, NFC: ';'
    0x0387..=0x0387,   // Greek ano teleia, NFC: U+00B7
    0x1100..=0x11FF,   // Hangul jamo
    0x1AB0..=0x1AFF,   // combining diacritical marks extended
    0x1DC0..=0x1DFF,   // combining diacritical marks supplement
    0x20D0..=0x20FF,   // combining marks for symbols
    0x2126..=0x212B,   // Ohm, Kelvin and Angstrom signs, NFC: Greek and Latin letters
    0x302A..=0x302F,   // ideographic tone marks, Hangul tone marks
    0x3099..=0x309A,   // combining kana voiced sound marks
    0xF900..=0xFAFF,   // CJK compatibility ideographs
    0xFE20..=0xFE2F,   // combining half marks
    0x2F800..=0x2FA1F, // CJK compatibility ideographs supplement
];
