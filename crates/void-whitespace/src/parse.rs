//! Tokens to instructions, as `wspace`'s `Input.hs` parses them; labels resolved to instruction indices.

use std::collections::BTreeMap;

use void_stage::RunError;

/// The three tokens; every other byte of a program is a comment.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Token {
    Space,
    Tab,
    Feed,
}

/// The base of a number's digits.
const BINARY: i64 = 2;

/// One instruction. Flow instructions hold the index of the label they go to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Op {
    Push(i64),
    Dup,
    Copy(i64),
    Slide(i64),
    Swap,
    Discard,
    Add,
    Sub,
    Mul,
    Div,
    Mod,
    Store,
    Retrieve,
    Label,
    Call(usize),
    Jump(usize),
    IfZero(usize),
    IfNegative(usize),
    Return,
    End,
    PutChar,
    PutNumber,
    ReadChar,
    ReadNumber,
}

/// An instruction and the byte offset of its first token, for errors.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Instr {
    pub(crate) op: Op,
    pub(crate) at: usize,
}

/// What the parser reads before labels are resolved.
enum Raw {
    Op(Op),
    Label(Vec<bool>),
    Flow(fn(usize) -> Op, Vec<bool>),
}

struct Lexer<'a> {
    bytes: &'a [u8],
    pos: usize,
}

impl Lexer<'_> {
    /// The next token and its offset, skipping comments.
    fn next(&mut self) -> Option<(Token, usize)> {
        while let Some(&b) = self.bytes.get(self.pos) {
            self.pos += 1;
            let token = match b {
                b' ' => Token::Space,
                b'\t' => Token::Tab,
                b'\n' => Token::Feed,
                _ => continue,
            };
            return Some((token, self.pos - 1));
        }
        None
    }

    /// The next token inside an instruction: the program may not end there.
    fn token(&mut self) -> Result<Token, &'static str> {
        self.next().map(|(t, _)| t).ok_or("unterminated")
    }

    /// A sign, then binary digits, then a line feed; no digits is 0, as in `wspace`.
    fn number(&mut self) -> Result<i64, &'static str> {
        let negative = match self.token()? {
            Token::Space => false,
            Token::Tab => true,
            Token::Feed => return Err("empty-number"),
        };
        let mut n: i64 = 0;
        loop {
            let bit = match self.token()? {
                Token::Space => 0,
                Token::Tab => 1,
                Token::Feed => break,
            };
            n = n
                .checked_mul(BINARY)
                .and_then(|n| n.checked_add(bit))
                .ok_or("overflow")?;
        }
        Ok(if negative { -n } else { n })
    }

    /// Spaces and tabs up to a line feed, possibly none.
    fn label(&mut self) -> Result<Vec<bool>, &'static str> {
        let mut label = Vec::new();
        loop {
            match self.token()? {
                Token::Space => label.push(false),
                Token::Tab => label.push(true),
                Token::Feed => return Ok(label),
            }
        }
    }
}

/// Parses a whole program and resolves its labels.
pub(crate) fn program(bytes: &[u8]) -> Result<Vec<Instr>, RunError> {
    let mut lexer = Lexer { bytes, pos: 0 };
    let mut raw = Vec::new();
    while let Some((first, at)) = lexer.next() {
        let parsed = instruction(&mut lexer, first).map_err(|kind| RunError::Program { kind, at: Some(at) })?;
        raw.push((parsed, at));
    }
    resolve(raw)
}

fn instruction(lx: &mut Lexer<'_>, first: Token) -> Result<Raw, &'static str> {
    use Token::{Feed, Space, Tab};
    let op = match (first, lx.token()?) {
        (Space, Space) => Op::Push(lx.number()?),
        (Space, Tab) => match lx.token()? {
            Space => Op::Copy(lx.number()?),
            Feed => Op::Slide(lx.number()?),
            Tab => return Err("unknown-instruction"),
        },
        (Space, Feed) => match lx.token()? {
            Space => Op::Dup,
            Tab => Op::Swap,
            Feed => Op::Discard,
        },
        (Tab, Space) => match (lx.token()?, lx.token()?) {
            (Space, Space) => Op::Add,
            (Space, Tab) => Op::Sub,
            (Space, Feed) => Op::Mul,
            (Tab, Space) => Op::Div,
            (Tab, Tab) => Op::Mod,
            _ => return Err("unknown-instruction"),
        },
        (Tab, Tab) => match lx.token()? {
            Space => Op::Store,
            Tab => Op::Retrieve,
            Feed => return Err("unknown-instruction"),
        },
        (Tab, Feed) => match (lx.token()?, lx.token()?) {
            (Space, Space) => Op::PutChar,
            (Space, Tab) => Op::PutNumber,
            (Tab, Space) => Op::ReadChar,
            (Tab, Tab) => Op::ReadNumber,
            _ => return Err("unknown-instruction"),
        },
        (Feed, second) => return flow(lx, second),
    };
    Ok(Raw::Op(op))
}

/// The flow-control instructions, after their first line feed.
fn flow(lx: &mut Lexer<'_>, second: Token) -> Result<Raw, &'static str> {
    use Token::{Feed, Space, Tab};
    let go: fn(usize) -> Op = match (second, lx.token()?) {
        (Space, Space) => return Ok(Raw::Label(lx.label()?)),
        (Space, Tab) => Op::Call,
        (Space, Feed) => Op::Jump,
        (Tab, Space) => Op::IfZero,
        (Tab, Tab) => Op::IfNegative,
        (Tab, Feed) => return Ok(Raw::Op(Op::Return)),
        (Feed, Feed) => return Ok(Raw::Op(Op::End)),
        (Feed, _) => return Err("unknown-instruction"),
    };
    Ok(Raw::Flow(go, lx.label()?))
}

/// Each label marks the index of its instruction; the first of two equal ones wins, as `wspace`'s search does.
fn resolve(raw: Vec<(Raw, usize)>) -> Result<Vec<Instr>, RunError> {
    let mut labels = BTreeMap::new();
    for (i, (parsed, _)) in raw.iter().enumerate() {
        if let Raw::Label(name) = parsed {
            labels.entry(name.clone()).or_insert(i);
        }
    }
    raw.into_iter()
        .map(|(parsed, at)| {
            let op = match parsed {
                Raw::Op(op) => op,
                Raw::Label(_) => Op::Label,
                Raw::Flow(go, name) => go(*labels.get(&name).ok_or(RunError::Program {
                    kind: "missing-label",
                    at: Some(at),
                })?),
            };
            Ok(Instr { op, at })
        })
        .collect()
}
