/// Blocks nest at most this deep, so parsing a hostile program cannot exhaust the host's stack.
pub(crate) const NEST_DEPTH: usize = 128;
