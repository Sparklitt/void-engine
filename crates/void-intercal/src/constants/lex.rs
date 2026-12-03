/// The first byte that is not ASCII: from here only [`SYMBOLS`] are tokens.
pub(crate) const NON_ASCII: u8 = 0x80;

/// The base of numbers in programs.
pub(crate) const RADIX: u64 = 10;

/// The `%` chances C-INTERCAL's scanner accepts: 1 to 99 (anything else stops the compiler, E017).
pub(crate) const CHANCE_LIMIT: u64 = 100;
