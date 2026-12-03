/// Expressions, blocks and calls being run nest at most this deep, so a runaway recursion stops with an error
/// before it exhausts the host's stack (a debug build needs about 7 KiB a level: under 1 MiB, half a test thread).
pub(crate) const RUN_DEPTH: usize = 128;
