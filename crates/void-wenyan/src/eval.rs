//! Runs statements. Every statement, loop turn and call is a step (E01). Values a statement leaves wait on the
//! frame's pending list until `書之` prints them, `名之曰` names them or `其` takes the last.

use crate::constants::eval::CALL_DEPTH;
use std::collections::BTreeMap;

use void_stage::{Meter, RunError};

use crate::ast::{Cond, Kind, Operand, Stmt};
use crate::lex::error;
use crate::value::{Value, arith, compare, fault, length, list_mut, show};

/// What `書之` prints between two values, and after the last (as `console.log` does).
const BETWEEN: &str = " ";
const LINE_END: &str = "\n";

/// What a block ends with.
enum Flow<'p> {
    Next,
    Break,
    Continue,
    Return(Value<'p>),
}

pub struct Machine<'p> {
    pub meter: Meter,
    /// Named values, innermost scope last; a call opens a scope and closes it on return.
    scopes: Vec<BTreeMap<String, Value<'p>>>,
    /// Values left and not yet taken, per call.
    pending: Vec<Vec<Value<'p>>>,
}

impl<'p> Machine<'p> {
    pub fn new(meter: Meter) -> Self {
        Self {
            meter,
            scopes: vec![BTreeMap::new()],
            pending: vec![Vec::new()],
        }
    }

    pub fn run(&mut self, body: &'p [Stmt]) -> Result<(), RunError> {
        match self.block(body)? {
            Flow::Next | Flow::Return(_) => Ok(()),
            Flow::Break | Flow::Continue => Err(error("outside-loop", 0)),
        }
    }

    fn block(&mut self, body: &'p [Stmt]) -> Result<Flow<'p>, RunError> {
        for s in body {
            self.meter.step()?;
            match self.stmt(s).map_err(|e| locate(e, s.at))? {
                Flow::Next => {}
                other => return Ok(other),
            }
        }
        Ok(Flow::Next)
    }

    fn leave(&mut self, v: Value<'p>) {
        if let Some(p) = self.pending.last_mut() {
            p.push(v);
        }
    }

    fn pending(&mut self) -> &mut Vec<Value<'p>> {
        let last = self.pending.len() - 1;
        &mut self.pending[last]
    }

