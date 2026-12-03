//! Tokens to statements, rule for rule as lci 0.11.2's parser reads them. What this interpreter refuses (arrays,
//! `SRS`, `I DUZ`, `CAN HAS`, reading `IT` as a value) is refused here, before anything runs.

mod expr;

use void_stage::RunError;

use crate::ast::{Func, Init, Literal, Loop, Program, Stmt, StmtKind, Type, Update};
use crate::lex::error;
use crate::token::{Kw, Tok, Token};

/// The scope every declaration, definition and call names: the current one (`I`). Others are arrays, refused.
const SELF_SCOPE: &[u8] = b"I";

/// What ends a block, as lci's `parseBlockNode` stops.
const BLOCK_ENDS: &[Kw] = &[
    Kw::Kthxbye,
    Kw::Oic,
    Kw::YaRly,
    Kw::NoWai,
    Kw::Mebbe,
    Kw::Omg,
    Kw::Omgwtf,
    Kw::ImOuttaYr,
    Kw::IfUSaySo,
    Kw::Kthx,
];

pub fn program<'s>(tokens: &[Token<'s>]) -> Result<Program<'s>, RunError> {
    let mut p = Parser {
        tokens,
        i: 0,
        depth: 0,
        funcs: Vec::new(),
    };
    p.expect(Kw::Hai)?;
    match p.peek() {
        Tok::End => return Err(p.fail()),
        _ => p.i += 1,
    }
    p.newline()?;
    let main = p.block()?;
    p.expect(Kw::Kthxbye)?;
    Ok(Program { main, funcs: p.funcs })
}

struct Parser<'t, 's> {
    tokens: &'t [Token<'s>],
    i: usize,
    depth: usize,
    funcs: Vec<Func<'s>>,
}

