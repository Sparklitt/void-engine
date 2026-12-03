//! Omgrofl's keywords as the reference (`omgrofl.Globals` of `OlegSmelov/omgrofl-interpreter` 6c62162) spells them:
//! matched in any case, except the two a `4` line matches exactly (`FOR_IS`, `TO`). Never shown to a person.

pub const END: &[u8] = b"brb";
pub const COMMENT: &[u8] = b"w00t";
pub const LOOP: &[u8] = b"rtfm";
pub const FOR: &[u8] = b"4";
/// `iz` in a `4` line, matched case and all.
pub const FOR_IS: &[u8] = b"iz";
/// `2` in a `4` line.
pub const TO: &[u8] = b"2";
pub const BREAK: &[u8] = b"tldr";
pub const PRINT: &[u8] = b"rofl";
pub const READ: &[u8] = b"stfw";
pub const EXIT: &[u8] = b"stfu";
pub const SLEEP: &[u8] = b"afk";
pub const INCREMENT: &[u8] = b"lmao";
pub const DECREMENT: &[u8] = b"roflmao";
pub const IF: &[u8] = b"wtf";
pub const PUSH: &[u8] = b"n00b";
pub const POP: &[u8] = b"l33t";
pub const DEQUEUE: &[u8] = b"haxor";
pub const IS: &[u8] = b"iz";
pub const NOT: &[u8] = b"nope";
pub const EQUALS: &[u8] = b"liek";
pub const GREATER: &[u8] = b"uber";
/// `x to /dev/null` clears x.
pub const CLEAR_TO: &[u8] = b"to";
pub const CLEAR_SINK: &[u8] = b"/dev/null";
/// A first line starting with this is skipped.
pub const SHEBANG: &[u8] = b"#!";
