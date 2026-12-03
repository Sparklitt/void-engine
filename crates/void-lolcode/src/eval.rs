//! Running statements as lci 0.11.2 does. Every block runs in a new scope with its own `IT`; a function runs in a
//! scope whose parent is the caller's (lci's scoping is dynamic), and returns its `IT` when it ends without
//! `FOUND YR`. A loop's variable lives in a scope around the loop and starts at 0. Every statement, expression,
//! loop turn and interpolation is a step (E01).

use crate::constants::eval::RUN_DEPTH;
use void_stage::{Meter, RunError};

use crate::ast::{Init, Literal, Loop, Program, Stmt, StmtKind, Type, Update};
use crate::lex::error;
use crate::value::{Value, yarn};

/// One scope: its variables, its `IT`, and the scope names fall back to.
pub struct Frame<'s> {
    vars: Vec<(&'s [u8], Value)>,
    pub it: Value,
    parent: Option<usize>,
}

/// How a statement list ended.
pub enum Flow {
    Next,
    Break,
    Return(Value),
}

pub struct Machine<'p, 's> {
    pub prog: &'p Program<'s>,
    pub frames: Vec<Frame<'s>>,
    pub meter: Meter,
    input: &'p [u8],
    depth: usize,
}

impl<'p, 's> Machine<'p, 's> {
    pub fn new(prog: &'p Program<'s>, input: &'p [u8], meter: Meter) -> Self {
        Self {
            prog,
            frames: Vec::new(),
            meter,
            input,
            depth: 0,
        }
    }

    /// Runs the main block; a `GTFO` or `FOUND YR` there ends the program, as in lci.
    pub fn run(&mut self) -> Result<(), RunError> {
        self.block(&self.prog.main, None).map(|_| ())
    }

    pub fn push(&mut self, parent: Option<usize>) -> usize {
        self.frames.push(Frame {
            vars: Vec::new(),
            it: Value::Noob,
            parent,
        });
        self.frames.len() - 1
    }

    pub fn lookup(&self, name: &[u8], frame: usize) -> Option<&Value> {
        let mut f = Some(frame);
        while let Some(i) = f {
            if let Some((_, v)) = self.frames[i].vars.iter().find(|(n, _)| *n == name) {
                return Some(v);
            }
            f = self.frames[i].parent;
        }
        None
    }

    fn update(&mut self, name: &[u8], frame: usize, value: Value, at: usize) -> Result<(), RunError> {
        let mut f = Some(frame);
        while let Some(i) = f {
            if let Some(slot) = self.frames[i].vars.iter_mut().find(|(n, _)| *n == name) {
                slot.1 = value;
                return Ok(());
            }
            f = self.frames[i].parent;
        }
        Err(error("undeclared", at))
    }

    fn declare(&mut self, name: &'s [u8], frame: usize, value: Value, at: usize) -> Result<(), RunError> {
        let vars = &mut self.frames[frame].vars;
        if vars.iter().any(|(n, _)| *n == name) {
            return Err(error("redeclared", at));
        }
        vars.push((name, value));
        Ok(())
    }

    /// Counts one more level of nesting; [`Machine::leave`] undoes it.
    pub fn enter(&mut self, at: usize) -> Result<(), RunError> {
        if self.depth >= RUN_DEPTH {
            return Err(error("depth", at));
        }
        self.depth += 1;
        Ok(())
    }

    pub fn leave(&mut self) {
        self.depth -= 1;
    }

