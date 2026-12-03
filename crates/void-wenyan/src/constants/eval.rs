/// Calls nest at most this deep, so a runaway recursion is a typed error before the host's stack runs out.
pub(crate) const CALL_DEPTH: usize = 256;
