/// How deep elements may nest, so reading cannot exhaust the stack (as `SEXPR_DEPTH` does for the IR in void-sexpr).
pub(crate) const MAX_DEPTH: usize = 128;

/// The base of a hexadecimal character reference (`&#x263A;`).
pub(crate) const HEX_RADIX: u32 = 16;
