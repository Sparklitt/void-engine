/// The reference divides in floating point: below this every integer is exact and so is its truncated quotient.
pub(crate) const FLOAT_EXACT: u64 = 1 << 53;

/// The most bytes one character takes in UTF-8.
pub(crate) const MAX_UTF8: usize = 4;

/// The powers of `the cube of` and `the square of`.
pub(crate) const CUBE: u32 = 3;

/// The base of numbers read from the input.
pub(crate) const RADIX: i64 = 10;

/// The reference takes integer square roots as `int(math.sqrt(n))`, exact below this.
pub(crate) const ROOT_EXACT: i64 = 1 << 52;
