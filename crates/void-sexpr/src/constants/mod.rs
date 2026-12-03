//! The reader's and writer's bounds.

/// Lists and objects nest at most this deep in IR S-expressions, so reading one cannot exhaust the stack (E30);
/// `serde_json` stops JSON at the same depth.
pub const SEXPR_DEPTH: u64 = 128;

/// The number base of a `\u` escape's digits.
pub(crate) const HEX_RADIX: u32 = 16;
