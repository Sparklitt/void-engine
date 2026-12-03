//! Source text to tokens, as the Emojicode 1.0 grammar spells them: emoji keywords, string literals with `❌` escapes
//! and `🧲` interpolation, decimal integers and plain identifiers. Whitespace only separates.

use void_stage::RunError;

/// The variation selector some keywords carry (`❗️`, `➡️`, `🖍️`); the grammar allows it after them.
const VS16: char = '\u{FE0F}';

/// One token.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Tok {
    /// 🏁 the start flag.
    Flag,
    /// 🍇 a block opens.
    Open,
    /// 🍉 a block closes.
    Close,
    /// 😀 print a line.
    Grin,
    /// ❗ a call's arguments end.
    Bang,
    /// ➡ assign the value on the left to the name on the right.
    Arrow,
    /// 🖍 mutable.
    Crayon,
    /// 🆕 new (after 🖍: a declaration).
    New,
    /// 🔂 for each.
    ForIn,
    /// 🔁 repeat while.
    While,
    /// 🍿 a collection literal opens.
    Popcorn,
    /// 🍆 a collection literal closes.
    Eggplant,
    /// 👍 and 👎.
    Bool(bool),
    Str(Vec<Part>),
    Int(i64),
    Ident(String),
}

/// A piece of a string literal: text, or a `🧲` interpolation of a name or an integer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Part {
    Text(String),
    Var(String, usize),
    Int(i64),
}

pub(crate) fn error(kind: &'static str, at: usize) -> RunError {
    RunError::Program { kind, at: Some(at) }
}

/// The tokens of `src`, each with its byte offset.
pub(crate) fn tokens(src: &str) -> Result<Vec<(Tok, usize)>, RunError> {
    let mut lx = Lexer { src, pos: 0 };
    let mut out = Vec::new();
    while let Some((c, at)) = lx.next() {
        let tok = match c {
            ' ' | '\t' | '\n' | '\r' => continue,
            '💭' => {
                lx.comment(at)?;
                continue;
            }
            '🏁' => Tok::Flag,
            '🍇' => Tok::Open,
            '🍉' => Tok::Close,
            '😀' => Tok::Grin,
            '❗' => lx.selector(Tok::Bang),
            '➡' => lx.selector(Tok::Arrow),
            '🖍' => lx.selector(Tok::Crayon),
            '🆕' => Tok::New,
            '🔂' => Tok::ForIn,
            '🔁' => Tok::While,
            '🍿' => Tok::Popcorn,
            '🍆' => Tok::Eggplant,
            '👍' => Tok::Bool(true),
            '👎' => Tok::Bool(false),
            '🔤' => Tok::Str(lx.string(at)?),
            '0'..='9' => Tok::Int(lx.integer(at)?),
            c if ident_start(c) => Tok::Ident(lx.ident(at)),
            _ => return Err(error("unsupported", at)),
        };
        out.push((tok, at));
    }
    Ok(out)
}

/// A name starts with an ASCII letter or `_`; the language allows more, this subset no more.
fn ident_start(c: char) -> bool {
    c.is_ascii_alphabetic() || c == '_'
}

fn ident_char(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_' || c == '-'
}

struct Lexer<'a> {
    src: &'a str,
    pos: usize,
}

impl Lexer<'_> {
    fn next(&mut self) -> Option<(char, usize)> {
        let c = self.src[self.pos..].chars().next()?;
        let at = self.pos;
        self.pos += c.len_utf8();
        Some((c, at))
    }

    fn peek(&self) -> Option<char> {
        self.src[self.pos..].chars().next()
    }

    /// Skips the variation selector after a keyword that may carry one.
    fn selector(&mut self, tok: Tok) -> Tok {
        if self.peek() == Some(VS16) {
            self.pos += VS16.len_utf8();
        }
        tok
    }

    /// After `💭`: to the end of the line, or with `🔜` to the next `🔚💭`.
    fn comment(&mut self, at: usize) -> Result<(), RunError> {
        if self.peek() == Some('🔜') {
            let close = "🔚💭";
            let end = self.src[self.pos..].find(close).ok_or(error("unclosed-comment", at))?;
            self.pos += end + close.len();
        } else {
            self.pos = self.src[self.pos..].find('\n').map_or(self.src.len(), |n| self.pos + n);
        }
        Ok(())
    }

    /// After the opening `🔤`: text, `❌` escapes and `🧲` interpolations up to the closing `🔤`.
    fn string(&mut self, at: usize) -> Result<Vec<Part>, RunError> {
        let mut parts = Vec::new();
        let mut text = String::new();
        loop {
            let (c, here) = self.next().ok_or(error("unclosed-string", at))?;
            match c {
                '🔤' => break,
                '❌' => {
                    let (e, _) = self.next().ok_or(error("unclosed-string", at))?;
                    text.push(match e {
                        '❌' | '🔤' | '🧲' => e,
                        'n' => '\n',
                        't' => '\t',
                        'r' => '\r',
                        'e' => '\u{1B}',
                        _ => return Err(error("escape", here)),
                    });
                }
                '🧲' => {
                    if !text.is_empty() {
                        parts.push(Part::Text(std::mem::take(&mut text)));
                    }
                    parts.push(self.interpolation(here)?);
                }
                _ => text.push(c),
            }
        }
        if !text.is_empty() || parts.is_empty() {
            parts.push(Part::Text(text));
        }
        Ok(parts)
    }

    /// Between two `🧲`: a name or an integer (the language allows any expression; this subset no more).
    fn interpolation(&mut self, at: usize) -> Result<Part, RunError> {
        let start = self.pos;
        let part = match self.next() {
            Some((c @ '0'..='9', _)) => {
                self.pos -= c.len_utf8();
                Part::Int(self.integer(start)?)
            }
            Some((c, _)) if ident_start(c) => Part::Var(self.ident(start), start),
            _ => return Err(error("interpolation", at)),
        };
        match self.next() {
            Some(('🧲', _)) => Ok(part),
            _ => Err(error("interpolation", at)),
        }
    }

    fn integer(&mut self, at: usize) -> Result<i64, RunError> {
        let end = self.src[self.pos..]
            .find(|c: char| !c.is_ascii_digit())
            .map_or(self.src.len(), |n| self.pos + n);
        let digits = &self.src[at..end];
        self.pos = end;
        digits.parse().map_err(|_| error("overflow", at))
    }

    fn ident(&mut self, at: usize) -> String {
        let end = self.src[self.pos..]
            .find(|c: char| !ident_char(c))
            .map_or(self.src.len(), |n| self.pos + n);
        self.pos = end;
        self.src[at..end].to_owned()
    }
}