    /// Runs `stmts` in a new scope under `parent`.
    pub fn block(&mut self, stmts: &'p [Stmt<'s>], parent: Option<usize>) -> Result<Flow, RunError> {
        self.enter(stmts.first().map_or(0, |s| s.at))?;
        let frame = self.push(parent);
        let flow = self.list(stmts, frame)?;
        self.frames.truncate(frame);
        self.leave();
        Ok(flow)
    }

    pub fn list(&mut self, stmts: &'p [Stmt<'s>], frame: usize) -> Result<Flow, RunError> {
        for s in stmts {
            self.meter.step()?;
            match self.stmt(s, frame)? {
                Flow::Next => {}
                flow => return Ok(flow),
            }
        }
        Ok(Flow::Next)
    }

    fn stmt(&mut self, s: &'p Stmt<'s>, frame: usize) -> Result<Flow, RunError> {
        let at = s.at;
        match &s.kind {
            StmtKind::Expr(e) => self.frames[frame].it = self.eval(e, frame)?,
            StmtKind::Visible(args, newline) => self.visible(args, *newline, frame)?,
            StmtKind::Gimmeh(name) => {
                let line = self.read_line();
                self.update(name, frame, yarn(line, at)?, at)?;
            }
            StmtKind::Declare(name, init) => self.declare_init(name, init, frame, at)?,
            StmtKind::Assign(name, e) => {
                let value = self.eval(e, frame)?;
                self.update(name, frame, value, at)?;
            }
            StmtKind::Deallocate(name) => self.update(name, frame, Value::Noob, at)?,
            StmtKind::Recast(name, ty) => self.recast(name, *ty, frame, at)?,
            StmtKind::If { yes, mebbe, no } => {
                return self.if_then(yes, mebbe, no.as_deref(), frame, at);
            }
            StmtKind::Switch { cases, default } => {
                return self.switch(cases, default.as_deref(), frame);
            }
            StmtKind::Gtfo => return Ok(Flow::Break),
            StmtKind::Found(e) => return Ok(Flow::Return(self.eval(e, frame)?)),
            StmtKind::Loop(l) => return self.repeat(l, frame, at),
            StmtKind::Define(name, index) => self.declare(name, frame, Value::Func(*index), at)?,
        }
        Ok(Flow::Next)
    }

    /// `I HAS A`: a name already in this scope is refused before the value is evaluated, as in lci.
    fn declare_init(&mut self, name: &'s [u8], init: &'p Init<'s>, frame: usize, at: usize) -> Result<(), RunError> {
        if self.frames[frame].vars.iter().any(|(n, _)| *n == name) {
            return Err(error("redeclared", at));
        }
        let value = match init {
            Init::Noob => Value::Noob,
            Init::Expr(e) => self.eval(e, frame)?,
            Init::Type(ty) => zero(*ty),
        };
        self.declare(name, frame, value, at)
    }

    fn recast(&mut self, name: &[u8], ty: Type, frame: usize, at: usize) -> Result<(), RunError> {
        let value = self
            .lookup(name, frame)
            .cloned()
            .ok_or_else(|| error("undeclared", at))?;
        let cast = self.cast(&value, ty, frame, at)?;
        self.update(name, frame, cast, at)
    }

    fn visible(&mut self, args: &'p [crate::ast::Expr<'s>], newline: bool, frame: usize) -> Result<(), RunError> {
        for e in args {
            let v = self.eval(e, frame)?;
            let text = self.implicit_yarn(&v, frame, e.at, 0)?;
            self.meter.emit(&text)?;
        }
        if newline {
            self.meter.emit(b"\n")?;
        }
        Ok(())
    }

    /// `GIMMEH`: the input up to a newline, a carriage return or a NUL, which is read and dropped.
    fn read_line(&mut self) -> Vec<u8> {
        let len = self.input.iter().position(|&b| matches!(b, 0 | b'\r' | b'\n'));
        let (line, rest) = match len {
            Some(n) => (&self.input[..n], &self.input[n + 1..]),
            None => (self.input, &self.input[self.input.len()..]),
        };
        self.input = rest;
        line.to_vec()
    }

    fn if_then(
        &mut self,
        yes: &'p [Stmt<'s>],
        mebbe: &'p [(crate::ast::Expr<'s>, Vec<Stmt<'s>>)],
        no: Option<&'p [Stmt<'s>]>,
        frame: usize,
        at: usize,
    ) -> Result<Flow, RunError> {
        let it = self.frames[frame].it.clone();
        let mut path = if self.truth(&it, frame, at)? { Some(yes) } else { None };
        if path.is_none() {
            for (guard, body) in mebbe {
                let v = self.eval(guard, frame)?;
                if self.truth(&v, frame, guard.at)? {
                    path = Some(body);
                    break;
                }
            }
        }
        match path.or(no) {
            Some(body) => self.block(body, Some(frame)),
            None => Ok(Flow::Next),
        }
    }

    /// `WTF?`: from the first case equal to `IT` (same type, same value) through the next `GTFO`; the default
    /// only when no case matched.
    fn switch(
        &mut self,
        cases: &'p [(Literal<'s>, Vec<Stmt<'s>>)],
        default: Option<&'p [Stmt<'s>]>,
        frame: usize,
    ) -> Result<Flow, RunError> {
        let it = &self.frames[frame].it;
        let first = cases.iter().position(|(l, _)| match (l, it) {
            (Literal::Troof(a), Value::Troof(b)) => a == b,
            (Literal::Numbr(a), Value::Numbr(b)) => a == b,
            (Literal::Yarn(a), Value::Yarn(b)) => *a == b.as_slice(),
            _ => false,
        });
        let Some(first) = first else {
            return match default.map(|d| self.block(d, Some(frame))).transpose()? {
                Some(Flow::Return(v)) => Ok(Flow::Return(v)),
                _ => Ok(Flow::Next),
            };
        };
        for (_, body) in &cases[first..] {
            match self.block(body, Some(frame))? {
                Flow::Next => {}
                Flow::Break => break,
                flow @ Flow::Return(_) => return Ok(flow),
            }
        }
        Ok(Flow::Next)
    }

    fn repeat(&mut self, l: &'p Loop<'s>, frame: usize, at: usize) -> Result<Flow, RunError> {
        let outer = self.push(Some(frame));
        if let Some((var, _)) = &l.var {
            self.declare(var, outer, Value::Numbr(0), at)?;
        }
        loop {
            self.meter.step()?;
            if let Some(guard) = &l.guard {
                let v = self.eval(guard, outer)?;
                if !self.truth(&v, outer, guard.at)? {
                    break;
                }
            }
            match self.block(&l.body, Some(outer))? {
                Flow::Next => {}
                Flow::Break => break,
                flow @ Flow::Return(_) => {
                    self.frames.truncate(outer);
                    return Ok(flow);
                }
            }
            if let Some((var, update)) = &l.var {
                let next = match update {
                    Update::Step(d) => match self.lookup(var, outer) {
                        Some(Value::Numbr(n)) => Value::Numbr(n.checked_add(*d).ok_or_else(|| error("overflow", at))?),
                        _ => return Err(error("loop-variable", at)),
                    },
                    Update::Call(call) => self.eval(call, outer)?,
                };
                self.update(var, outer, next, at)?;
            }
        }
        self.frames.truncate(outer);
        Ok(Flow::Next)
    }

    /// Calls function `index` with `args` (already evaluated) from `frame`.
    pub fn call(&mut self, index: usize, args: Vec<Value>, frame: usize, at: usize) -> Result<Value, RunError> {
        let prog = self.prog;
        let func = &prog.funcs[index];
        if func.params.len() != args.len() {
            return Err(error("arity", at));
        }
        let scope = self.push(Some(frame));
        for (param, value) in func.params.iter().zip(args) {
            self.declare(param, scope, value, at)?;
        }
        let result = match self.list(&func.body, scope)? {
            Flow::Next => std::mem::replace(&mut self.frames[scope].it, Value::Noob),
            Flow::Break => Value::Noob,
            Flow::Return(v) => v,
        };
        self.frames.truncate(scope);
        Ok(result)
    }
}

/// What `ITZ A <type>` starts a variable with.
fn zero(ty: Type) -> Value {
    match ty {
        Type::Noob => Value::Noob,
        Type::Troof => Value::Troof(false),
        Type::Numbr => Value::Numbr(0),
        Type::Yarn => Value::Yarn(Vec::new()),
    }
}
