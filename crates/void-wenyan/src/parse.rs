//! Words to statements. Each statement keeps the offset of its first word, for errors.

use crate::constants::parse::NEST_DEPTH;
use void_stage::RunError;

use crate::ast::{Arith, Cmp, Cond, Func, Kind, Operand, Stmt};
use crate::lex::{Tok, Word, error};

/// What closes a block.
const ENDS: &[&str] = &["也", "云云"];

pub fn program(words: &[Word]) -> Result<Vec<Stmt>, RunError> {
    let mut p = Parser { words, i: 0, depth: 0 };
    let body = p.block(&[])?;
    match p.words.get(p.i) {
        Some(w) => Err(error("unexpected-word", w.at)),
        None => Ok(body),
    }
}

struct Parser<'w> {
    words: &'w [Word],
    i: usize,
    depth: usize,
}

impl Parser<'_> {
    fn at(&self) -> usize {
        self.words.get(self.i).or_else(|| self.words.last()).map_or(0, |w| w.at)
    }

    fn peek_kw(&self) -> Option<&'static str> {
        match self.words.get(self.i).map(|w| &w.tok) {
            Some(Tok::Kw(k)) => Some(k),
            _ => None,
        }
    }

    fn eat(&mut self, kw: &str) -> bool {
        let found = self.peek_kw() == Some(kw);
        self.i += usize::from(found);
        found
    }

    fn expect(&mut self, kw: &str) -> Result<(), RunError> {
        if self.eat(kw) {
            Ok(())
        } else {
            Err(error("expected-word", self.at()))
        }
    }

    fn take(&mut self) -> Result<&Tok, RunError> {
        let w = self
            .words
            .get(self.i)
            .ok_or_else(|| error("unexpected-end", self.at()))?;
        self.i += 1;
        Ok(&w.tok)
    }

    fn name(&mut self) -> Result<String, RunError> {
        let at = self.at();
        match self.take()? {
            Tok::Name(n) => Ok(n.clone()),
            _ => Err(error("expected-name", at)),
        }
    }

    fn count(&mut self) -> Result<usize, RunError> {
        let at = self.at();
        match self.take()? {
            Tok::Num(n) => usize::try_from(*n).map_err(|_| error("count", at)),
            _ => Err(error("expected-count", at)),
        }
    }

    fn ty(&mut self) -> Result<&'static str, RunError> {
        let at = self.at();
        match self.take()? {
            Tok::Kw(k @ ("數" | "言" | "爻" | "列" | "術")) => Ok(k),
            _ => Err(error("expected-type", at)),
        }
    }

    fn operand(&mut self) -> Result<Operand, RunError> {
        let at = self.at();
        Ok(match self.take()? {
            Tok::Num(n) => Operand::Num(*n),
            Tok::Str(s) => Operand::Str(s.clone()),
            Tok::Bool(b) => Operand::Bool(*b),
            Tok::Name(n) => Operand::Name(n.clone()),
            Tok::Kw("其") => Operand::Its,
            Tok::Kw(_) => return Err(error("expected-value", at)),
        })
    }

    fn is_operand(&self) -> bool {
        matches!(
            self.words.get(self.i).map(|w| &w.tok),
            Some(Tok::Num(_) | Tok::Str(_) | Tok::Bool(_) | Tok::Name(_) | Tok::Kw("其"))
        )
    }

    /// Statements up to one of `stops` (not consumed) or the end.
    fn block(&mut self, stops: &[&str]) -> Result<Vec<Stmt>, RunError> {
        self.depth += 1;
        if self.depth > NEST_DEPTH {
            return Err(error("nesting", self.at()));
        }
        let mut out = Vec::new();
        while self.i < self.words.len() && !self.peek_kw().is_some_and(|k| stops.contains(&k)) {
            if let Some(s) = self.stmt()? {
                out.push(s);
            }
        }
        self.depth -= 1;
        Ok(out)
    }

    /// A block closed by `也` or `云云`, which is consumed.
    fn closed(&mut self) -> Result<Vec<Stmt>, RunError> {
        let body = self.block(ENDS)?;
        if !ENDS.iter().any(|e| self.eat(e)) {
            return Err(error("unclosed-block", self.at()));
        }
        Ok(body)
    }

    fn stmt(&mut self) -> Result<Option<Stmt>, RunError> {
        let at = self.at();
        let Some(kw) = self.peek_kw() else {
            return Err(error("expected-statement", at));
        };
        self.i += 1;
        let kind = match kw {
            "注曰" | "疏曰" | "批曰" => {
                self.operand()?;
                return Ok(None);
            }
            "吾有" => self.declare()?,
            "有" => {
                let ty = self.ty()?;
                Kind::Declare {
                    count: 1,
                    ty,
                    values: vec![self.operand()?],
                }
            }
            "名之曰" => self.names()?,
            "書之" => Kind::Print,
            "噫" => Kind::Discard,
            "昔之" => self.assign()?,
            "加" | "減" | "乘" | "除" => self.arith(kw)?,
            "夫" => self.value()?,
            "變" => Kind::Not(self.operand()?),
            "乃止" => Kind::Break,
            "乃止是遍" => Kind::Continue,
            "施" => {
                let name = self.name()?;
                let mut args = Vec::new();
                while self.eat("於") {
                    args.push(self.operand()?);
                }
                Kind::Call { name, args }
            }
            "乃得" => {
                let v = self.operand()?;
                self.eat("是矣");
                Kind::Return(Some(v))
            }
            "乃得矣" => Kind::Return(Some(Operand::Its)),
            "乃歸空無" => Kind::Return(None),
            "充" => {
                let list = self.name()?;
                Kind::Append {
                    list,
                    values: self.operands_after("以")?,
                }
            }
            "銜" => {
                let first = self.operand()?;
                Kind::Concat(first, self.operands_after("以")?)
            }
            _ => self.control(kw, at)?,
        };
        Ok(Some(Stmt { at, kind }))
    }

    /// The statements that open a block.
    fn control(&mut self, kw: &str, at: usize) -> Result<Kind, RunError> {
        Ok(match kw {
            "若" | "若其然者" | "若其不然者" => self.branch(kw)?,
            "為是" => {
                let n = self.operand()?;
                self.expect("遍")?;
                Kind::Repeat(n, self.closed()?)
            }
            "恆為是" => Kind::Forever(self.closed()?),
            "凡" => {
                let list = self.operand()?;
                self.expect("中之")?;
                let item = self.name()?;
                Kind::ForEach {
                    list,
                    item,
                    body: self.closed()?,
                }
            }
            _ => return Err(error("expected-statement", at)),
        })
    }

    /// `名之曰「a」。曰「b」`
    fn names(&mut self) -> Result<Kind, RunError> {
        let mut names = vec![self.name()?];
        while self.eat("曰") {
            names.push(self.name()?);
        }
        Ok(Kind::Name(names))
    }

    /// One or more operands, each after `sep`.
    fn operands_after(&mut self, sep: &str) -> Result<Vec<Operand>, RunError> {
        let mut out = Vec::new();
        while self.eat(sep) {
            out.push(self.operand()?);
        }
        if out.is_empty() {
            return Err(error("expected-word", self.at()));
        }
        Ok(out)
    }

    fn declare(&mut self) -> Result<Kind, RunError> {
        let count = self.count()?;
        let ty = self.ty()?;
        if ty == "術" {
            return self.define();
        }
        let mut values = Vec::new();
        while self.eat("曰") {
            values.push(self.operand()?);
        }
        Ok(Kind::Declare { count, ty, values })
    }

    /// `吾有一術。名之曰「f」。欲行是術。必先得一數。曰「甲」。乃行是術曰。…是謂「f」之術也。`
    fn define(&mut self) -> Result<Kind, RunError> {
        self.expect("名之曰")?;
        let name = self.name()?;
        let mut params = Vec::new();
        if self.eat("欲行是術") {
            self.expect("必先得")?;
            while !matches!(self.peek_kw(), Some("乃行是術曰" | "是術曰")) {
                let n = self.count()?;
                self.ty()?;
                for _ in 0..n {
                    self.expect("曰")?;
                    params.push(self.name()?);
                }
            }
        }
        if !self.eat("乃行是術曰") {
            self.expect("是術曰")?;
        }
        let body = self.block(&["是謂"])?;
        self.expect("是謂")?;
        let at = self.at();
        if self.name()? != name {
            return Err(error("function-end", at));
        }
        self.expect("之術也")?;
        Ok(Kind::Define {
            name,
            func: Func { params, body },
        })
    }

    fn assign(&mut self) -> Result<Kind, RunError> {
        let name = self.name()?;
        let index = if self.eat("之") { Some(self.operand()?) } else { None };
        self.expect("者")?;
        self.expect("今")?;
        let value = self.operand()?;
        self.expect("是矣")?;
        Ok(Kind::Assign { name, index, value })
    }

    fn arith(&mut self, kw: &str) -> Result<Kind, RunError> {
        let a = self.operand()?;
        let swap = if self.eat("於") {
            true
        } else {
            self.expect("以")?;
            false
        };
        let b = self.operand()?;
        let (a, b) = if swap { (b, a) } else { (a, b) };
        let op = match kw {
            "加" => Arith::Add,
            "減" => Arith::Sub,
            "乘" => Arith::Mul,
            _ if self.eat("所餘幾何") => Arith::Rem,
            _ => Arith::Div,
        };
        Ok(Kind::Arith { op, a, b })
    }

    /// `夫` A, then `之長`, `之` B, or B and `中有陽乎` / `中無陰乎`.
    fn value(&mut self) -> Result<Kind, RunError> {
        let a = self.operand()?;
        if self.eat("之長") {
            return Ok(Kind::Length(a));
        }
        if self.eat("之") {
            return Ok(Kind::Index(a, self.operand()?));
        }
        if self.is_operand() {
            let b = self.operand()?;
            if self.eat("中有陽乎") {
                return Ok(Kind::Or(a, b));
            }
            self.expect("中無陰乎")?;
            return Ok(Kind::And(a, b));
        }
        Ok(Kind::Push(a))
    }

    fn branch(&mut self, first: &str) -> Result<Kind, RunError> {
        let mut arms = vec![(self.cond(first)?, self.block(&["或若", "若非", "也", "云云"])?)];
        while self.eat("或若") {
            arms.push((self.cond("若")?, self.block(&["或若", "若非", "也", "云云"])?));
        }
        let otherwise = if self.eat("若非") {
            self.block(ENDS)?
        } else {
            Vec::new()
        };
        if !ENDS.iter().any(|e| self.eat(e)) {
            return Err(error("unclosed-block", self.at()));
        }
        Ok(Kind::If { arms, otherwise })
    }

    fn cond(&mut self, kw: &str) -> Result<Cond, RunError> {
        match kw {
            "若其然者" => return Ok(Cond::Truthy(Operand::Its)),
            "若其不然者" => return Ok(Cond::Falsy(Operand::Its)),
            _ => {}
        }
        let a = self.operand()?;
        let cmp = match self.peek_kw() {
            Some("等於") => Some(Cmp::Eq),
            Some("不等於") => Some(Cmp::Ne),
            Some("大於") => Some(Cmp::Gt),
            Some("小於") => Some(Cmp::Lt),
            Some("不大於") => Some(Cmp::Le),
            Some("不小於") => Some(Cmp::Ge),
            _ => None,
        };
        let cond = match cmp {
            Some(c) => {
                self.i += 1;
                Cond::Compare(a, c, self.operand()?)
            }
            None => Cond::Truthy(a),
        };
        self.expect("者")?;
        Ok(cond)
    }
}