impl<'s> Parser<'_, 's> {
    fn peek(&self) -> &Tok<'s> {
        self.tokens.get(self.i).map_or(&Tok::End, |t| &t.tok)
    }

    fn peek_at(&self, ahead: usize) -> &Tok<'s> {
        self.tokens.get(self.i + ahead).map_or(&Tok::End, |t| &t.tok)
    }

    fn at(&self) -> usize {
        self.tokens
            .get(self.i)
            .or_else(|| self.tokens.last())
            .map_or(0, |t| t.at)
    }

    fn fail(&self) -> RunError {
        error("parse", self.at())
    }

    fn refuse(&self, kind: &'static str) -> RunError {
        error(kind, self.at())
    }

    fn is(&self, kw: Kw) -> bool {
        *self.peek() == Tok::Kw(kw)
    }

    fn accept(&mut self, kw: Kw) -> bool {
        let found = self.is(kw);
        if found {
            self.i += 1;
        }
        found
    }

    fn expect(&mut self, kw: Kw) -> Result<(), RunError> {
        if self.accept(kw) { Ok(()) } else { Err(self.fail()) }
    }

    fn newline(&mut self) -> Result<(), RunError> {
        if *self.peek() == Tok::Newline {
            self.i += 1;
            Ok(())
        } else {
            Err(self.fail())
        }
    }

    fn nest(&mut self) -> Result<(), RunError> {
        self.depth += 1;
        if self.depth > crate::NEST_DEPTH {
            Err(self.refuse("depth"))
        } else {
            Ok(())
        }
    }

    /// A plain identifier; `SRS` (indirect names) and `'Z` (array slots) are refused.
    fn identifier(&mut self) -> Result<&'s [u8], RunError> {
        let name = match *self.peek() {
            Tok::Ident(name) => name,
            Tok::Kw(Kw::Srs) => return Err(self.refuse("srs")),
            _ => return Err(self.fail()),
        };
        self.i += 1;
        if self.is(Kw::ApostropheZ) {
            return Err(self.refuse("bukkit"));
        }
        Ok(name)
    }

    /// The scope of a declaration, definition or call: only `I`.
    fn scope(&mut self) -> Result<(), RunError> {
        let at = self.i;
        if self.identifier()? == SELF_SCOPE {
            Ok(())
        } else {
            self.i = at;
            Err(self.refuse("bukkit"))
        }
    }

    fn type_name(&mut self) -> Result<Type, RunError> {
        let ty = match self.peek() {
            Tok::Kw(Kw::Noob) => Type::Noob,
            Tok::Kw(Kw::Troof) => Type::Troof,
            Tok::Kw(Kw::Numbr) => Type::Numbr,
            Tok::Kw(Kw::Yarn) => Type::Yarn,
            Tok::Kw(Kw::Numbar) => return Err(self.refuse("numbar")),
            Tok::Kw(Kw::Bukkit) => return Err(self.refuse("bukkit")),
            _ => return Err(self.fail()),
        };
        self.i += 1;
        Ok(ty)
    }

    fn block(&mut self) -> Result<Vec<Stmt<'s>>, RunError> {
        self.nest()?;
        let mut out = Vec::new();
        while !matches!(self.peek(), Tok::End) && !BLOCK_ENDS.iter().any(|&k| self.is(k)) {
            out.push(self.statement()?);
        }
        self.depth -= 1;
        Ok(out)
    }

    fn statement(&mut self) -> Result<Stmt<'s>, RunError> {
        let at = self.at();
        let kind = match self.peek() {
            Tok::Ident(_) | Tok::Kw(Kw::Srs) => self.named()?,
            Tok::Kw(Kw::Visible) => self.visible()?,
            Tok::Kw(Kw::Gimmeh) => {
                self.i += 1;
                let name = self.identifier()?;
                self.newline()?;
                StmtKind::Gimmeh(name)
            }
            Tok::Kw(Kw::ORly) => self.if_then()?,
            Tok::Kw(Kw::Wtf) => self.switch()?,
            Tok::Kw(Kw::Gtfo) => {
                self.i += 1;
                self.newline()?;
                StmtKind::Gtfo
            }
            Tok::Kw(Kw::FoundYr) => {
                self.i += 1;
                let value = self.expr()?;
                self.newline()?;
                StmtKind::Found(value)
            }
            Tok::Kw(Kw::ImInYr) => self.repeat()?,
            Tok::Kw(Kw::HowIz) => self.define()?,
            Tok::Kw(Kw::OHaiIm) => return Err(self.refuse("bukkit")),
            Tok::Kw(Kw::CanHas) => return Err(self.refuse("import")),
            _ => {
                let e = self.expr()?;
                self.newline()?;
                StmtKind::Expr(e)
            }
        };
        Ok(Stmt { at, kind })
    }

    /// A statement that starts with a name: a recast, an assignment, a declaration, `R NOOB`, or an expression.
    fn named(&mut self) -> Result<StmtKind<'s>, RunError> {
        let start = self.i;
        let name = self.identifier()?;
        let kind = match self.peek() {
            Tok::Kw(Kw::IsNowA) => {
                self.i += 1;
                StmtKind::Recast(name, self.type_name()?)
            }
            Tok::Kw(Kw::R) => {
                self.i += 1;
                StmtKind::Assign(name, self.expr()?)
            }
            Tok::Kw(Kw::HasA) => {
                self.i = start;
                self.scope()?;
                self.i += 1;
                let target = self.identifier()?;
                StmtKind::Declare(target, self.init()?)
            }
            Tok::Kw(Kw::RNoob) => {
                self.i += 1;
                StmtKind::Deallocate(name)
            }
            _ => {
                self.i = start;
                StmtKind::Expr(self.expr()?)
            }
        };
        self.newline()?;
        Ok(kind)
    }

    fn init(&mut self) -> Result<Init<'s>, RunError> {
        if self.accept(Kw::Itz) {
            Ok(Init::Expr(self.expr()?))
        } else if self.accept(Kw::ItzA) {
            Ok(Init::Type(self.type_name()?))
        } else if self.is(Kw::ItzLiekA) {
            Err(self.refuse("bukkit"))
        } else {
            Ok(Init::Noob)
        }
    }

    fn visible(&mut self) -> Result<StmtKind<'s>, RunError> {
        self.i += 1;
        let mut args = Vec::new();
        loop {
            args.push(self.expr()?);
            self.accept(Kw::An);
            if *self.peek() == Tok::Newline || self.is(Kw::Bang) {
                break;
            }
        }
        let bang = self.accept(Kw::Bang);
        self.newline()?;
        Ok(StmtKind::Visible(args, !bang))
    }

    fn if_then(&mut self) -> Result<StmtKind<'s>, RunError> {
        self.i += 1;
        self.expect(Kw::Question)?;
        self.newline()?;
        self.expect(Kw::YaRly)?;
        self.newline()?;
        let yes = self.block()?;
        let mut mebbe = Vec::new();
        while self.accept(Kw::Mebbe) {
            let guard = self.expr()?;
            self.newline()?;
            mebbe.push((guard, self.block()?));
        }
        let no = if self.accept(Kw::NoWai) {
            self.newline()?;
            Some(self.block()?)
        } else {
            None
        };
        self.expect(Kw::Oic)?;
        self.newline()?;
        Ok(StmtKind::If { yes, mebbe, no })
    }

    fn switch(&mut self) -> Result<StmtKind<'s>, RunError> {
        self.i += 1;
        self.expect(Kw::Question)?;
        self.newline()?;
        let mut cases: Vec<(Literal<'s>, Vec<Stmt<'s>>)> = Vec::new();
        loop {
            self.expect(Kw::Omg)?;
            let literal = self.literal()?.ok_or_else(|| self.fail())?;
            if matches!(literal, Literal::Yarn(s) if s.windows(2).any(|w| w == b":{")) {
                return Err(self.refuse("case-interpolation"));
            }
            if cases.iter().any(|(l, _)| *l == literal) {
                return Err(self.refuse("duplicate-case"));
            }
            self.newline()?;
            cases.push((literal, self.block()?));
            if !self.is(Kw::Omg) {
                break;
            }
        }
        let default = if self.accept(Kw::Omgwtf) {
            self.newline()?;
            Some(self.block()?)
        } else {
            None
        };
        self.expect(Kw::Oic)?;
        self.newline()?;
        Ok(StmtKind::Switch { cases, default })
    }

    fn repeat(&mut self) -> Result<StmtKind<'s>, RunError> {
        self.i += 1;
        let label = self.identifier()?;
        let var = if self.is(Kw::Uppin) || self.is(Kw::Nerfin) {
            let step = if self.accept(Kw::Uppin) {
                1
            } else {
                self.i += 1;
                -1
            };
            self.expect(Kw::Yr)?;
            Some((self.identifier()?, Update::Step(step)))
        } else if *self.peek_at(1) == Tok::Kw(Kw::Iz) {
            let (call, var) = self.unary_call()?;
            Some((var, Update::Call(call)))
        } else {
            None
        };
        let guard = match var {
            Some(_) if self.accept(Kw::Wile) => Some(self.expr()?),
            Some(_) if self.is(Kw::Til) => {
                let at = self.at();
                self.i += 1;
                Some(expr::negate(at, self.expr()?))
            }
            _ => None,
        };
        self.newline()?;
        let body = self.block()?;
        self.expect(Kw::ImOuttaYr)?;
        if self.identifier()? != label {
            return Err(self.refuse("loop-name"));
        }
        self.newline()?;
        Ok(StmtKind::Loop(Box::new(Loop { var, guard, body })))
    }

    fn define(&mut self) -> Result<StmtKind<'s>, RunError> {
        self.i += 1;
        self.scope()?;
        let name = self.identifier()?;
        let mut params = Vec::new();
        if self.accept(Kw::Yr) {
            params.push(self.identifier()?);
            while self.accept(Kw::AnYr) {
                let param = self.identifier()?;
                if params.contains(&param) {
                    return Err(self.refuse("duplicate-parameter"));
                }
                params.push(param);
            }
        }
        self.newline()?;
        let body = self.block()?;
        self.expect(Kw::IfUSaySo)?;
        self.newline()?;
        self.funcs.push(Func { params, body });
        Ok(StmtKind::Define(name, self.funcs.len() - 1))
    }
}
