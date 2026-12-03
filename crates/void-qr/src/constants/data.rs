/// The alphanumeric mode's 45 characters, by value.
pub(crate) const ALPHANUMERIC: &[u8; 45] = b"0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZ $%*+-./:";

/// The terminator's mode indicator (table 2).
pub(crate) const TERMINATOR: u32 = 0;

/// The numeric mode's indicator (table 2).
pub(crate) const NUMERIC: u32 = 1;

/// The alphanumeric mode's indicator (table 2).
pub(crate) const ALPHA: u32 = 2;

/// The byte mode's indicator (table 2).
pub(crate) const BYTE: u32 = 4;

/// Bits of the mode indicator, and of the character count by mode and version range (table 3: versions 1-9,
/// 10-26, 27-40).
pub(crate) const MODE_BITS: usize = 4;

/// Bits of the character count by mode (numeric, alphanumeric, byte) and version range (table 3).
pub(crate) const COUNT_BITS: [[usize; 3]; 3] = [[10, 12, 14], [9, 11, 13], [8, 16, 16]];

/// The last versions of the first two version ranges of table 3.
pub(crate) const RANGE_ENDS: [usize; 2] = [9, 26];

/// Numeric digits in a full group, and the bits for a group of three, two and one digits.
pub(crate) const DIGIT_GROUP: usize = 3;

/// Bits for a group of none, one, two and three numeric digits.
pub(crate) const DIGIT_BITS: [usize; 4] = [0, 4, 7, 10];

/// Alphanumeric characters in a full pair, and the bits for a pair and a single one.
pub(crate) const PAIR_BITS: usize = 11;

/// Bits for a single alphanumeric character.
pub(crate) const SINGLE_BITS: usize = 6;

/// Bits in a byte: a byte segment's character, and a codeword.
pub(crate) const BYTE_BITS: usize = 8;

/// The number base of numeric segments.
pub(crate) const DECIMAL: u32 = 10;
