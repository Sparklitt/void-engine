pub(crate) mod data;
pub(crate) mod grid;

/// A finder pattern is this many modules wide.
pub(crate) const FINDER: usize = 7;

/// A pixel darker than this (0 to 255) is a dark module; one more transparent than this is light.
pub(crate) const THRESHOLD: u32 = 128;

/// Luma weights per mille (ITU-R BT.601), summing to 1000.
pub(crate) const LUMA: [u32; 3] = [299, 587, 114];

/// The sum of [`LUMA`]: a luma in per mille of full white.
pub(crate) const PER_MILLE: u32 = 1000;
pub(crate) mod rs;
pub(crate) mod tables;

/// Bytes of an RGB pixel.
pub(crate) const RGB: usize = 3;

/// Bytes of an RGBA pixel.
pub(crate) const RGBA: usize = 4;
