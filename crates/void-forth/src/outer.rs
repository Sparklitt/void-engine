//! The outer interpreter: reads the program word by word, runs each word or compiles it into a definition.

use void_stage::{Budget, Ran, RunError};

use crate::compile::{COMPILE_ONLY, Def};
use crate::inner::{Flow, Instr};
use crate::prims::{PRIMS, Prim};
use crate::words::Machine;
use crate::{CELL_BYTES, fault};

/// What a dictionary entry does when run.
#[derive(Clone, Copy, Debug)]
pub enum Word {
    Prim(Prim),
    /// A definition starting at this index of the compiled code.
    Colon(usize),
    Constant(i64),
    /// A variable or `create`d word: pushes its data-space address.
    Address(i64),
}

pub struct Entry {
    name: Vec<u8>,
    pub word: Word,
    /// A definition being compiled cannot be found by name yet (`recurse` reaches it).
    pub(crate) hidden: bool,
}

pub struct Vm<'p> {
    pub m: Machine,
    pub dict: Vec<Entry>,
    pub code: Vec<Instr>,
    /// The program offset each compiled instruction came from, for errors.
    pub at: Vec<usize>,
    pub(crate) def: Option<Def>,
    pub(crate) src: &'p [u8],
    pub(crate) pos: usize,
    /// Where the word being interpreted starts.
    pub(crate) word_at: usize,
}

/// Runs `program` to its end or `bye`.
pub fn run(program: &[u8], budget: Budget) -> Result<Ran, RunError> {
    let mut f = Vm {
        m: Machine::new(budget),
        dict: PRIMS
            .iter()
            .map(|&(name, p)| Entry {
                name: name.as_bytes().to_vec(),
                word: Word::Prim(p),
                hidden: false,
            })
            .collect(),
        code: Vec::new(),
        at: Vec::new(),
        def: None,
        src: program,
        pos: 0,
        word_at: 0,
    };
    while let Some((word, at)) = f.next_word() {
        f.m.meter.step()?;
        f.word_at = at;
        match f.interpret(&word).map_err(|e| locate(e, at))? {
            Flow::Go => {}
            Flow::Bye => break,
        }
    }
    if let Some(def) = f.def {
        return Err(RunError::Program {
            kind: "unterminated-definition",
            at: Some(def.at),
        });
    }
    Ok(f.m.meter.finish())
}

/// Gives an error raised without a position the program offset `at`.
pub fn locate(e: RunError, at: usize) -> RunError {
    match e {
        RunError::Program { kind, at: None } => RunError::Program { kind, at: Some(at) },
        e => e,
    }
}

