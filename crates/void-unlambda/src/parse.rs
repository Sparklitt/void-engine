//! Source to an expression tree, as the reference reads it: `` ` `` applies, every builtin is one lower-case letter or
//! a sign, `.x` and `?x` take the next character whatever it is, whitespace and `#` comments are skipped.

use void_stage::RunError;

use crate::run::{Builtin, Ex, Machine};

fn error(kind: &'static str, at: usize) -> RunError {
    RunError::Program { kind, at: Some(at) }
}

/// Reads one expression into the machine's arena and returns its index. The program must be ASCII, and nothing but
/// whitespace and comments may follow the expression (the reference ignores it; it is refused here).
pub(crate) fn program(src: &[u8], m: &mut Machine) -> Result<usize, RunError> {
    let mut pos = 0;
    // Applications still waiting for their operator (None) or their operand (Some(operator)).
    let mut open: Vec<Option<usize>> = Vec::new();
    loop {
        let (b, at) = next(src, &mut pos).ok_or(error("end-of-file", src.len()))?;
        let mut done = match b {
            b'`' => {
                open.push(None);
                continue;
            }
            b'.' | b'?' => {
                let c = *src.get(pos).ok_or(error("end-of-file", src.len()))?;
                if !c.is_ascii() {
                    return Err(error("non-ascii", pos));
                }
                pos += 1;
                let builtin = if b == b'.' { Builtin::Dot(c) } else { Builtin::Ques(c) };
                m.leaf(builtin)
            }
            _ => m.leaf(builtin(b).ok_or(error("unknown-operator", at))?),
        };
        loop {
            match open.pop() {
                None => {
                    return match next(src, &mut pos) {
                        None => Ok(done),
                        Some((_, at)) => Err(error("trailing", at)),
                    };
                }
                Some(None) => {
                    open.push(Some(done));
                    break;
                }
                Some(Some(f)) => done = m.expr(Ex::App(f, done)),
            }
        }
    }
}

/// The next byte that is not whitespace or in a comment, and its offset.
fn next(src: &[u8], pos: &mut usize) -> Option<(u8, usize)> {
    while let Some(&b) = src.get(*pos) {
        let at = *pos;
        *pos += 1;
        match b {
            b' ' | b'\t' | b'\n' | b'\r' => {}
            b'#' => {
                while src.get(*pos).is_some_and(|&c| c != b'\n') {
                    *pos += 1;
                }
            }
            _ => return Some((b, at)),
        }
    }
    None
}

fn builtin(b: u8) -> Option<Builtin> {
    Some(match b {
        b'k' => Builtin::K,
        b's' => Builtin::S,
        b'i' => Builtin::I,
        b'v' => Builtin::V,
        b'd' => Builtin::D,
        b'c' => Builtin::C,
        b'e' => Builtin::E,
        b'r' => Builtin::Dot(b'\n'),
        b'@' => Builtin::At,
        b'|' => Builtin::Pipe,
        _ => return None,
    })
}
