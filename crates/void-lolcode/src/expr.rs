//! Evaluating expressions as lci 0.11.2 does: operands left to right, arithmetic on 64-bit integers (an overflow,
//! which C leaves undefined, is refused), `BOTH SAEM` false across types, logic short-circuiting as lci's does.

use void_stage::RunError;

use crate::ast::{Arith, Expr, ExprKind, Literal, Logic};
use crate::eval::Machine;
use crate::lex::error;
use crate::value::{Value, yarn};

impl<'p, 's> Machine<'p, 's> {
    pub fn eval(&mut self, expr: &'p Expr<'s>, frame: usize) -> Result<Value, RunError> {
        self.meter.step()?;
        self.enter(expr.at)?;
        let value = self.eval_kind(expr, frame);
        self.leave();
        value
    }

    /// Each kind of expression has its own function, so a deep recursion keeps only the frames it uses on the stack.
    fn eval_kind(&mut self, expr: &'p Expr<'s>, frame: usize) -> Result<Value, RunError> {
        let at = expr.at;
        match &expr.kind {
            ExprKind::Literal(Literal::Troof(b)) => Ok(Value::Troof(*b)),
            ExprKind::Literal(Literal::Numbr(n)) => Ok(Value::Numbr(*n)),
            ExprKind::Literal(Literal::Yarn(s)) => Ok(Value::Yarn(s.to_vec())),
            ExprKind::Var(name) => self.lookup(name, frame).cloned().ok_or_else(|| error("undeclared", at)),
            ExprKind::Cast(target, ty) => {
                let v = self.eval(target, frame)?;
                self.cast(&v, *ty, frame, at)
            }
            ExprKind::Call(name, args) => self.call_expr(name, args, frame, at),
            ExprKind::Arith(op, operands) => self.arith_expr(*op, operands, frame, at),
            ExprKind::Logic(op, args) => self.logic(*op, args, frame).map(Value::Troof),
            ExprKind::Not(operand) => {
                let v = self.eval(operand, frame)?;
                Ok(Value::Troof(!self.truth(&v, frame, operand.at)?))
            }
            ExprKind::Same(equal, operands) => {
                let [lhs, rhs] = operands.as_ref();
                let left = self.eval(lhs, frame)?;
                let right = self.eval(rhs, frame)?;
                Ok(Value::Troof(same(&left, &right, at)? == *equal))
            }
            ExprKind::Smoosh(args) => self.smoosh(args, frame, at),
        }
    }

    fn call_expr(&mut self, name: &[u8], args: &'p [Expr<'s>], frame: usize, at: usize) -> Result<Value, RunError> {
        let index = match self.lookup(name, frame) {
            Some(Value::Func(index)) => *index,
            Some(_) => return Err(error("not-a-function", at)),
            None => return Err(error("undeclared", at)),
        };
        if self.prog.funcs[index].params.len() != args.len() {
            return Err(error("arity", at));
        }
        let mut values = Vec::with_capacity(args.len());
        for arg in args {
            values.push(self.eval(arg, frame)?);
        }
        self.call(index, values, frame, at)
    }

    fn arith_expr(
        &mut self,
        op: Arith,
        operands: &'p [Expr<'s>; 2],
        frame: usize,
        at: usize,
    ) -> Result<Value, RunError> {
        let [lhs, rhs] = operands;
        let left = self.eval(lhs, frame)?;
        let right = self.eval(rhs, frame)?;
        let left = self.arith_operand(&left, frame, lhs.at)?;
        let right = self.arith_operand(&right, frame, rhs.at)?;
        arith(op, left, right, at).map(Value::Numbr)
    }

    fn smoosh(&mut self, args: &'p [Expr<'s>], frame: usize, at: usize) -> Result<Value, RunError> {
        let mut out = Vec::new();
        for arg in args {
            let v = self.eval(arg, frame)?;
            out.extend(self.implicit_yarn(&v, frame, arg.at, 0)?);
        }
        yarn(out, at)
    }

    /// `BOTH OF`, `EITHER OF`, `WON OF`, `ALL OF`, `ANY OF`: lci stops at the first FAIL of an AND, the first WIN of
    /// an OR.
    fn logic(&mut self, op: Logic, args: &'p [Expr<'s>], frame: usize) -> Result<bool, RunError> {
        let mut acc = false;
        for (n, a) in args.iter().enumerate() {
            let v = self.eval(a, frame)?;
            let t = self.logic_operand(&v, frame, a.at)?;
            acc = match (n, op) {
                (0, _) => t,
                (_, Logic::Both) => acc && t,
                (_, Logic::Either) => acc || t,
                (_, Logic::Won) => acc != t,
            };
            if (op == Logic::Both && !acc) || (op == Logic::Either && acc) {
                break;
            }
        }
        Ok(acc)
    }
}

fn arith(op: Arith, x: i64, y: i64, at: usize) -> Result<i64, RunError> {
    if matches!(op, Arith::Quoshunt | Arith::Mod) && y == 0 {
        return Err(error("division-by-zero", at));
    }
    let r = match op {
        Arith::Sum => x.checked_add(y),
        Arith::Diff => x.checked_sub(y),
        Arith::Produkt => x.checked_mul(y),
        Arith::Quoshunt => x.checked_div(y),
        Arith::Mod => x.checked_rem(y),
        Arith::Biggr => Some(x.max(y)),
        Arith::Smallr => Some(x.min(y)),
    };
    r.ok_or_else(|| error("overflow", at))
}

/// `BOTH SAEM`: values of different types are never the same; two functions cannot be compared in lci.
fn same(a: &Value, b: &Value, at: usize) -> Result<bool, RunError> {
    match (a, b) {
        (Value::Func(_), Value::Func(_)) => Err(error("func-compare", at)),
        _ => Ok(a == b),
    }
}
