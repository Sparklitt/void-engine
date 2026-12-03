//! Compiling a definition: control structures become branches, patched when they close.

use void_stage::RunError;

use crate::fault;
use crate::inner::Instr;
use crate::outer::{Vm, first_char};

/// An open control structure inside a definition: where its branches start or wait to be patched.
pub enum Ctl {
    If(usize),
    Else(usize),
    Begin(usize),
    While { begin: usize, exit: usize },
    Do { body: usize, exits: Vec<usize> },
}

/// The definition being compiled.
pub struct Def {
    pub entry: usize,
    pub at: usize,
    pub ctl: Vec<Ctl>,
}

/// The words that only mean something inside a definition.
pub const COMPILE_ONLY: &[&[u8]] = &[
    b";", b"if", b"else", b"then", b"begin", b"until", b"again", b"while", b"repeat", b"do", b"?do", b"loop", b"+loop",
    b"leave", b"unloop", b"exit", b"recurse", b"[']", b"[char]",
];
/// The words that only mean something outside a definition.
const INTERPRET_ONLY: &[&[u8]] = &[b":", b"constant", b"variable", b"create", b"'", b"char"];

impl Vm<'_> {
    /// Control structures and quoting words, inside a definition.
    pub(crate) fn compile_word(&mut self, word: &[u8]) -> Result<bool, RunError> {
        let here = self.code.len();
        match word {
            b";" => {
                let def = self.def.take().ok_or_else(|| fault("internal"))?;
                if !def.ctl.is_empty() {
                    return Err(fault("control-structure"));
                }
                self.emit(Instr::Exit);
                self.dict[def.entry].hidden = false;
            }
            b"if" => {
                self.emit(Instr::Branch0(0));
                self.open(Ctl::If(here));
            }
            b"else" => {
                let Some(Ctl::If(orig)) = self.close() else {
                    return Err(fault("control-structure"));
                };
                self.emit(Instr::Branch(0));
                self.patch(orig);
                self.open(Ctl::Else(here));
            }
            b"then" => match self.close() {
                Some(Ctl::If(orig) | Ctl::Else(orig)) => self.patch(orig),
                _ => return Err(fault("control-structure")),
            },
            b"begin" => self.open(Ctl::Begin(here)),
            b"until" | b"again" => {
                let Some(Ctl::Begin(begin)) = self.close() else {
                    return Err(fault("control-structure"));
                };
                self.emit(if word == b"until" {
                    Instr::Branch0(begin)
                } else {
                    Instr::Branch(begin)
                });
            }
            b"while" => {
                let Some(Ctl::Begin(begin)) = self.close() else {
                    return Err(fault("control-structure"));
                };
                self.emit(Instr::Branch0(0));
                self.open(Ctl::While { begin, exit: here });
            }
            b"repeat" => {
                let Some(Ctl::While { begin, exit }) = self.close() else {
                    return Err(fault("control-structure"));
                };
                self.emit(Instr::Branch(begin));
                self.patch(exit);
            }
            _ => return self.compile_loop(word),
        }
        Ok(true)
    }

    fn compile_loop(&mut self, word: &[u8]) -> Result<bool, RunError> {
        let here = self.code.len();
        match word {
            b"do" => {
                self.emit(Instr::Do);
                self.open(Ctl::Do {
                    body: here + 1,
                    exits: Vec::new(),
                });
            }
            b"?do" => {
                self.emit(Instr::QDo(0));
                self.open(Ctl::Do {
                    body: here + 1,
                    exits: vec![here],
                });
            }
            b"loop" | b"+loop" => {
                let Some(Ctl::Do { body, exits }) = self.close() else {
                    return Err(fault("control-structure"));
                };
                self.emit(if word == b"loop" {
                    Instr::Loop(body)
                } else {
                    Instr::PlusLoop(body)
                });
                for exit in exits {
                    self.patch(exit);
                }
            }
            b"leave" => {
                let ctl = self.def.as_mut().map(|d| &mut d.ctl).ok_or_else(|| fault("internal"))?;
                let Some(Ctl::Do { exits, .. }) = ctl.iter_mut().rev().find(|c| matches!(c, Ctl::Do { .. })) else {
                    return Err(fault("control-structure"));
                };
                exits.push(here);
                self.emit(Instr::Leave(0));
            }
            _ => return self.compile_other(word),
        }
        Ok(true)
    }

    /// Words that leave a definition or quote the next word, inside a definition.
    fn compile_other(&mut self, word: &[u8]) -> Result<bool, RunError> {
        match word {
            b"unloop" => self.emit(Instr::Unloop),
            b"exit" => self.emit(Instr::Exit),
            b"recurse" => {
                let entry = self.def.as_ref().map(|d| d.entry).ok_or_else(|| fault("internal"))?;
                self.emit(Instr::Call(entry));
            }
            b"[']" => {
                let name = self.name()?;
                let xt = self.find(&name)?;
                self.emit(Instr::Lit(i64::try_from(xt).map_err(|_| fault("internal"))?));
            }
            b"[char]" => {
                let name = self.name()?;
                self.emit(Instr::Lit(first_char(&name)?));
            }
            _ if INTERPRET_ONLY.contains(&word) => return Err(fault("interpret-only")),
            _ => return Ok(false),
        }
        Ok(true)
    }

    fn open(&mut self, c: Ctl) {
        if let Some(d) = self.def.as_mut() {
            d.ctl.push(c);
        }
    }

    fn close(&mut self) -> Option<Ctl> {
        self.def.as_mut().and_then(|d| d.ctl.pop())
    }

    /// Points the forward branch at `at` to the next instruction compiled.
    fn patch(&mut self, at: usize) {
        let to = self.code.len();
        if let Some(Instr::Branch(t) | Instr::Branch0(t) | Instr::QDo(t) | Instr::Leave(t)) = self.code.get_mut(at) {
            *t = to;
        }
    }
}
