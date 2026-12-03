//! Expressions, as lci 0.11.2's `parseExprNode` reads them: a binary operator takes two operands with an optional
//! `AN` between, `ALL OF`, `ANY OF` and `SMOOSH` take operands up to `MKAY`, a call is `I IZ name YR … AN YR … MKAY`.

use void_stage::RunError;

use super::Parser;
use crate::ast::{Arith, Expr, ExprKind, Literal, Logic};
use crate::token::{Kw, Tok};

/// `NOT e`, which is how lci keeps a `TIL` guard.
pub fn negate(at: usize, e: Expr<'_>) -> Expr<'_> {
    Expr {
        at,
        kind: ExprKind::Not(Box::new(e)),
    }
}

fn arith(kw: Kw) -> Option<Arith> {
    Some(match kw {
        Kw::SumOf => Arith::Sum,
        Kw::DiffOf => Arith::Diff,
        Kw::ProduktOf => Arith::Produkt,
        Kw::QuoshuntOf => Arith::Quoshunt,
        Kw::ModOf => Arith::Mod,
        Kw::BiggrOf => Arith::Biggr,
        Kw::SmallrOf => Arith::Smallr,
        _ => return None,
    })
}

impl<'s> Parser<'_, 's> {
    pub(super) fn expr(&mut self) -> Result<Expr<'s>, RunError> {
        self.nest()?;
        let at = self.at();
        let kind = self.expr_kind()?;
        self.depth -= 1;
        Ok(Expr { at, kind })
    }

    fn expr_kind(&mut self) -> Result<ExprKind<'s>, RunError> {
        if let Some(literal) = self.literal()? {
            return Ok(ExprKind::Literal(literal));
        }
        let Tok::Kw(kw) = *self.peek() else {
            return match self.peek() {
                Tok::Ident(_) if *self.peek_at(1) == Tok::Kw(Kw::Iz) => self.call(),
                Tok::Ident(_) => Ok(ExprKind::Var(self.identifier()?)),
                _ => Err(self.fail()),
            };
        };
        if kw == Kw::Srs {
            return Err(self.refuse("srs"));
        }
        if kw == Kw::It {
            return Err(self.refuse("it-expression"));
        }
        if kw == Kw::IDuz {
            return Err(self.refuse("system-command"));
        }
        self.i += 1;
        if let Some(op) = arith(kw) {
            return Ok(ExprKind::Arith(op, Box::new(self.pair()?)));
        }
        Ok(match kw {
            Kw::Maek => {
                let target = self.expr()?;
                self.accept(Kw::A);
                ExprKind::Cast(Box::new(target), self.type_name()?)
            }
            Kw::Not => ExprKind::Not(Box::new(self.expr()?)),
            Kw::BothOf => ExprKind::Logic(Logic::Both, Vec::from(self.pair()?)),
            Kw::EitherOf => ExprKind::Logic(Logic::Either, Vec::from(self.pair()?)),
            Kw::WonOf => ExprKind::Logic(Logic::Won, Vec::from(self.pair()?)),
            Kw::BothSaem => ExprKind::Same(true, Box::new(self.pair()?)),
            Kw::Diffrint => ExprKind::Same(false, Box::new(self.pair()?)),
            Kw::AllOf => ExprKind::Logic(Logic::Both, self.until_mkay()?),
            Kw::AnyOf => ExprKind::Logic(Logic::Either, self.until_mkay()?),
            Kw::Smoosh => ExprKind::Smoosh(self.until_mkay()?),
            _ => {
                self.i -= 1;
                return Err(self.fail());
            }
        })
    }

    /// A literal, when the next token is one; a NUMBAR is refused (no floats here).
    pub(super) fn literal(&mut self) -> Result<Option<Literal<'s>>, RunError> {
        let literal = match *self.peek() {
            Tok::Troof(b) => Literal::Troof(b),
            Tok::Numbr(n) => Literal::Numbr(n),
            Tok::Yarn(s) => Literal::Yarn(s),
            Tok::Numbar => return Err(self.refuse("numbar")),
            _ => return Ok(None),
        };
        self.i += 1;
        Ok(Some(literal))
    }

    fn pair(&mut self) -> Result<[Expr<'s>; 2], RunError> {
        let a = self.expr()?;
        self.accept(Kw::An);
        Ok([a, self.expr()?])
    }

    fn until_mkay(&mut self) -> Result<Vec<Expr<'s>>, RunError> {
        let mut args = Vec::new();
        loop {
            args.push(self.expr()?);
            if self.accept(Kw::Mkay) {
                return Ok(args);
            }
            self.accept(Kw::An);
        }
    }

    /// `I IZ name [YR e [AN YR e]…] MKAY`.
    fn call(&mut self) -> Result<ExprKind<'s>, RunError> {
        self.scope()?;
        self.expect(Kw::Iz)?;
        let name = self.identifier()?;
        let mut args = Vec::new();
        if self.accept(Kw::Yr) {
            args.push(self.expr()?);
            while self.accept(Kw::AnYr) {
                args.push(self.expr()?);
            }
        }
        self.expect(Kw::Mkay)?;
        Ok(ExprKind::Call(name, args))
    }

    /// The update of a function loop, `I IZ name YR var MKAY`, and its variable.
    pub(super) fn unary_call(&mut self) -> Result<(Expr<'s>, &'s [u8]), RunError> {
        let at = self.at();
        self.scope()?;
        self.expect(Kw::Iz)?;
        let name = self.identifier()?;
        self.expect(Kw::Yr)?;
        let arg = self.expr()?;
        let ExprKind::Var(var) = arg.kind else {
            return Err(self.fail());
        };
        let arg = Expr {
            at: arg.at,
            kind: ExprKind::Var(var),
        };
        self.expect(Kw::Mkay)?;
        let kind = ExprKind::Call(name, vec![arg]);
        Ok((Expr { at, kind }, var))
    }
}
