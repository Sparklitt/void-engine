//! Runs the statements as the reference's commands do: values are integers, `lmao` and `roflmao` keep the low byte,
//! a `4` loop steps its variable by one without wrapping, `tldr` leaves the innermost loop, `stfu` the program.

use std::collections::VecDeque;

use void_stage::{Budget, Meter, Ran, RunError};

use crate::error;
use crate::parse::{Op, Operand, Program, Stmt, Test};

/// What a block did besides running to its end.
enum Flow {
    Next,
    Break,
    Exit,
}

struct Machine<'a> {
    vars: Vec<Option<i64>>,
    deque: VecDeque<i64>,
    input: &'a [u8],
    read: usize,
    meter: Meter,
}

pub(crate) fn run(program: &Program, input: &[u8], budget: Budget) -> Result<Ran, RunError> {
    let mut m = Machine {
        vars: vec![None; program.variables],
        deque: VecDeque::new(),
        input,
        read: 0,
        meter: Meter::new(budget),
    };
    m.block(&program.body)?;
    Ok(m.meter.finish())
}

/// The reference keeps the low eight bits after `lmao` and `roflmao` (`Globals.adjustValue`).
fn low_byte(x: i64) -> i64 {
    x & i64::from(u8::MAX)
}

fn holds(test: Test, l: i64, r: i64) -> bool {
    match test {
        Test::Equal => l == r,
        Test::NotEqual => l != r,
        Test::Greater => l > r,
        Test::NotGreater => l <= r,
    }
}

impl Machine<'_> {
    fn block(&mut self, body: &[Stmt]) -> Result<Flow, RunError> {
        for s in body {
            self.meter.step()?;
            match self.stmt(s)? {
                Flow::Next => {}
                flow => return Ok(flow),
            }
        }
        Ok(Flow::Next)
    }

    /// A variable's value; reading one never set is refused, as the reference does.
    fn get(&self, var: usize, at: usize) -> Result<i64, RunError> {
        self.vars.get(var).copied().flatten().ok_or(error("uninitialised", at))
    }

    fn set(&mut self, var: usize, x: i64) {
        if let Some(v) = self.vars.get_mut(var) {
            *v = Some(x);
        }
    }

    fn value(&self, x: Operand, at: usize) -> Result<i64, RunError> {
        match x {
            Operand::Var(v) => self.get(v, at),
            Operand::Num(n) => Ok(n),
        }
    }

    fn stmt(&mut self, s: &Stmt) -> Result<Flow, RunError> {
        let at = s.at;
        match &s.op {
            Op::Set(v, x) => {
                let x = self.value(*x, at)?;
                self.set(*v, x);
            }
            Op::Print(v) => {
                let b = u8::try_from(self.get(*v, at)?).map_err(|_| error("print-range", at))?;
                self.meter.emit(&[b])?;
            }
            Op::Read(v) => {
                let b = self.input.get(self.read).copied().unwrap_or(u8::MAX);
                self.read = (self.read + 1).min(self.input.len());
                self.set(*v, i64::from(b));
            }
            Op::Add(v, n) => {
                let x = self.get(*v, at)?;
                self.set(*v, low_byte(x + n));
            }
            Op::Push(v) => {
                let x = self.get(*v, at)?;
                self.deque.push_front(x);
            }
            Op::Pop(v) | Op::Dequeue(v) => {
                let x = if matches!(s.op, Op::Pop(_)) {
                    self.deque.pop_front()
                } else {
                    self.deque.pop_back()
                };
                self.set(*v, x.unwrap_or(0));
            }
            Op::Sleep(x) => {
                if self.value(*x, at)? < 0 {
                    return Err(error("sleep-range", at));
                }
            }
            Op::Exit => return Ok(Flow::Exit),
            Op::Break => return Ok(Flow::Break),
            Op::If {
                left,
                test,
                right,
                body,
            } => {
                let (l, r) = (self.value(*left, at)?, self.value(*right, at)?);
                if holds(*test, l, r) {
                    return self.block(body);
                }
            }
            Op::Loop(body) => return self.forever(body),
            Op::For { var, from, to, body } => return self.for_loop(*var, (*from, *to), body, at),
        }
        Ok(Flow::Next)
    }

    /// `rtfm`: the body until it breaks or exits, a step per turn.
    fn forever(&mut self, body: &[Stmt]) -> Result<Flow, RunError> {
        loop {
            self.meter.step()?;
            match self.block(body)? {
                Flow::Next => {}
                Flow::Break => return Ok(Flow::Next),
                Flow::Exit => return Ok(Flow::Exit),
            }
        }
    }

    /// The bounds are read once; the variable may change in the body, and is checked against the end each turn.
    fn for_loop(
        &mut self,
        var: usize,
        (from, to): (Operand, Operand),
        body: &[Stmt],
        at: usize,
    ) -> Result<Flow, RunError> {
        let (from, to) = (self.value(from, at)?, self.value(to, at)?);
        let up = from <= to;
        self.set(var, from);
        loop {
            self.meter.step()?;
            let x = self.get(var, at)?;
            if (up && x > to) || (!up && x < to) {
                return Ok(Flow::Next);
            }
            match self.block(body)? {
                Flow::Next => {}
                Flow::Break => return Ok(Flow::Next),
                Flow::Exit => return Ok(Flow::Exit),
            }
            let x = self.get(var, at)?;
            self.set(var, if up { x + 1 } else { x - 1 });
        }
    }
}