    fn get(&mut self, o: &Operand) -> Result<Value<'p>, RunError> {
        Ok(match o {
            Operand::Num(n) => Value::Num(*n),
            Operand::Str(s) => Value::Str(s.clone()),
            Operand::Bool(b) => Value::Bool(*b),
            Operand::Name(n) => self.lookup(n)?.clone(),
            Operand::Its => {
                let v = self.pending().pop().ok_or(fault("nothing-left"))?;
                self.pending().clear();
                v
            }
        })
    }

    fn lookup(&mut self, name: &str) -> Result<&mut Value<'p>, RunError> {
        self.scopes
            .iter_mut()
            .rev()
            .find_map(|s| s.get_mut(name))
            .ok_or(fault("unknown-name"))
    }

    fn stmt(&mut self, s: &'p Stmt) -> Result<Flow<'p>, RunError> {
        match &s.kind {
            Kind::Declare { count, ty, values } => self.declare(*count, ty, values)?,
            Kind::Name(names) => self.name(names)?,
            Kind::Print => self.print()?,
            Kind::Discard => self.pending().clear(),
            Kind::Assign { name, index, value } => self.assign(name, index.as_ref(), value)?,
            Kind::Arith { op, a, b } => {
                let v = arith(*op, self.get(a)?, self.get(b)?)?;
                self.leave(v);
            }
            Kind::Or(a, b) | Kind::And(a, b) => {
                let (a, b) = (self.get(a)?, self.get(b)?);
                let pick_a = a.truthy() == matches!(s.kind, Kind::Or(..));
                self.leave(if pick_a { a } else { b });
            }
            Kind::Not(a) => {
                let v = Value::Bool(!self.get(a)?.truthy());
                self.leave(v);
            }
            Kind::Push(a) => {
                let v = self.get(a)?;
                self.leave(v);
            }
            Kind::Length(a) => {
                let v = length(&self.get(a)?)?;
                self.leave(v);
            }
            Kind::Index(a, i) => {
                let (list, i) = (self.get(a)?, self.get(i)?);
                let v = list_mut(&mut list.clone(), &i)?.clone();
                self.leave(v);
            }
            Kind::Append { list, values } => {
                let vs = values.iter().map(|v| self.get(v)).collect::<Result<Vec<_>, _>>()?;
                match self.lookup(list)? {
                    Value::List(l) => l.extend(vs),
                    _ => return Err(fault("type")),
                }
            }
            Kind::Concat(first, rest) => self.concat(first, rest)?,
            Kind::Define { name, func } => {
                let scope = self.scopes.len() - 1;
                self.scopes[scope].insert(name.clone(), Value::Func(func));
            }
            Kind::Call { name, args } => {
                let v = self.call(name, args)?;
                self.leave(v);
            }
            _ => return self.flow(s),
        }
        Ok(Flow::Next)
    }

    fn flow(&mut self, s: &'p Stmt) -> Result<Flow<'p>, RunError> {
        match &s.kind {
            Kind::If { arms, otherwise } => {
                for (cond, body) in arms {
                    if self.test(cond)? {
                        return self.block(body);
                    }
                }
                self.block(otherwise)
            }
            Kind::Repeat(n, body) => {
                let n = match self.get(n)? {
                    Value::Num(n) if n >= 0 => n,
                    _ => return Err(fault("type")),
                };
                for _ in 0..n {
                    if let Some(out) = self.turn(body)? {
                        return Ok(out);
                    }
                }
                Ok(Flow::Next)
            }
            Kind::Forever(body) => loop {
                if let Some(out) = self.turn(body)? {
                    return Ok(out);
                }
            },
            Kind::ForEach { list, item, body } => {
                let Value::List(items) = self.get(list)? else {
                    return Err(fault("type"));
                };
                for v in items {
                    let scope = self.scopes.len() - 1;
                    self.scopes[scope].insert(item.clone(), v);
                    if let Some(out) = self.turn(body)? {
                        return Ok(out);
                    }
                }
                Ok(Flow::Next)
            }
            Kind::Break => Ok(Flow::Break),
            Kind::Continue => Ok(Flow::Continue),
            Kind::Return(v) => {
                let v = match v {
                    Some(o) => self.get(o)?,
                    None => Value::Nothing,
                };
                Ok(Flow::Return(v))
            }
            _ => Err(fault("statement")),
        }
    }

    /// One turn of a loop: `Some` when the loop ends here (a break ends it quietly, a return passes up).
    fn turn(&mut self, body: &'p [Stmt]) -> Result<Option<Flow<'p>>, RunError> {
        self.meter.step()?;
        Ok(match self.block(body)? {
            Flow::Next | Flow::Continue => None,
            Flow::Break => Some(Flow::Next),
            r @ Flow::Return(_) => Some(r),
        })
    }

    fn test(&mut self, cond: &Cond) -> Result<bool, RunError> {
        Ok(match cond {
            Cond::Truthy(a) => self.get(a)?.truthy(),
            Cond::Falsy(a) => !self.get(a)?.truthy(),
            Cond::Compare(a, cmp, b) => compare(&self.get(a)?, *cmp, &self.get(b)?)?,
        })
    }

    fn declare(&mut self, count: usize, ty: &str, values: &[Operand]) -> Result<(), RunError> {
        if values.len() > count {
            return Err(fault("declare-count"));
        }
        for v in values {
            let v = self.get(v)?;
            self.leave(v);
        }
        for _ in values.len()..count {
            self.leave(match ty {
                "數" => Value::Num(0),
                "言" => Value::Str(String::new()),
                "爻" => Value::Bool(false),
                _ => Value::List(Vec::new()),
            });
        }
        Ok(())
    }

    fn name(&mut self, names: &[String]) -> Result<(), RunError> {
        let left = std::mem::take(self.pending());
        let from = left.len().checked_sub(names.len()).ok_or(fault("nothing-left"))?;
        let scope = self.scopes.len() - 1;
        for (n, v) in names.iter().zip(left.into_iter().skip(from)) {
            self.scopes[scope].insert(n.clone(), v);
        }
        Ok(())
    }

    fn print(&mut self) -> Result<(), RunError> {
        let left = std::mem::take(self.pending());
        let words = left.iter().map(show).collect::<Result<Vec<_>, _>>()?;
        let line = words.join(BETWEEN) + LINE_END;
        self.meter.emit(line.as_bytes())
    }

    fn assign(&mut self, name: &str, index: Option<&Operand>, value: &Operand) -> Result<(), RunError> {
        let value = self.get(value)?;
        let index = index.map(|i| self.get(i)).transpose()?;
        let slot = self.lookup(name)?;
        match index {
            None => *slot = value,
            Some(i) => *list_mut(slot, &i)? = value,
        }
        Ok(())
    }

    fn concat(&mut self, first: &Operand, rest: &[Operand]) -> Result<(), RunError> {
        let Value::List(mut all) = self.get(first)? else {
            return Err(fault("type"));
        };
        for o in rest {
            match self.get(o)? {
                Value::List(l) => all.extend(l),
                _ => return Err(fault("type")),
            }
        }
        self.leave(Value::List(all));
        Ok(())
    }

    fn call(&mut self, name: &str, args: &[Operand]) -> Result<Value<'p>, RunError> {
        self.meter.step()?;
        let Value::Func(func) = self.lookup(name)?.clone() else {
            return Err(fault("not-a-function"));
        };
        if func.params.len() != args.len() {
            return Err(fault("arity"));
        }
        if self.pending.len() > CALL_DEPTH {
            return Err(fault("call-depth"));
        }
        let args = args.iter().map(|a| self.get(a)).collect::<Result<Vec<_>, _>>()?;
        self.scopes.push(func.params.iter().cloned().zip(args).collect());
        self.pending.push(Vec::new());
        let out = self.block(&func.body);
        self.scopes.pop();
        self.pending.pop();
        Ok(match out? {
            Flow::Return(v) => v,
            Flow::Next => Value::Nothing,
            Flow::Break | Flow::Continue => return Err(fault("outside-loop")),
        })
    }
}

fn locate(e: RunError, at: usize) -> RunError {
    match e {
        RunError::Program { kind, at: None } => RunError::Program { kind, at: Some(at) },
        other => other,
    }
}
