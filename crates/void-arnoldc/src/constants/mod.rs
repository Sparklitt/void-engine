pub(crate) mod check;

/// Blocks nest at most this deep in a program, and calls and blocks together while it runs, so a hostile program
/// cannot exhaust the stack.
pub(crate) const NEST_DEPTH: usize = 128;

/// Calls and blocks together nest at most this deep while a program runs.
pub(crate) const RUN_DEPTH: usize = 128;

/// The largest program run: it keeps every method's bytecode, which the jar writes about 1.25 bytes for each byte
/// of source at most, below the class file's 64 KiB per method.
pub(crate) const PROGRAM_BYTES: usize = 32 * 1024;
pub(crate) mod run;
