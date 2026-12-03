//! Source to statements, as the reference's `ScriptParser` reads it: lines split at line feeds, words at spaces and
//! tabs, the first word naming the statement; a block runs to its `brb` line.

use crate::constants::parse::RADIX;
use void_stage::RunError;

use crate::words::{
    BREAK, CLEAR_SINK, CLEAR_TO, COMMENT, DECREMENT, DEQUEUE, END, EQUALS, EXIT, FOR, FOR_IS, GREATER, IF, INCREMENT,
    IS, LOOP, NOT, POP, PRINT, PUSH, READ, SHEBANG, SLEEP, TO,
};
use crate::{NEST_DEPTH, error};

/// A statement's operand: a variable (its index) or a number from the source.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Operand {
    Var(usize),
    Num(i64),
}

/// A `wtf` comparison of its left operand with its right.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Test {
    Equal,
    NotEqual,
    Greater,
    NotGreater,
}

#[derive(Debug)]
pub(crate) enum Op {
    Set(usize, Operand),
    Print(usize),
    Read(usize),
    /// `lmao` adds 1, `roflmao` -1.
    Add(usize, i64),
    Push(usize),
    Pop(usize),
    Dequeue(usize),
    Sleep(Operand),
    Exit,
    Break,
    If {
        left: Operand,
        test: Test,
        right: Operand,
        body: Vec<Stmt>,
    },
    Loop(Vec<Stmt>),
    For {
        var: usize,
        from: Operand,
        to: Operand,
        body: Vec<Stmt>,
    },
}

/// A statement and the offset of its first word, which a run-time error names.
#[derive(Debug)]
pub(crate) struct Stmt {
    pub at: usize,
    pub op: Op,
}

/// The statements and how many variables they name.
#[derive(Debug)]
pub(crate) struct Program {
    pub body: Vec<Stmt>,
    pub variables: usize,
}

/// Parses the program. Only printable ASCII, tabs and line feeds are read: the reference's scanner splits at other
/// white space and line ends too, and reads other bytes as UTF-8.
pub(crate) fn program(src: &[u8]) -> Result<Program, RunError> {
    if let Some(at) = src
        .iter()
        .position(|&b| !(b == b'\t' || b == b'\n' || b == b' ' || b.is_ascii_graphic()))
    {
        return Err(error("byte", at));
    }
    let mut lines = Vec::new();
    let mut start = 0;
    for text in src.split(|&b| b == b'\n') {
        lines.push((start, text));
        start += text.len() + 1;
    }
    if lines.first().is_some_and(|(_, text)| text.starts_with(SHEBANG)) {
        lines.remove(0);
    }
    let mut p = Parser {
        lines,
        next: 0,
        end: src.len(),
        names: Vec::new(),
        depth: 0,
    };
    let body = p.block(true, false)?;
    Ok(Program {
        body,
        variables: p.names.len(),
    })
}

struct Parser<'a> {
    lines: Vec<(usize, &'a [u8])>,
    next: usize,
    end: usize,
    names: Vec<Vec<u8>>,
    depth: usize,
}

/// A line's words and their offsets, read one by one.
struct Words<'a> {
    list: Vec<(usize, &'a [u8])>,
    next: usize,
    end: usize,
}

impl<'a> Words<'a> {
    fn new(start: usize, text: &'a [u8]) -> Self {
        let mut words = Vec::new();
        let mut at = 0;
        for word in text.split(|&b| b == b' ' || b == b'\t') {
            if !word.is_empty() {
                words.push((start + at, word));
            }
            at += word.len() + 1;
        }
        Self {
            list: words,
            next: 0,
            end: start + text.len(),
        }
    }

    fn word(&mut self) -> Result<(usize, &'a [u8]), RunError> {
        let w = *self.list.get(self.next).ok_or(error("missing-operand", self.end))?;
        self.next += 1;
        Ok(w)
    }

    /// The reference refuses a word left over on a statement's line.
    fn finish(&self) -> Result<(), RunError> {
        match self.list.get(self.next) {
            Some(&(at, _)) => Err(error("trailing", at)),
            None => Ok(()),
        }
    }
}

/// `l`, one `o` or more, `l`, in any case.
fn is_variable(word: &[u8]) -> bool {
    matches!(word, [first, middle @ .., last] if first.eq_ignore_ascii_case(&b'l') && last.eq_ignore_ascii_case(&b'l')
        && !middle.is_empty() && middle.iter().all(|b| b.eq_ignore_ascii_case(&b'o')))
}

/// A number the reference reads as a value: an optional `-`, digits, 0 to 255 (so `-0` and `007` too).
fn number(word: &[u8]) -> Option<i64> {
    let (negative, digits) = match word {
        [b'-', rest @ ..] => (true, rest),
        _ => (false, word),
    };
    if digits.is_empty() || !digits.iter().all(u8::is_ascii_digit) {
        return None;
    }
    let value = digits
        .iter()
        .try_fold(0u8, |v, d| v.checked_mul(RADIX)?.checked_add(d - b'0'))?;
    (!negative || value == 0).then_some(i64::from(value))
}

