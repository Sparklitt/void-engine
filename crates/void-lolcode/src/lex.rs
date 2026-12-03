//! Bytes to lexemes, as lci 0.11.2's `scanBuffer` cuts them: a comma is a soft newline, `!`, `?` and `'Z` stand
//! alone, `...` or `…` before a newline joins two lines, `BTW` and `OBTW`…`TLDR` are comments, a string runs to a
//! quote not escaped by `:`. The order of the checks is lci's, so a comma after a space is a lexeme of its own.

use crate::constants::lex::{FORM_FEED, VERTICAL_TAB};
use void_stage::RunError;

/// One lexeme: its bytes and the offset of its first byte.
#[derive(Clone, Debug)]
pub struct Lexeme<'s> {
    pub image: &'s [u8],
    pub at: usize,
}

/// The newline lexeme, whatever ended the line.
pub const NEWLINE: &[u8] = b"\n";
/// The end of the program.
pub const END: &[u8] = b"$";
/// The ellipsis that joins lines, in UTF-8 (U+2026).
const ELLIPSIS: &[u8] = "\u{2026}".as_bytes();
const DOTS: &[u8] = b"...";
const APOSTROPHE_Z: &[u8] = b"'Z";

pub fn error(kind: &'static str, at: usize) -> RunError {
    RunError::Program { kind, at: Some(at) }
}

/// C's `isspace` in the C locale.
fn space(b: u8) -> bool {
    matches!(b, b' ' | b'\t' | b'\n' | VERTICAL_TAB | FORM_FEED | b'\r')
}

pub fn lexemes(src: &[u8]) -> Result<Vec<Lexeme<'_>>, RunError> {
    let mut out: Vec<Lexeme<'_>> = Vec::new();
    let mut p = 0;
    let at = |p: usize| src.get(p).copied().unwrap_or(0);
    let from = |p: usize| src.get(p..).unwrap_or_default();
    while p < src.len() {
        if let Some(len) = punctuation(from(p)) {
            let image = if at(p) == b',' { NEWLINE } else { &src[p..p + len] };
            out.push(Lexeme { image, at: p });
            p += len;
            continue;
        }
        p = blanks(src, p, &mut out);
        if let Some(len) = join(from(p)) {
            p += len;
            let mut q = p;
            while space(at(q)) {
                if matches!(at(q), b'\r' | b'\n') {
                    return Err(error("empty-continuation", q));
                }
                q += 1;
            }
            continue;
        }
        let after_newline = out.last().is_none_or(|l| l.image == NEWLINE);
        if after_newline && from(p).starts_with(b"OBTW") {
            p = long_comment(src, p)?;
            continue;
        }
        if from(p).starts_with(b"BTW") {
            while !matches!(at(p), 0 | b'\r' | b'\n') {
                p += 1;
            }
            continue;
        }
        if at(p) == 0 {
            break;
        }
        let len = if at(p) == b'"' { string(src, p)? } else { word(src, p) };
        out.push(Lexeme {
            image: &src[p..p + len],
            at: p,
        });
        p += len;
    }
    out.push(Lexeme {
        image: END,
        at: src.len(),
    });
    Ok(out)
}

/// The length of what stands alone at the start of `s`: a comma (a newline), `!`, `?` or `'Z`.
fn punctuation(s: &[u8]) -> Option<usize> {
    match s.first() {
        Some(b',' | b'!' | b'?') => Some(1),
        _ if s.starts_with(APOSTROPHE_Z) => Some(APOSTROPHE_Z.len()),
        _ => None,
    }
}

/// Skips the blanks at `p`, adding a newline lexeme for each line end (`\r\n`, `\r` or `\n`); returns where they end.
fn blanks<'s>(src: &'s [u8], mut p: usize, out: &mut Vec<Lexeme<'s>>) -> usize {
    while src.get(p).is_some_and(|&b| space(b)) {
        if src.get(p..).is_some_and(|s| s.starts_with(b"\r\n")) {
            p += 1;
        }
        if matches!(src.get(p), Some(b'\r' | b'\n')) {
            out.push(Lexeme { image: NEWLINE, at: p });
        }
        p += 1;
    }
    p
}

/// The length of a line join (an ellipsis and the newline after it) at the start of `s`.
fn join(s: &[u8]) -> Option<usize> {
    [ELLIPSIS, DOTS].iter().find_map(|e| {
        let rest = s.strip_prefix(*e)?;
        [&b"\r\n"[..], b"\r", b"\n"]
            .iter()
            .find(|nl| rest.starts_with(nl))
            .map(|nl| e.len() + nl.len())
    })
}

/// Skips `OBTW` … `TLDR`; what follows `TLDR` on its line must be blanks, then a newline or a comma.
fn long_comment(src: &[u8], start: usize) -> Result<usize, RunError> {
    let body = start + b"OBTW".len();
    let end = src
        .get(body..)
        .and_then(|s| s.windows(b"TLDR".len()).position(|w| w == b"TLDR"))
        .ok_or_else(|| error("unterminated-comment", start))?;
    let mut p = body + end + b"TLDR".len();
    while src.get(p).is_some_and(|&b| space(b) && b != b'\r' && b != b'\n') {
        p += 1;
    }
    match src.get(p) {
        Some(b',' | b'\r' | b'\n') => Ok(p),
        _ => Err(error("comment-end", p)),
    }
}

/// Whether a token may end before `s`: the end, a blank, a comma, `!`, `?`, `'Z` or an ellipsis.
fn delimits(s: &[u8]) -> bool {
    match s.first() {
        None | Some(0) => true,
        Some(&b) => {
            space(b)
                || b == b','
                || b == b'!'
                || b == b'?'
                || s.starts_with(APOSTROPHE_Z)
                || s.starts_with(DOTS)
                || s.starts_with(ELLIPSIS)
        }
    }
}

/// The length of the string lexeme at `p` (a quote): to the first quote not escaped by a single `:`.
fn string(src: &[u8], p: usize) -> Result<usize, RunError> {
    let at = |i: usize| src.get(p + i).copied().unwrap_or(0);
    let mut len = 1;
    loop {
        let c = at(len);
        let open = c != 0 && c != b'\r' && c != b'\n' && c != b'"';
        let escaped = c == b'"' && at(len - 1) == b':' && (len < 2 || at(len - 2) != b':');
        if !(open || escaped) {
            break;
        }
        len += 1;
    }
    if at(len) == b'"' {
        len += 1;
    }
    if delimits(src.get(p + len..).unwrap_or_default()) {
        Ok(len)
    } else {
        Err(error("token-delimiter", p + len))
    }
}

/// The length of the word at `p`: up to the next delimiter, at least one byte.
fn word(src: &[u8], p: usize) -> usize {
    let mut len = 1;
    while !delimits(src.get(p + len..).unwrap_or_default()) {
        len += 1;
    }
    len
}
