/// A YARN holds at most this many bytes (1 MiB), so doubling one in a loop stops before memory does.
pub(crate) const YARN_BYTES: usize = 1 << 20;

/// What `:o` writes: the bell (BEL, U+0007).
pub(crate) const BELL: u8 = 0x07;
