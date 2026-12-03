pub(crate) mod eval;
pub(crate) mod lex;

/// Blocks, expressions and interpolations nest at most this deep, so a hostile program cannot exhaust the stack.
pub(crate) const NEST_DEPTH: usize = 128;

/// The bytes lci reads as a UTF-8 byte order mark: it tests each of the first three alone and prints them.
pub(crate) const BOM: [u8; 3] = [0xef, 0xbb, 0xbf];
pub(crate) mod value;
