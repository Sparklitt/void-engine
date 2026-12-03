//! A statement's tokens grouped into units: a parenthesised group, a dfn's braces and an index's brackets each
//! become one unit, so the right-to-left reading in `eval` steps over them whole.

use std::rc::Rc;

use void_stage::RunError;

use crate::lex::{Tok, Token, at_error};

#[derive(Clone, Debug)]
pub enum Unit {
    Tok(Token),
    Group(Vec<Token>, usize),
    Dfn(Rc<Vec<Token>>, usize),
    /// `[i;j]`: one token list per axis, empty where the axis is elided.
    Index(Vec<Vec<Token>>, usize),
}

impl Unit {
    pub fn at(&self) -> usize {
        match self {
            Unit::Tok(t) => t.at,
            Unit::Group(_, at) | Unit::Dfn(_, at) | Unit::Index(_, at) => *at,
        }
    }

    pub fn tok(&self) -> Option<&Tok> {
        match self {
            Unit::Tok(t) => Some(&t.tok),
            _ => None,
        }
    }
}

/// Splits `toks` into statements at `⋄` and line ends outside braces.
pub fn statements(toks: &[Token]) -> Vec<&[Token]> {
    let mut out = Vec::new();
    let (mut depth, mut start) = (0_usize, 0);
    for (i, t) in toks.iter().enumerate() {
        match t.tok {
            Tok::BraceOpen => depth += 1,
            Tok::BraceClose => depth = depth.saturating_sub(1),
            Tok::End if depth == 0 => {
                out.push(&toks[start..i]);
                start = i + 1;
            }
            _ => {}
        }
    }
    out.push(&toks[start..]);
    out.into_iter().filter(|s| !s.is_empty()).collect()
}

pub fn units(toks: &[Token]) -> Result<Vec<Unit>, RunError> {
    let mut out = Vec::new();
    let mut i = 0;
    while i < toks.len() {
        let t = &toks[i];
        let close = |open: &Tok, close: &Tok| -> Result<usize, RunError> {
            let mut depth = 0_usize;
            for (j, u) in toks.iter().enumerate().skip(i) {
                if &u.tok == open {
                    depth += 1;
                } else if &u.tok == close {
                    depth -= 1;
                    if depth == 0 {
                        return Ok(j);
                    }
                }
            }
            Err(at_error("unbalanced", t.at))
        };
        let (unit, next) = match t.tok {
            Tok::Open => {
                let j = close(&Tok::Open, &Tok::Close)?;
                (Unit::Group(toks[i + 1..j].to_vec(), t.at), j)
            }
            Tok::BraceOpen => {
                let j = close(&Tok::BraceOpen, &Tok::BraceClose)?;
                (Unit::Dfn(Rc::new(toks[i + 1..j].to_vec()), t.at), j)
            }
            Tok::BrackOpen => {
                let j = close(&Tok::BrackOpen, &Tok::BrackClose)?;
                let axes = toks[i + 1..j]
                    .split(|u| u.tok == Tok::Semi)
                    .map(<[Token]>::to_vec)
                    .collect();
                (Unit::Index(axes, t.at), j)
            }
            Tok::Close | Tok::BraceClose | Tok::BrackClose | Tok::Semi | Tok::End => {
                return Err(at_error("unbalanced", t.at));
            }
            _ => (Unit::Tok(t.clone()), i),
        };
        out.push(unit);
        i = next + 1;
    }
    Ok(out)
}
