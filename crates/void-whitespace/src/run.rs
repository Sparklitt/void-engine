//! The machine: a value stack, a heap, a call stack and the input, one instruction per step.

use std::collections::BTreeMap;

use void_stage::{Budget, Meter, Ran, RunError};

use crate::parse::{Instr, Op};

/// What an instruction does to the program counter.
enum Next {
    On,
    Goto(usize),
    Halt,
}

struct Machine<'a> {
    stack: Vec<i64>,
    calls: Vec<usize>,
    heap: BTreeMap<i64, i64>,
    input: &'a [u8],
    /// The byte offset of the instruction running, for errors.
    at: usize,
}

/// Runs a parsed program from its first instruction until `end`.
pub(crate) fn run(program: &[Instr], input: &[u8], budget: Budget) -> Result<Ran, RunError> {
    let mut meter = Meter::new(budget);
    let mut m = Machine {
        stack: Vec::new(),
        calls: Vec::new(),
        heap: BTreeMap::new(),
        input,
        at: 0,
    };
    let mut pc = 0;
    loop {
        let instr = program.get(pc).ok_or(RunError::Program {
            kind: "no-end",
            at: None,
        })?;
        meter.step()?;
        m.at = instr.at;
        pc += 1;
        match m.execute(instr.op, pc, &mut meter)? {
            Next::On => {}
            Next::Goto(target) => pc = target,
            Next::Halt => return Ok(meter.finish()),
        }
    }
}

