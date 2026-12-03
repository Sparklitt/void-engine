//! The grammar of `ArnoldParser.scala` (a parboiled PEG): ordered choices that backtrack, keywords matched as
//! exact prefixes, an end of line that swallows the blank lines and indentation after it.

use void_stage::RunError;

use crate::ast::{Kind, Method, Name, Op, Operand, Program, Statement};
use crate::words::{
    AND, ASSIGN, BEGIN_MAIN, CALL, CALL_TARGET, DECLARE_INT, DECLARE_METHOD, DIVIDE, ELSE, END_ASSIGN, END_IF,
    END_MAIN, END_METHOD, END_WHILE, EQUAL, FALSE, GREATER, IF, METHOD_ARGUMENT, MINUS, MODULO, NON_VOID, OR, PLUS,
    PRINT, READ, RETURN, SET_INITIAL, SET_VALUE, TIMES, TRUE, WHILE,
};

use crate::{NEST_DEPTH, error};
/// The operations of an assignment, in the order the grammar tries them.
const OPS: &[(&[u8], Op)] = &[
    (PLUS, Op::Plus),
    (MINUS, Op::Minus),
    (TIMES, Op::Times),
    (DIVIDE, Op::Divide),
    (MODULO, Op::Modulo),
    (OR, Op::Or),
    (AND, Op::And),
    (EQUAL, Op::Equal),
    (GREATER, Op::Greater),
];

/// A rule's result: matched, not matched (the cursor is put back by the caller), or a refusal.
type P<T> = Result<Option<T>, RunError>;

/// Stops a rule with "not matched" when a part of it does not match.
macro_rules! must {
    ($e:expr) => {
        if !$e {
            return Ok(None);
        }
    };
}

/// The jar's quote, which no string may hold, nor a backslash.
const QUOTE: u8 = b'"';
const BACKSLASH: u8 = b'\\';

/// Parses a whole program: one or more methods, then the end of the file.
pub fn program(src: &[u8]) -> Result<Program, RunError> {
    let mut p = Parser {
        src,
        pos: 0,
        depth: 0,
        stuck: 0,
    };
    let mut methods = Vec::new();
    loop {
        let start = p.pos;
        if let Some(m) = p.method()? {
            methods.push(m);
        } else {
            p.pos = start;
            break;
        }
        p.eol();
    }
    if methods.is_empty() || p.pos != src.len() {
        return Err(error("syntax", p.stuck.max(p.pos)));
    }
    Ok(Program { methods })
}

struct Parser<'a> {
    src: &'a [u8],
    pos: usize,
    depth: usize,
    /// The furthest place a block ended without its closing keyword: where a syntax error is reported.
    stuck: usize,
}

