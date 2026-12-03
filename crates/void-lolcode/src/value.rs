//! Values and lci 0.11.2's casts. A YARN keeps its bytes as written: escapes and `:{var}` are expanded each time
//! it is cast to YARN (printed, smooshed, `MAEK`), with the variables in scope then, as lci does.

use crate::constants::value::{BELL, YARN_BYTES};
use void_stage::RunError;

use crate::ast::Type;
use crate::eval::Machine;
use crate::lex::error;
use crate::token;

/// What interpolation names to read the implicit variable.
const IT_NAME: &[u8] = b"IT";

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Value {
    Noob,
    Troof(bool),
    Numbr(i64),
    /// The bytes as written, escapes and interpolations not yet expanded.
    Yarn(Vec<u8>),
    /// A function: an index into the program's functions.
    Func(usize),
}

pub fn yarn(bytes: Vec<u8>, at: usize) -> Result<Value, RunError> {
    if bytes.len() > YARN_BYTES {
        return Err(error("yarn-size", at));
    }
    Ok(Value::Yarn(bytes))
}

impl Machine<'_, '_> {
    /// A value as YARN where lci casts implicitly (printing, `SMOOSH`, interpolation): NOOB is refused.
    pub fn implicit_yarn(&mut self, v: &Value, frame: usize, at: usize, depth: usize) -> Result<Vec<u8>, RunError> {
        match v {
            Value::Noob => Err(error("noob-cast", at)),
            _ => self.explicit_yarn(v, frame, at, depth),
        }
    }

    pub fn explicit_yarn(&mut self, v: &Value, frame: usize, at: usize, depth: usize) -> Result<Vec<u8>, RunError> {
        match v {
            Value::Noob => Ok(Vec::new()),
            Value::Troof(_) => Err(error("troof-yarn", at)),
            Value::Numbr(n) => Ok(n.to_string().into_bytes()),
            Value::Yarn(raw) => self.expand(raw, frame, at, depth),
            Value::Func(_) => Err(error("func-cast", at)),
        }
    }

    /// lci's string cast: `:)` newline, `:3` carriage return, `:>` tab, `:o` bell, `:"` quote, `::` colon, `:{name}`
    /// the variable cast to YARN. `:(hex)` and `:[name]` (code points) are refused: lci writes some of them wrong.
    fn expand(&mut self, raw: &[u8], frame: usize, at: usize, depth: usize) -> Result<Vec<u8>, RunError> {
        if depth > crate::NEST_DEPTH {
            return Err(error("depth", at));
        }
        let mut out = Vec::with_capacity(raw.len());
        let mut i = 0;
        while let Some(&b) = raw.get(i) {
            let escaped = match (b, raw.get(i + 1)) {
                (b':', Some(b')')) => b'\n',
                (b':', Some(b'3')) => b'\r',
                (b':', Some(b'>')) => b'\t',
                (b':', Some(b'o')) => BELL,
                (b':', Some(b'"')) => b'"',
                (b':', Some(b':')) => b':',
                (b':', Some(b'(' | b'[')) => return Err(error("code-point", at)),
                (b':', Some(b'{')) => {
                    let name = &raw[i + 2..];
                    let len = name
                        .iter()
                        .position(|&c| c == b'}')
                        .ok_or_else(|| error("interpolation", at))?;
                    let name = &name[..len];
                    let value = if name == IT_NAME {
                        self.frames[frame].it.clone()
                    } else {
                        self.lookup(name, frame)
                            .cloned()
                            .ok_or_else(|| error("undeclared", at))?
                    };
                    self.meter.step()?;
                    out.extend(self.implicit_yarn(&value, frame, at, depth + 1)?);
                    i += len + b":{}".len();
                    continue;
                }
                _ => {
                    out.push(b);
                    i += 1;
                    continue;
                }
            };
            out.push(escaped);
            i += 2;
        }
        if out.len() > YARN_BYTES {
            return Err(error("yarn-size", at));
        }
        Ok(out)
    }

