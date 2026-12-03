//! The interpreter budgets every stage runs under.

/// An esolang program that has not halted after this many steps is stopped with a typed error (edge case E01). Ten
/// million steps run in well under a second on these interpreters, far above any realistic program.
pub const INTERPRETER_STEPS: u64 = 10_000_000;

/// A program printing more than this (1 MiB) is stopped: no fragment needs it, a runaway loop does (E02).
pub const INTERPRETER_OUTPUT_BYTES: u64 = 1_048_576;
pub(crate) mod nfc;
