/// Blocks nest at most this deep, so a hostile program cannot exhaust the stack while parsing or running.
pub(crate) const NEST_DEPTH: usize = 128;
pub(crate) mod parse;
