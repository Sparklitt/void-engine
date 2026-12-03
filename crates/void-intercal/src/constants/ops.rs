/// The largest value a 16-bit (spot or tail) variable holds.
pub(crate) const MAX_SMALL: u32 = 0xffff;

/// Bits in a 16-bit and in a 32-bit value.
pub(crate) const SMALL_BITS: u32 = 16;

/// Bits in a 32-bit value.
pub(crate) const LARGE_BITS: u32 = 32;

/// `butcher`'s tables: for each decimal digit, how many numerals and which columns of the equivalents.
pub(crate) const TRANS: [&[usize]; 10] = [
    &[],
    &[0],
    &[0, 0],
    &[0, 0, 0],
    &[1, 2],
    &[2],
    &[2, 1],
    &[2, 1, 1],
    &[2, 1, 1, 1],
    &[1, 3],
];

/// The numerals per decimal place (four columns, as `butcher` needs), and which carry an overbar.
pub(crate) const EQUIV: [&[u8; 4]; 10] = [
    b"IIVX", b"XXLC", b"CCDM", b"MIVX", b"XXLC", b"CCDM", b"Mivx", b"xxlc", b"ccdm", b"mivx",
];

/// Which numerals of each decimal place in [`EQUIV`] carry an overbar (marked with a non-blank byte).
pub(crate) const OVERBAR: [&[u8; 4]; 10] = [
    b"    ", b"    ", b"    ", b" ___", b"____", b"____", b"_   ", b"    ", b"    ", b" ___",
];

/// The base of the places.
pub(crate) const DECIMAL: u32 = 10;

/// The English digit names `WRITE IN` reads (C-INTERCAL also reads several other languages; not here).
pub(crate) const DIGITS: [(&str, u32); 12] = [
    ("OH", 0),
    ("ZERO", 0),
    ("ONE", 1),
    ("TWO", 2),
    ("THREE", 3),
    ("FOUR", 4),
    ("FIVE", 5),
    ("SIX", 6),
    ("SEVEN", 7),
    ("EIGHT", 8),
    ("NINE", 9),
    ("NINER", 9),
];
