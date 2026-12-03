/// Error correction levels in table order (L, M, Q, H) and the two bits the format information gives each.
pub(crate) const LEVEL_BITS: [u32; 4] = [1, 0, 3, 2];

/// The BCH generator of the format information's (15, 5) code (Annex C).
pub(crate) const FORMAT_GENERATOR: u32 = 0x537;

/// The mask `XOR`ed onto the format information so it is never all light (Annex C).
pub(crate) const FORMAT_MASK: u32 = 0x5412;

/// The BCH generator of the version information's (18, 6) code (Annex D).
pub(crate) const VERSION_GENERATOR: u32 = 0x1F25;

/// Bits of the format information: 5 data bits (level and mask) and 10 check bits.
pub(crate) const FORMAT_BITS: usize = 15;

/// Data bits of the format information.
pub(crate) const FORMAT_DATA_BITS: u32 = 5;

/// Check bits of the format information's BCH code.
pub(crate) const FORMAT_CHECK_BITS: u32 = 10;

/// Bits of the mask pattern's number, the low end of the format information's data.
pub(crate) const MASK_BITS: u32 = 3;

/// The row and column the format information runs along beside the top-left finder pattern.
pub(crate) const FORMAT_LINE: usize = 8;

/// Where the format information's first copy lies, bit by bit (figure 25): up the column beside the top-left finder,
/// skipping the timing row, then left along its row, skipping the timing column.
pub(crate) const FORMAT_FIRST_COPY: [(usize, usize); FORMAT_BITS] = [
    (8, 0),
    (8, 1),
    (8, 2),
    (8, 3),
    (8, 4),
    (8, 5),
    (8, 7),
    (8, 8),
    (7, 8),
    (5, 8),
    (4, 8),
    (3, 8),
    (2, 8),
    (1, 8),
    (0, 8),
];

/// The format information's second copy: its first this many bits along the row under the top-right finder.
pub(crate) const FORMAT_SPLIT: usize = 8;

/// Bits of the version information: 6 data bits and 12 check bits.
pub(crate) const VERSION_BITS: usize = 18;

/// Check bits of the version information's BCH code.
pub(crate) const VERSION_CHECK_BITS: u32 = 12;

/// The version information is a block 3 modules across and 6 long beside a finder pattern (figure 27).
pub(crate) const VERSION_BLOCK_WIDTH: usize = 3;

/// The long side of the version information's block.
pub(crate) const VERSION_BLOCK_LONG: usize = 6;

/// The version block starts this many modules before the far edge.
pub(crate) const VERSION_BLOCK_OFFSET: usize = 11;

/// One more alignment pattern along each axis every this many versions (Annex E).
pub(crate) const ALIGNMENT_GROUP: usize = 7;

/// The one version whose alignment patterns are not spaced by Nayuki's formula, and its spacing.
pub(crate) const ALIGNMENT_ODD_VERSION: usize = 32;

/// The spacing of version 32's alignment patterns.
pub(crate) const ALIGNMENT_ODD_STEP: usize = 26;

/// Modules in a codeword.
pub(crate) const CODEWORD_BITS: usize = 8;

/// The mask patterns of table 10: whether pattern `i` inverts the module at (x, y).
pub(crate) const MASKS: [fn(usize, usize) -> bool; 8] = [
    |x, y| (x + y).is_multiple_of(2),
    |_, y| y.is_multiple_of(2),
    |x, _| x.is_multiple_of(3),
    |x, y| (x + y).is_multiple_of(3),
    |x, y| (x / 3 + y / 2).is_multiple_of(2),
    |x, y| x * y % 2 + x * y % 3 == 0,
    |x, y| (x * y % 2 + x * y % 3).is_multiple_of(2),
    |x, y| ((x + y) % 2 + x * y % 3).is_multiple_of(2),
];

/// The most bit errors a format or version codeword may carry and still be read (both codes correct three).
pub(crate) const MAX_DISTANCE: u32 = 3;

/// A finder pattern with its separator and format area spans this many modules from its corner.
pub(crate) const FINDER_AREA: usize = 9;

/// The row and column of the timing patterns.
pub(crate) const TIMING: usize = 6;

/// Versions from this one on carry version information.
pub(crate) const VERSIONED: usize = 7;

/// The size of version 0, were there one: version `v` is `17 + 4v` modules across.
pub(crate) const BASE_SIZE: usize = 17;

/// Modules added along each side per version.
pub(crate) const GROWTH: usize = 4;

/// The largest version of the standard.
pub const MAX_VERSION: usize = 40;
