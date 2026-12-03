//! Runs the checked statements: a scope per block, every statement and every loop turn a step.

use std::collections::BTreeMap;

use void_stage::{Budget, Meter, Ran, RunError};

use crate::lex::Part;
use crate::parse::{Expr, Stmt};

#[derive(Clone, Debug)]
enum Value {
    Str(String),
    Int(i64),
    Bool(bool),
    List(Vec<Value>),
}

struct Machine {
    scopes: Vec<BTreeMap<String, Value>>,
    meter: Meter,
    budget: Budget,
}

pub(crate) fn run(body: &[Stmt], budget: Budget) -> Result<Ran, RunError> {
    let mut m = Machine {
        scopes: Vec::new(),
        meter: Meter::new(budget),
        budget,
    };
    m.block(body, BTreeMap::new())?;
    Ok(m.meter.finish())
}

/// What the parser's type check rules out; kept as an error rather than a panic.
fn mistyped() -> RunError {
    RunError::Program { kind: "type", at: None }
}

impl Machine {
    fn block(&mut self, body: &[Stmt], scope: BTreeMap<String, Value>) -> Result<(), RunError> {
        self.scopes.push(scope);
        for stmt in body {
            self.statement(stmt)?;
        }
        self.scopes.pop();
        Ok(())
    }

    fn statement(&mut self, stmt: &Stmt) -> Result<(), RunError> {
        self.meter.step()?;
        match stmt {
            Stmt::Print(e) => {
                let Value::Str(mut s) = self.eval(e)? else {
                    return Err(mistyped());
                };
                s.push('\n');
                self.meter.emit(s.as_bytes())?;
            }
            Stmt::Bind(e, name) => {
                let v = self.eval(e)?;
                match self.scopes.iter_mut().rev().find_map(|s| s.get_mut(name)) {
                    Some(slot) => *slot = v,
                    None => {
                        if let Some(scope) = self.scopes.last_mut() {
                            scope.insert(name.clone(), v);
                        }
                    }
                }
            }
            Stmt::ForIn(name, list, body) => {
                let Value::List(items) = self.eval(list)? else {
                    return Err(mistyped());
                };
                for item in items {
                    self.meter.step()?;
                    self.block(body, BTreeMap::from([(name.clone(), item)]))?;
                }
            }
            Stmt::While(cond, body) => {
                while matches!(self.eval(cond)?, Value::Bool(true)) {
                    self.meter.step()?;
                    self.block(body, BTreeMap::new())?;
                }
            }
        }
        Ok(())
    }

    fn eval(&mut self, e: &Expr) -> Result<Value, RunError> {
        Ok(match e {
            Expr::Str(parts) => {
                let mut s = String::new();
                for p in parts {
                    s.push_str(&self.part(p)?);
                }
                self.charge(s.len())?;
                Value::Str(s)
            }
            Expr::Int(n) => Value::Int(*n),
            Expr::Bool(b) => Value::Bool(*b),
            Expr::List(items) => Value::List(items.iter().map(|i| self.eval(i)).collect::<Result<_, _>>()?),
            Expr::Var(name) => {
                let v = self.var(name)?;
                if let Value::Str(s) = &v {
                    self.charge(s.len())?;
                }
                v
            }
        })
    }

    /// A string built or copied costs a step per byte; one longer than the output budget stops the run (E02).
    fn charge(&mut self, len: usize) -> Result<(), RunError> {
        let len = u64::try_from(len).unwrap_or(u64::MAX);
        if len > self.budget.output_bytes {
            return Err(RunError::OutputBudget {
                bytes: self.budget.output_bytes,
            });
        }
        for _ in 0..len {
            self.meter.step()?;
        }
        Ok(())
    }

    fn part(&self, p: &Part) -> Result<String, RunError> {
        match p {
            Part::Text(t) => Ok(t.clone()),
            Part::Int(n) => Ok(n.to_string()),
            Part::Var(name, _) => match self.var(name)? {
                Value::Str(s) => Ok(s),
                Value::Int(n) => Ok(n.to_string()),
                Value::Bool(_) | Value::List(_) => Err(mistyped()),
            },
        }
    }

    fn var(&self, name: &str) -> Result<Value, RunError> {
        self.scopes
            .iter()
            .rev()
            .find_map(|s| s.get(name))
            .cloned()
            .ok_or_else(mistyped)
    }
}