    /// lci's TROOF cast; a YARN is expanded first only when it interpolates.
    pub fn explicit_troof(&mut self, v: &Value, frame: usize, at: usize) -> Result<bool, RunError> {
        match v {
            Value::Noob => Ok(false),
            Value::Troof(b) => Ok(*b),
            Value::Numbr(n) => Ok(*n != 0),
            Value::Yarn(raw) if interpolates(raw) => Ok(!self.expand(raw, frame, at, 0)?.is_empty()),
            Value::Yarn(raw) => Ok(!raw.is_empty()),
            Value::Func(_) => Err(error("func-cast", at)),
        }
    }

    /// A condition (`O RLY?`, `MEBBE`, a loop guard, `NOT`): lci reads a NUMBR as a C `int`, so one outside its
    /// range is refused rather than truncated.
    pub fn truth(&mut self, v: &Value, frame: usize, at: usize) -> Result<bool, RunError> {
        match v {
            Value::Numbr(n) => i32::try_from(*n).map(|n| n != 0).map_err(|_| error("truth-width", at)),
            _ => self.explicit_troof(v, frame, at),
        }
    }

    /// An operand of `BOTH OF` and friends: lci combines NUMBRs bit by bit, so only 0 and 1 mean what they say.
    pub fn logic_operand(&mut self, v: &Value, frame: usize, at: usize) -> Result<bool, RunError> {
        match v {
            Value::Numbr(0) => Ok(false),
            Value::Numbr(1) => Ok(true),
            Value::Numbr(_) => Err(error("truth-width", at)),
            _ => self.explicit_troof(v, frame, at),
        }
    }

    pub fn explicit_numbr(&mut self, v: &Value, frame: usize, at: usize) -> Result<i64, RunError> {
        match v {
            Value::Noob => Ok(0),
            Value::Troof(b) => Ok(i64::from(*b)),
            Value::Numbr(n) => Ok(*n),
            Value::Yarn(raw) => self.yarn_numbr(raw, frame, at),
            Value::Func(_) => Err(error("func-cast", at)),
        }
    }

    /// A YARN read as a NUMBR: only a plain decimal; C's `%lli` would read a leading zero as octal and stop at the
    /// first byte it cannot use.
    fn yarn_numbr(&mut self, raw: &[u8], frame: usize, at: usize) -> Result<i64, RunError> {
        let text = if interpolates(raw) {
            self.expand(raw, frame, at, 0)?
        } else {
            raw.to_vec()
        };
        token::numbr(&text).ok_or_else(|| error("yarn-numbr", at))
    }

    /// An arithmetic operand: a YARN with a point would be a NUMBAR, refused (no floats here).
    pub fn arith_operand(&mut self, v: &Value, frame: usize, at: usize) -> Result<i64, RunError> {
        match v {
            Value::Noob => Err(error("noob-cast", at)),
            Value::Yarn(raw) => {
                let text = self.expand(raw, frame, at, 0)?;
                if text.contains(&b'.') {
                    return Err(error("numbar", at));
                }
                self.yarn_numbr(&text, frame, at)
            }
            Value::Func(_) => Err(error("func-operand", at)),
            _ => self.explicit_numbr(v, frame, at),
        }
    }

    pub fn cast(&mut self, v: &Value, ty: Type, frame: usize, at: usize) -> Result<Value, RunError> {
        Ok(match ty {
            Type::Noob => Value::Noob,
            Type::Troof => Value::Troof(self.explicit_troof(v, frame, at)?),
            Type::Numbr => Value::Numbr(self.explicit_numbr(v, frame, at)?),
            Type::Yarn => Value::Yarn(self.explicit_yarn(v, frame, at, 0)?),
        })
    }
}

fn interpolates(raw: &[u8]) -> bool {
    raw.windows(2).any(|w| w == b":{")
}