impl Vm<'_> {
    /// The next word, lowercased (names are case-insensitive), and its offset.
    fn next_word(&mut self) -> Option<(Vec<u8>, usize)> {
        while self.src.get(self.pos).is_some_and(u8::is_ascii_whitespace) {
            self.pos += 1;
        }
        let start = self.pos;
        while self.src.get(self.pos).is_some_and(|b| !b.is_ascii_whitespace()) {
            self.pos += 1;
        }
        (self.pos > start).then(|| (self.src[start..self.pos].to_ascii_lowercase(), start))
    }

    /// The text after the one blank that ends the current word, up to `end`, which is consumed.
    pub(crate) fn parse_until(&mut self, end: u8) -> Result<&[u8], RunError> {
        let start = (self.pos + 1).min(self.src.len());
        let len = self.src[start..]
            .iter()
            .position(|&b| b == end)
            .ok_or_else(|| fault("unterminated-text"))?;
        self.pos = start + len + 1;
        Ok(&self.src[start..start + len])
    }

    /// The next word, which a defining or quoting word needs.
    pub(crate) fn name(&mut self) -> Result<Vec<u8>, RunError> {
        self.next_word().map(|(w, _)| w).ok_or_else(|| fault("missing-name"))
    }

    pub(crate) fn find(&self, name: &[u8]) -> Result<usize, RunError> {
        self.dict
            .iter()
            .rposition(|e| !e.hidden && e.name == name)
            .ok_or_else(|| fault("undefined-word"))
    }

    fn define(&mut self, word: Word) -> Result<(), RunError> {
        let name = self.name()?;
        self.dict.push(Entry {
            name,
            word,
            hidden: false,
        });
        Ok(())
    }

    fn compiling(&self) -> bool {
        self.def.is_some()
    }

    pub(crate) fn emit(&mut self, instr: Instr) {
        self.code.push(instr);
        self.at.push(self.word_at);
    }

    fn interpret(&mut self, word: &[u8]) -> Result<Flow, RunError> {
        if self.special(word)? {
            return Ok(Flow::Go);
        }
        if let Ok(xt) = self.find(word) {
            if self.compiling() {
                self.emit(Instr::Call(xt));
                return Ok(Flow::Go);
            }
            if matches!(self.dict[xt].word, Word::Prim(p) if p.compile_only()) {
                return Err(fault("compile-only"));
            }
            return self.execute(xt);
        }
        let n = number(word)?;
        if self.compiling() {
            self.emit(Instr::Lit(n));
            Ok(())
        } else {
            self.m.push(n)
        }
        .map(|()| Flow::Go)
    }

    /// The words that parse the program or build definitions; false when `word` is none of them.
    fn special(&mut self, word: &[u8]) -> Result<bool, RunError> {
        match word {
            b"(" => self.parse_until(b')').map(drop)?,
            b"\\" => {
                let rest = &self.src[self.pos..];
                self.pos += rest.iter().position(|&b| b == b'\n').unwrap_or(rest.len());
            }
            b".\"" => {
                let text = self.parse_until(b'"')?.to_vec();
                if self.compiling() {
                    self.literal_text(&text)?;
                    self.emit(Instr::Call(prim_xt(Prim::Type)?));
                } else {
                    self.m.meter.emit(&text)?;
                }
            }
            b"s\"" => {
                let text = self.parse_until(b'"')?.to_vec();
                if self.compiling() {
                    self.literal_text(&text)?;
                } else {
                    let (addr, len) = self.m.store(&text)?;
                    self.m.push(addr)?;
                    self.m.push(len)?;
                }
            }
            _ if self.compiling() => return self.compile_word(word),
            _ => return self.interpret_word(word),
        }
        Ok(true)
    }

    fn literal_text(&mut self, text: &[u8]) -> Result<(), RunError> {
        let (addr, len) = self.m.store(text)?;
        self.emit(Instr::Lit(addr));
        self.emit(Instr::Lit(len));
        Ok(())
    }

    /// Defining and quoting words, outside a definition.
    fn interpret_word(&mut self, word: &[u8]) -> Result<bool, RunError> {
        match word {
            b":" => {
                let at = self.word_at;
                let name = self.name()?;
                self.dict.push(Entry {
                    name,
                    word: Word::Colon(self.code.len()),
                    hidden: true,
                });
                self.def = Some(Def {
                    entry: self.dict.len() - 1,
                    at,
                    ctl: Vec::new(),
                });
            }
            b"constant" => {
                let v = self.m.pop()?;
                self.define(Word::Constant(v))?;
            }
            b"variable" => {
                let at = self.m.allot(CELL_BYTES)?;
                self.define(Word::Address(i64::try_from(at).map_err(|_| fault("internal"))?))?;
            }
            b"create" => {
                let here = i64::try_from(self.m.memory.len()).map_err(|_| fault("internal"))?;
                self.define(Word::Address(here))?;
            }
            b"'" => {
                let name = self.name()?;
                let xt = self.find(&name)?;
                self.m.push(i64::try_from(xt).map_err(|_| fault("internal"))?)?;
            }
            b"char" => {
                let name = self.name()?;
                self.m.push(first_char(&name)?)?;
            }
            _ if COMPILE_ONLY.contains(&word) => return Err(fault("compile-only")),
            _ => return Ok(false),
        }
        Ok(true)
    }
}

/// The execution token of primitive `p`: the dictionary starts with `PRIMS`, so a redefinition never shadows it.
pub(crate) fn prim_xt(p: Prim) -> Result<usize, RunError> {
    PRIMS.iter().position(|&(_, q)| q == p).ok_or_else(|| fault("internal"))
}

/// The character `char` and `[char]` push: only ASCII, where a byte and a code point agree (gforth pushes the code
/// point of a longer UTF-8 character).
pub(crate) fn first_char(name: &[u8]) -> Result<i64, RunError> {
    name.first()
        .filter(|b| b.is_ascii())
        .map(|&b| i64::from(b))
        .ok_or_else(|| fault("char-range"))
}

/// A decimal number, with an optional leading minus: the only numbers this interpreter reads.
fn number(word: &[u8]) -> Result<i64, RunError> {
    let digits = word.strip_prefix(b"-").unwrap_or(word);
    if digits.is_empty() || !digits.iter().all(u8::is_ascii_digit) {
        return Err(fault("undefined-word"));
    }
    std::str::from_utf8(word)
        .ok()
        .and_then(|s| s.parse().ok())
        .ok_or_else(|| fault("number-range"))
}