impl Machine<'_> {
    fn execute(&mut self, op: Op, pc: usize, meter: &mut Meter) -> Result<Next, RunError> {
        match op {
            Op::Push(_) | Op::Dup | Op::Copy(_) | Op::Slide(_) | Op::Swap | Op::Discard => {
                self.stack_op(op)?;
            }
            Op::Add | Op::Sub | Op::Mul | Op::Div | Op::Mod => self.arithmetic(op)?,
            Op::Store => {
                let value = self.pop()?;
                let address = self.address()?;
                self.heap.insert(address, value);
            }
            Op::Retrieve => {
                let address = self.address()?;
                let value = *self.heap.get(&address).ok_or(self.error("heap-unset"))?;
                self.stack.push(value);
            }
            Op::Label => {}
            Op::Call(target) => {
                self.calls.push(pc);
                return Ok(Next::Goto(target));
            }
            Op::Jump(target) => return Ok(Next::Goto(target)),
            Op::IfZero(target) => return Ok(branch(self.pop()? == 0, target)),
            Op::IfNegative(target) => return Ok(branch(self.pop()? < 0, target)),
            Op::Return => {
                let back = self.calls.pop().ok_or(self.error("return-outside-call"))?;
                return Ok(Next::Goto(back));
            }
            Op::End => return Ok(Next::Halt),
            Op::PutChar => {
                let code = self.pop()?;
                let c = u32::try_from(code)
                    .ok()
                    .and_then(char::from_u32)
                    .ok_or(self.error("invalid-character"))?;
                meter.emit(c.to_string().as_bytes())?;
            }
            Op::PutNumber => {
                let n = self.pop()?;
                meter.emit(n.to_string().as_bytes())?;
            }
            Op::ReadChar => {
                let address = self.address()?;
                let c = self.read_char()?;
                self.heap.insert(address, i64::from(u32::from(c)));
            }
            Op::ReadNumber => {
                let address = self.address()?;
                let n = self.read_number()?;
                self.heap.insert(address, n);
            }
        }
        Ok(Next::On)
    }

    /// Push, dup, copy, slide, swap and discard.
    fn stack_op(&mut self, op: Op) -> Result<(), RunError> {
        match op {
            Op::Push(n) => self.stack.push(n),
            Op::Dup => {
                let top = self.pick(0)?;
                self.stack.push(top);
            }
            Op::Copy(n) => {
                let value = self.pick(n)?;
                self.stack.push(value);
            }
            Op::Slide(n) => self.slide(n)?,
            Op::Swap => {
                let (a, b) = (self.pop()?, self.pop()?);
                self.stack.extend([a, b]);
            }
            _ => {
                self.pop()?;
            }
        }
        Ok(())
    }

    /// The item `n` places below the top (0 is the top).
    fn pick(&self, n: i64) -> Result<i64, RunError> {
        let n = usize::try_from(n).map_err(|_| self.error("negative-argument"))?;
        self.stack
            .len()
            .checked_sub(n + 1)
            .map(|i| self.stack[i])
            .ok_or(self.error("empty-stack"))
    }

    /// Drops `n` items under the top, keeping the top.
    fn slide(&mut self, n: i64) -> Result<(), RunError> {
        let n = usize::try_from(n).map_err(|_| self.error("negative-argument"))?;
        let top = self.pop()?;
        let keep = self.stack.len().checked_sub(n).ok_or(self.error("empty-stack"))?;
        self.stack.truncate(keep);
        self.stack.push(top);
        Ok(())
    }

    /// Pops `b`, then `a`, pushes `a op b`; division and modulo floor, as Haskell's `div` and `mod`.
    fn arithmetic(&mut self, op: Op) -> Result<(), RunError> {
        let (b, a) = (self.pop()?, self.pop()?);
        if b == 0 && matches!(op, Op::Div | Op::Mod) {
            return Err(self.error("division-by-zero"));
        }
        let value = match op {
            Op::Add => a.checked_add(b),
            Op::Sub => a.checked_sub(b),
            Op::Mul => a.checked_mul(b),
            Op::Div => floor_div(a, b),
            _ => floor_mod(a, b),
        };
        self.stack.push(value.ok_or(self.error("overflow"))?);
        Ok(())
    }

    fn address(&mut self) -> Result<i64, RunError> {
        let address = self.pop()?;
        if address < 0 {
            return Err(self.error("negative-address"));
        }
        Ok(address)
    }

    /// One UTF-8 character of the input.
    fn read_char(&mut self) -> Result<char, RunError> {
        if self.input.is_empty() {
            return Err(self.error("end-of-input"));
        }
        let c = self
            .input
            .utf8_chunks()
            .next()
            .and_then(|chunk| chunk.valid().chars().next())
            .ok_or(self.error("input-not-utf8"))?;
        self.input = &self.input[c.len_utf8()..];
        Ok(c)
    }

    /// One line of the input as a decimal integer: an optional `-` and digits, blanks around them, as both
    /// Haskell's `read` and Python's `int` take it.
    fn read_number(&mut self) -> Result<i64, RunError> {
        if self.input.is_empty() {
            return Err(self.error("end-of-input"));
        }
        let end = self.input.iter().position(|b| *b == b'\n');
        let line = &self.input[..end.unwrap_or(self.input.len())];
        self.input = &self.input[end.map_or(self.input.len(), |e| e + 1)..];
        let text = line.trim_ascii();
        let digits = text.strip_prefix(b"-").unwrap_or(text);
        if digits.is_empty() || !digits.iter().all(u8::is_ascii_digit) {
            return Err(self.error("not-a-number"));
        }
        std::str::from_utf8(text)
            .ok()
            .and_then(|s| s.parse().ok())
            .ok_or(self.error("overflow"))
    }

    fn pop(&mut self) -> Result<i64, RunError> {
        self.stack.pop().ok_or(self.error("empty-stack"))
    }

    fn error(&self, kind: &'static str) -> RunError {
        RunError::Program {
            kind,
            at: Some(self.at),
        }
    }
}

fn branch(taken: bool, target: usize) -> Next {
    if taken { Next::Goto(target) } else { Next::On }
}

fn floor_div(a: i64, b: i64) -> Option<i64> {
    let q = a.checked_div(b)?;
    if a % b != 0 && (a < 0) != (b < 0) {
        q.checked_sub(1)
    } else {
        Some(q)
    }
}

fn floor_mod(a: i64, b: i64) -> Option<i64> {
    let r = a.checked_rem(b)?;
    Some(if r != 0 && (r < 0) != (b < 0) { r + b } else { r })
}
