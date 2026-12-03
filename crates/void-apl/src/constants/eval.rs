/// GNU APL's default print width; a printed line longer than `⎕PW` is refused rather than wrapped.
pub(crate) const DEFAULT_PW: i64 = 80;

/// Groups and calls nest at most this deep together (a call reads at least one group), so the host's stack never
/// runs out: 128 levels fit a 2 MiB thread in a debug build (`tests/published.rs`).
pub(crate) const DEPTH: usize = 128;
