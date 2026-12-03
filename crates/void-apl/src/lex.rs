//! Splits a program into lines of tokens. `⍝` starts a comment to the end of the line; `⋄` and a line end
//! separate statements (a dfn's braces may span lines).

use crate::constants::lex::RADIX;
use void_stage::RunError;

use crate::array::HIGH_MINUS;

/// One token and the byte offset it starts at.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Token {
    pub tok: Tok,
    pub at: usize,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Tok {
    Num(i64),
    Str(String),
    Name(String),
    /// A system name: `⎕` alone or `⎕PW`, `⎕UCS`.
    Quad(String),
    Prim(char),
    Op(char),
    Assign,
    Open,
    Close,
    BrackOpen,
    BrackClose,
    Semi,
    BraceOpen,
    BraceClose,
    Alpha,
    Omega,
    Del,
    /// `⋄` or the end of a line.
    End,
}

/// The primitive functions this interpreter knows.
pub const PRIMS: &str = "+-×÷|⌈⌊*=≠<≤>≥∧∨~⍳⍴,⌽⍉↑↓⊤⊥∊⍕≢⊂⊃⍋⍒?";
/// The operators: reduce, scan, each, and the `∘.` and `.` of outer and inner product.
pub const OPS: &str = "/\\¨.∘";
const QUAD: char = '⎕';
const COMMENT: char = '⍝';
const QUOTE: char = '\'';

pub fn tokens(src: &str) -> Result<Vec<Token>, RunError> {
    let mut out = Vec::new();
    let mut it = src.char_indices().peekable();
    while let Some((at, c)) = it.next() {
        let tok = match c {
            '\n' | '⋄' => Tok::End,
            COMMENT => {
                while it.next_if(|(_, c)| *c != '\n').is_some() {}
                continue;
            }
            c if c.is_whitespace() => continue,
            QUOTE => Tok::Str(string(&mut it, at)?),
            c if c.is_ascii_digit() || c == HIGH_MINUS => Tok::Num(number(c, &mut it, at)?),
            c if is_name(c) => {
                let mut name = c.to_string();
                while let Some((_, c)) = it.next_if(|(_, c)| is_name(*c) || c.is_ascii_digit()) {
                    name.push(c);
                }
                Tok::Name(name)
            }
            QUAD => {
                let mut name = String::new();
                while let Some((_, c)) = it.next_if(|(_, c)| c.is_ascii_alphabetic()) {
                    name.push(c.to_ascii_uppercase());
                }
                Tok::Quad(name)
            }
            // A dfn guard: GNU APL refuses it in a script, so this does too.
            ':' => return Err(at_error("guard", at)),
            '←' => Tok::Assign,
            '(' => Tok::Open,
            ')' => Tok::Close,
            '[' => Tok::BrackOpen,
            ']' => Tok::BrackClose,
            ';' => Tok::Semi,
            '{' => Tok::BraceOpen,
            '}' => Tok::BraceClose,
            '⍺' => Tok::Alpha,
            '⍵' => Tok::Omega,
            '∇' => Tok::Del,
            c if PRIMS.contains(c) => Tok::Prim(c),
            c if OPS.contains(c) => Tok::Op(c),
            _ => return Err(at_error("unknown-glyph", at)),
        };
        out.push(Token { tok, at });
    }
    Ok(out)
}

fn is_name(c: char) -> bool {
    c.is_ascii_alphabetic() || c == '_' || c == '∆'
}

fn string(it: &mut std::iter::Peekable<std::str::CharIndices<'_>>, at: usize) -> Result<String, RunError> {
    let mut s = String::new();
    loop {
        match it.next() {
            Some((_, QUOTE)) if it.next_if(|(_, c)| *c == QUOTE).is_some() => s.push(QUOTE),
            Some((_, QUOTE)) => return Ok(s),
            Some((_, '\n')) | None => return Err(at_error("unclosed-string", at)),
            Some((_, c)) => s.push(c),
        }
    }
}

/// An integer; a decimal point or an exponent is refused.
fn number(first: char, it: &mut std::iter::Peekable<std::str::CharIndices<'_>>, at: usize) -> Result<i64, RunError> {
    let negative = first == HIGH_MINUS;
    let mut n: i64 = 0;
    let mut digits = 0;
    let mut push = |c: char| -> Result<(), RunError> {
        let d = i64::from(c.to_digit(RADIX).unwrap_or(0));
        n = n
            .checked_mul(i64::from(RADIX))
            .and_then(|n| n.checked_add(d))
            .ok_or(at_error("overflow", at))?;
        digits += 1;
        Ok(())
    };
    if !negative {
        push(first)?;
    }
    while let Some((_, c)) = it.next_if(|(_, c)| c.is_ascii_digit()) {
        push(c)?;
    }
    if digits == 0 {
        return Err(at_error("number", at));
    }
    if it.peek().is_some_and(|(_, c)| matches!(c, 'E' | 'e' | 'J' | 'j'))
        || it.clone().next().is_some_and(|(_, c)| c == '.')
            && it.clone().nth(1).is_some_and(|(_, c)| c.is_ascii_digit())
    {
        return Err(at_error("not-an-integer", at));
    }
    Ok(if negative { -n } else { n })
}

pub fn at_error(kind: &'static str, at: usize) -> RunError {
    RunError::Program { kind, at: Some(at) }
}
