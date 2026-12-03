//! The IR's JSON as S-expressions (the `sexpr` stage), read by `void-render` and by Guile.
//!
//! One value has one spelling, so writing what was read gives the same bytes:
//!
//! | JSON | S-expression |
//! |---|---|
//! | `null`, `true`, `false` | `null`, `#t`, `#f` |
//! | an integer | its decimal digits, `-` before a negative one; no leading zero, no `-0` |
//! | a string | `"..."`; `\"`, `\\`, and `\xhh` (Guile's two-digit escape) for a control character |
//! | an array | `(vec v ...)` |
//! | an object | `(obj ("key" v) ...)`, keys in byte order, each once |
//!
//! Tokens are separated by one space, with none after `(` or before `)`. The IR has no fractional numbers,
//! so one is refused, and lists nest at most `SEXPR_DEPTH` deep (E30). Errors carry a kind and a
//! position, never the input. Pure: no I/O, clock or environment.

use crate::constants::HEX_RADIX;

pub mod constants;
mod read;
mod write;

pub use read::{ReadError, ReadKind, from_sexpr};
pub use write::{WriteError, to_sexpr};

/// The deepest an array or object may nest; the outermost one is at depth 1.
const MAX_DEPTH: usize = {
    assert!(constants::SEXPR_DEPTH <= usize::MAX as u64);
    #[expect(clippy::cast_possible_truncation, reason = "the assert above proves it fits")]
    let depth = constants::SEXPR_DEPTH as usize;
    depth
};

/// The symbols of the encoding.
const NULL: &str = "null";
const TRUE: &str = "#t";
const FALSE: &str = "#f";
const VEC: &str = "vec";
const OBJ: &str = "obj";

/// The hex digits of a `\xhh` escape, and their base.
const HEX_DIGITS: usize = 2;

/// A string character written as `\xhh`: the ASCII control characters.
fn needs_hex(c: char) -> bool {
    c.is_ascii_control()
}
