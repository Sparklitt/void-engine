//! S-expressions to JSON, accepting only the spelling `to_sexpr` writes.

use serde_json::{Map, Value};

use crate::{FALSE, HEX_DIGITS, HEX_RADIX, MAX_DEPTH, NULL, OBJ, TRUE, VEC, needs_hex};

/// Why some text is not an IR S-expression: what went wrong and the byte offset where.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ReadError {
    /// What went wrong.
    pub kind: ReadKind,
    /// The byte offset in the text.
    pub at: usize,
}

/// The kinds of [`ReadError`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReadKind {
    /// The text stops inside a value.
    End,
    /// A byte that cannot start or continue the value here, extra whitespace included.
    Unexpected,
    /// An atom that is none of `null`, `#t`, `#f` or an integer, or a list head other than `vec` or `obj`.
    UnknownAtom,
    /// A leading zero, `-0`, or an integer outside 64 bits.
    BadInteger,
    /// A backslash not followed by `"`, `\` or `x` and two lowercase hex digits of a control character.
    BadEscape,
    /// A control character written raw inside a string.
    RawControl,
    /// An object key not after the previous one in byte order (a repeated key included).
    KeyOrder,
    /// Arrays or objects nested deeper than `SEXPR_DEPTH` (E30).
    TooDeep,
    /// Bytes after the value.
    Trailing,
}

/// Reads one value written in the crate's spelling, with nothing after it.
///
/// # Errors
/// [`ReadError`] at the first byte that breaks the spelling.
pub fn from_sexpr(text: &str) -> Result<Value, ReadError> {
    let mut r = Reader {
        src: text.as_bytes(),
        pos: 0,
    };
    let value = r.value(0)?;
    if r.pos < r.src.len() {
        return Err(r.fail(ReadKind::Trailing));
    }
    Ok(value)
}

struct Reader<'a> {
    src: &'a [u8],
    pos: usize,
}

impl Reader<'_> {
    fn fail(&self, kind: ReadKind) -> ReadError {
        ReadError { kind, at: self.pos }
    }

    fn peek(&self) -> Result<u8, ReadError> {
        self.src.get(self.pos).copied().ok_or(self.fail(ReadKind::End))
    }

    fn expect(&mut self, byte: u8) -> Result<(), ReadError> {
        if self.peek()? != byte {
            return Err(self.fail(ReadKind::Unexpected));
        }
        self.pos += 1;
        Ok(())
    }

    /// `depth` counts the arrays and objects around this value.
    fn value(&mut self, depth: usize) -> Result<Value, ReadError> {
        match self.peek()? {
            b'"' => self.string().map(Value::String),
            b'(' => self.list(depth),
            b' ' | b')' => Err(self.fail(ReadKind::Unexpected)),
            _ => self.atom(),
        }
    }

    fn list(&mut self, depth: usize) -> Result<Value, ReadError> {
        if depth >= MAX_DEPTH {
            return Err(self.fail(ReadKind::TooDeep));
        }
        self.pos += 1;
        let start = self.pos;
        let value = match self.word() {
            VEC => self.items(depth + 1)?,
            OBJ => self.entries(depth + 1)?,
            "" => return Err(self.fail(ReadKind::Unexpected)),
            _ => {
                return Err(ReadError {
                    kind: ReadKind::UnknownAtom,
                    at: start,
                });
            }
        };
        self.expect(b')')?;
        Ok(value)
    }

    fn items(&mut self, depth: usize) -> Result<Value, ReadError> {
        let mut items = Vec::new();
        while self.peek()? == b' ' {
            self.pos += 1;
            items.push(self.value(depth)?);
        }
        Ok(Value::Array(items))
    }

    fn entries(&mut self, depth: usize) -> Result<Value, ReadError> {
        let mut map = Map::new();
        let mut last: Option<String> = None;
        while self.peek()? == b' ' {
            self.pos += 1;
            self.expect(b'(')?;
            let at = self.pos;
            let key = self.string()?;
            if last.as_ref().is_some_and(|prev| *prev >= key) {
                return Err(ReadError {
                    kind: ReadKind::KeyOrder,
                    at,
                });
            }
            self.expect(b' ')?;
            let value = self.value(depth)?;
            self.expect(b')')?;
            last = Some(key.clone());
            map.insert(key, value);
        }
        Ok(Value::Object(map))
    }

    /// The bytes up to the next delimiter or the end. Cut at ASCII bytes of valid text, the slice is always whole
    /// characters; the fallback is never reached and would read as an unknown atom.
    fn word(&mut self) -> &str {
        let start = self.pos;
        while self
            .src
            .get(self.pos)
            .is_some_and(|b| !matches!(b, b' ' | b')' | b'(' | b'"'))
        {
            self.pos += 1;
        }
        std::str::from_utf8(&self.src[start..self.pos]).unwrap_or("\u{0}")
    }

    fn atom(&mut self) -> Result<Value, ReadError> {
        let start = self.pos;
        let word = self.word();
        let fail = |kind| Err(ReadError { kind, at: start });
        match word {
            NULL => Ok(Value::Null),
            TRUE => Ok(Value::Bool(true)),
            FALSE => Ok(Value::Bool(false)),
            _ => {
                let digits = word.strip_prefix('-').unwrap_or(word);
                if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
                    return fail(ReadKind::UnknownAtom);
                }
                if (digits.len() > 1 && digits.starts_with('0')) || word == "-0" {
                    return fail(ReadKind::BadInteger);
                }
                let number = if digits.len() == word.len() {
                    word.parse::<u64>().map(Value::from)
                } else {
                    word.parse::<i64>().map(Value::from)
                };
                number.or(fail(ReadKind::BadInteger))
            }
        }
    }

    fn string(&mut self) -> Result<String, ReadError> {
        self.expect(b'"')?;
        let mut out = Vec::new();
        loop {
            let b = self.peek()?;
            match b {
                b'"' => break,
                b'\\' => out.push(self.escape()?),
                _ if needs_hex(char::from(b)) => return Err(self.fail(ReadKind::RawControl)),
                _ => {
                    out.push(b);
                    self.pos += 1;
                }
            }
        }
        self.pos += 1;
        // Only whole UTF-8 sequences of valid text and ASCII bytes were copied.
        String::from_utf8(out).map_err(|_| self.fail(ReadKind::Unexpected))
    }

    fn escape(&mut self) -> Result<u8, ReadError> {
        let at = self.pos;
        let bad = Err(ReadError {
            kind: ReadKind::BadEscape,
            at,
        });
        self.pos += 1;
        let b = self.peek()?;
        self.pos += 1;
        match b {
            b'"' | b'\\' => Ok(b),
            b'x' => {
                let hex = self
                    .src
                    .get(self.pos..self.pos + HEX_DIGITS)
                    .ok_or(self.fail(ReadKind::End))?;
                if !hex.iter().all(|h| matches!(h, b'0'..=b'9' | b'a'..=b'f')) {
                    return bad;
                }
                let byte = std::str::from_utf8(hex)
                    .ok()
                    .and_then(|h| u8::from_str_radix(h, HEX_RADIX).ok());
                match byte {
                    Some(byte) if needs_hex(char::from(byte)) => {
                        self.pos += HEX_DIGITS;
                        Ok(byte)
                    }
                    _ => bad,
                }
            }
            _ => bad,
        }
    }
}

impl std::fmt::Display for ReadError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{self:?}")
    }
}

impl std::error::Error for ReadError {}