impl Parser<'_> {
    fn variable(&mut self, (at, word): (usize, &[u8])) -> Result<usize, RunError> {
        if !is_variable(word) {
            return Err(error("variable", at));
        }
        let name = word.to_ascii_lowercase();
        if let Some(i) = self.names.iter().position(|n| *n == name) {
            return Ok(i);
        }
        self.names.push(name);
        Ok(self.names.len() - 1)
    }

    fn operand(&mut self, (at, word): (usize, &[u8])) -> Result<Operand, RunError> {
        if is_variable(word) {
            return self.variable((at, word)).map(Operand::Var);
        }
        number(word).map(Operand::Num).ok_or(error("value", at))
    }

    /// The statements up to this block's `brb` (the root has none), each line's words used up.
    fn block(&mut self, root: bool, in_loop: bool) -> Result<Vec<Stmt>, RunError> {
        let mut body = Vec::new();
        while let Some(&(start, text)) = self.lines.get(self.next) {
            self.next += 1;
            let mut words = Words::new(start, text);
            let Ok((at, first)) = words.word() else {
                continue;
            };
            let first = first.to_ascii_lowercase();
            let op = match first.as_slice() {
                END => {
                    words.finish()?;
                    return if root {
                        Err(error("unmatched-brb", at))
                    } else {
                        Ok(body)
                    };
                }
                COMMENT => continue,
                LOOP => {
                    words.finish()?;
                    Op::Loop(self.nested(true, at)?)
                }
                FOR => self.for_loop(&mut words, at)?,
                BREAK if in_loop => Op::Break,
                BREAK => return Err(error("break-outside-loop", at)),
                PRINT => Op::Print(self.variable(words.word()?)?),
                READ => Op::Read(self.variable(words.word()?)?),
                INCREMENT => Op::Add(self.variable(words.word()?)?, 1),
                DECREMENT => Op::Add(self.variable(words.word()?)?, -1),
                PUSH => Op::Push(self.variable(words.word()?)?),
                POP => Op::Pop(self.variable(words.word()?)?),
                DEQUEUE => Op::Dequeue(self.variable(words.word()?)?),
                SLEEP => Op::Sleep(self.operand(words.word()?)?),
                EXIT => Op::Exit,
                IF => self.condition(&mut words, at, in_loop)?,
                name if is_variable(name) => self.assignment(&mut words, (at, name))?,
                _ => return Err(error("unknown-command", at)),
            };
            words.finish()?;
            body.push(Stmt { at, op });
        }
        if root {
            Ok(body)
        } else {
            Err(error("missing-brb", self.end))
        }
    }

    fn nested(&mut self, in_loop: bool, at: usize) -> Result<Vec<Stmt>, RunError> {
        if self.depth >= NEST_DEPTH {
            return Err(error("depth", at));
        }
        self.depth += 1;
        let body = self.block(false, in_loop);
        self.depth -= 1;
        body
    }

    /// `4 x iz a 2 b`: `iz` and `2` matched exactly, as the reference does.
    fn for_loop(&mut self, words: &mut Words<'_>, at: usize) -> Result<Op, RunError> {
        let var = self.variable(words.word()?)?;
        let (is_at, is) = words.word()?;
        if is != FOR_IS {
            return Err(error("operator", is_at));
        }
        let from = self.operand(words.word()?)?;
        let (to_at, to_word) = words.word()?;
        if to_word != TO {
            return Err(error("operator", to_at));
        }
        let to = self.operand(words.word()?)?;
        words.finish()?;
        let body = self.nested(true, at)?;
        Ok(Op::For { var, from, to, body })
    }

    /// `wtf a iz [nope] liek|uber b`.
    fn condition(&mut self, words: &mut Words<'_>, at: usize, in_loop: bool) -> Result<Op, RunError> {
        let left = self.operand(words.word()?)?;
        let (is_at, is) = words.word()?;
        if !is.eq_ignore_ascii_case(IS) {
            return Err(error("operator", is_at));
        }
        let (mut op_at, mut op) = words.word()?;
        let negated = op.eq_ignore_ascii_case(NOT);
        if negated {
            (op_at, op) = words.word()?;
        }
        let test = match (negated, op) {
            (false, o) if o.eq_ignore_ascii_case(EQUALS) => Test::Equal,
            (true, o) if o.eq_ignore_ascii_case(EQUALS) => Test::NotEqual,
            (false, o) if o.eq_ignore_ascii_case(GREATER) => Test::Greater,
            (true, o) if o.eq_ignore_ascii_case(GREATER) => Test::NotGreater,
            _ => return Err(error("operator", op_at)),
        };
        let right = self.operand(words.word()?)?;
        words.finish()?;
        let body = self.nested(in_loop, at)?;
        Ok(Op::If {
            left,
            test,
            right,
            body,
        })
    }

    /// `x iz a` or `x to /dev/null`: the reference reads both words before it looks at either.
    fn assignment(&mut self, words: &mut Words<'_>, name: (usize, &[u8])) -> Result<Op, RunError> {
        let var = self.variable(name)?;
        let (op_at, op) = words.word()?;
        let value = words.word()?;
        if op.eq_ignore_ascii_case(IS) {
            Ok(Op::Set(var, self.operand(value)?))
        } else if op.eq_ignore_ascii_case(CLEAR_TO) && value.1.eq_ignore_ascii_case(CLEAR_SINK) {
            Ok(Op::Set(var, Operand::Num(0)))
        } else {
            Err(error("operator", op_at))
        }
    }
}