impl Parser<'_> {
    fn method(&mut self) -> P<Method> {
        let at = self.pos;
        if self.kw(BEGIN_MAIN) {
            must!(self.eol());
            let body = self.block()?;
            must!(self.close(END_MAIN));
            return Ok(Some(Method {
                name: None,
                at,
                params: vec![],
                returns: false,
                body,
                slots: 0,
            }));
        }
        must!(self.kw(DECLARE_METHOD) && self.ws());
        let Some(name) = self.name() else {
            return Ok(None);
        };
        must!(self.eol());
        let mut params = Vec::new();
        loop {
            let save = self.pos;
            if self.kw(METHOD_ARGUMENT)
                && self.ws()
                && let Some(param) = self.name()
                && self.eol()
            {
                params.push(param);
                continue;
            }
            self.pos = save;
            break;
        }
        let returns = self.kw(NON_VOID);
        self.eol();
        let body = self.block()?;
        must!(self.close(END_METHOD));
        Ok(Some(Method {
            name: Some(name),
            at,
            params,
            returns,
            body,
            slots: 0,
        }))
    }

    /// Statements until one does not parse; a block nests at most `NEST_DEPTH` deep.
    fn block(&mut self) -> Result<Vec<Statement>, RunError> {
        if self.depth >= NEST_DEPTH {
            return Err(error("depth", self.pos));
        }
        self.depth = self.depth.saturating_add(1);
        let mut body = Vec::new();
        while let Some(s) = self.statement()? {
            body.push(s);
        }
        self.depth = self.depth.saturating_sub(1);
        Ok(body)
    }

    /// A block's closing keyword; where it is missing is remembered for the error.
    fn close(&mut self, word: &[u8]) -> bool {
        let found = self.kw(word);
        if !found {
            self.stuck = self.stuck.max(self.pos);
        }
        found
    }

    fn statement(&mut self) -> P<Statement> {
        let rules: &[fn(&mut Self) -> P<Kind>] = &[
            Self::declare,
            Self::print,
            Self::assign,
            Self::condition,
            Self::looping,
            Self::call,
            Self::ret,
            Self::read,
        ];
        let at = self.pos;
        for rule in rules {
            if let Some(kind) = rule(self)? {
                return Ok(Some(Statement { at, kind }));
            }
            self.pos = at;
        }
        Ok(None)
    }

    fn declare(&mut self) -> P<Kind> {
        must!(self.kw(DECLARE_INT) && self.ws());
        let Some(var) = self.name() else {
            return Ok(None);
        };
        must!(self.eol() && self.kw(SET_INITIAL) && self.ws());
        let Some(init) = self.operand()? else {
            return Ok(None);
        };
        must!(self.eol());
        Ok(Some(Kind::Declare { var, init }))
    }

    fn print(&mut self) -> P<Kind> {
        must!(self.kw(PRINT) && self.ws());
        if let Some(op) = self.operand()? {
            must!(self.eol());
            return Ok(Some(Kind::PrintInt(op)));
        }
        must!(self.byte(QUOTE));
        let start = self.pos;
        while self.src.get(self.pos).is_some_and(|b| *b != QUOTE && *b != BACKSLASH) {
            self.pos = self.pos.saturating_add(1);
        }
        let text = self.src.get(start..self.pos).unwrap_or_default().to_vec();
        must!(self.byte(QUOTE) && self.eol());
        Ok(Some(Kind::PrintText(text)))
    }

    fn assign(&mut self) -> P<Kind> {
        must!(self.kw(ASSIGN) && self.ws());
        let Some(var) = self.name() else {
            return Ok(None);
        };
        must!(self.eol() && self.kw(SET_VALUE) && self.ws());
        let Some(first) = self.operand()? else {
            return Ok(None);
        };
        must!(self.eol());
        let mut ops = Vec::new();
        while let Some(op) = self.operation()? {
            ops.push(op);
        }
        must!(self.kw(END_ASSIGN) && self.eol());
        Ok(Some(Kind::Assign { var, first, ops }))
    }

    fn operation(&mut self) -> P<(Op, Operand)> {
        for &(word, op) in OPS {
            let save = self.pos;
            if self.kw(word)
                && self.ws()
                && let Some(operand) = self.operand()?
                && self.eol()
            {
                return Ok(Some((op, operand)));
            }
            self.pos = save;
        }
        Ok(None)
    }

    fn condition(&mut self) -> P<Kind> {
        must!(self.kw(IF) && self.ws());
        let Some(cond) = self.operand()? else {
            return Ok(None);
        };
        must!(self.eol());
        let then = self.block()?;
        let save = self.pos;
        let otherwise = if self.kw(ELSE) && self.eol() {
            self.block()?
        } else {
            self.pos = save;
            Vec::new()
        };
        must!(self.close(END_IF) && self.eol());
        Ok(Some(Kind::If { cond, then, otherwise }))
    }

    fn looping(&mut self) -> P<Kind> {
        must!(self.kw(WHILE) && self.ws());
        let Some(cond) = self.operand()? else {
            return Ok(None);
        };
        must!(self.eol());
        let body = self.block()?;
        must!(self.close(END_WHILE) && self.eol());
        Ok(Some(Kind::While { cond, body }))
    }

    fn call(&mut self) -> P<Kind> {
        let target = self.target();
        must!(self.kw(CALL) && self.ws());
        let Some(method) = self.name() else {
            return Ok(None);
        };
        let mut args = Vec::new();
        loop {
            let save = self.pos;
            if self.ws()
                && let Some(arg) = self.operand()?
            {
                args.push(arg);
                continue;
            }
            self.pos = save;
            break;
        }
        must!(self.eol());
        Ok(Some(Kind::Call { target, method, args }))
    }

    fn ret(&mut self) -> P<Kind> {
        must!(self.kw(RETURN));
        let save = self.pos;
        let value = if self.ws() { self.operand()? } else { None };
        if value.is_none() {
            self.pos = save;
        }
        must!(self.eol());
        Ok(Some(Kind::Return(value)))
    }

    fn read(&mut self) -> P<Kind> {
        let target = self.target();
        must!(self.kw(CALL) && self.eol() && self.kw(READ) && self.eol());
        Ok(Some(Kind::Read { target }))
    }

    /// `GET YOUR ASS TO MARS name` and its end of line, before a call, or nothing.
    fn target(&mut self) -> Option<Name> {
        let save = self.pos;
        if self.kw(CALL_TARGET)
            && self.ws()
            && let Some(name) = self.name()
            && self.eol()
        {
            return Some(name);
        }
        self.pos = save;
        None
    }

    /// A number (refused outside the 16 bits the jar's `SIPUSH` keeps, E63), a variable, or a boolean.
    fn operand(&mut self) -> P<Operand> {
        let at = self.pos;
        let negative = self.byte(b'-');
        let digits = self.span(|b| b.is_ascii_digit());
        if digits.is_empty() {
            if negative {
                self.pos = at;
                return Ok(None);
            }
            if let Some(name) = self.name() {
                return Ok(Some(Operand::Var(name)));
            }
            let truth = i32::from(self.kw(TRUE));
            must!(truth == 1 || self.kw(FALSE));
            return Ok(Some(Operand::Number(truth)));
        }
        let magnitude = std::str::from_utf8(digits).ok().and_then(|d| d.parse::<i32>().ok());
        let value = magnitude.map(|m| if negative { -m } else { m });
        match value.and_then(|v| i16::try_from(v).ok()) {
            Some(v) => Ok(Some(Operand::Number(i32::from(v)))),
            None => Err(error("literal-range", at)),
        }
    }

    fn name(&mut self) -> Option<Name> {
        let at = self.pos;
        if !self.src.get(at).is_some_and(u8::is_ascii_alphabetic) {
            return None;
        }
        let text = self.span(|b| b.is_ascii_alphanumeric()).to_vec();
        Some(Name { text, at, index: 0 })
    }

    /// The longest run of bytes from the cursor that `keep` accepts.
    fn span(&mut self, keep: impl Fn(u8) -> bool) -> &[u8] {
        let start = self.pos;
        while self.src.get(self.pos).is_some_and(|b| keep(*b)) {
            self.pos = self.pos.saturating_add(1);
        }
        self.src.get(start..self.pos).unwrap_or_default()
    }

    fn kw(&mut self, word: &[u8]) -> bool {
        let found = self.src.get(self.pos..).is_some_and(|rest| rest.starts_with(word));
        if found {
            self.pos = self.pos.saturating_add(word.len());
        }
        found
    }

    fn byte(&mut self, b: u8) -> bool {
        self.kw(&[b])
    }

    /// One or more spaces or tabs.
    fn ws(&mut self) -> bool {
        !self.span(|b| b == b' ' || b == b'\t').is_empty()
    }

    /// Spaces, tabs or carriage returns, a newline, then any of those and newlines (the jar's `EOL`).
    fn eol(&mut self) -> bool {
        let save = self.pos;
        self.span(|b| matches!(b, b'\t' | b'\r' | b' '));
        if !self.byte(b'\n') {
            self.pos = save;
            return false;
        }
        self.span(|b| matches!(b, b'\t' | b'\r' | b' ' | b'\n'));
        true
    }
}
