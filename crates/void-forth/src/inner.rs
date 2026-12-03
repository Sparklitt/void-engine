//! The inner interpreter: runs compiled definitions, with calls and loops on the return stack.

use void_stage::RunError;

use crate::fault;
use crate::outer::{Vm, Word, locate};
use crate::prims::Prim;

/// One compiled instruction. Branch targets are indices into the compiled code.
#[derive(Clone, Copy, Debug)]
pub enum Instr {
    /// Runs the dictionary entry with this execution token.
    Call(usize),
    Lit(i64),
    Branch(usize),
    /// Branches when the top of the stack is zero.
    Branch0(usize),
    /// Moves limit and index to the return stack.
    Do,
    /// As `Do`, or branches past the loop when limit and index are equal.
    QDo(usize),
    /// Adds one to the index; branches back to the body until the index reaches the limit.
    Loop(usize),
    /// As `Loop`, adding the top of the stack.
    PlusLoop(usize),
    /// Drops the loop's limit and index and branches past it.
    Leave(usize),
    Unloop,
    Exit,
}

/// Whether the program goes on after a word.
pub enum Flow {
    Go,
    Bye,
}

/// The return address that hands control back to the outer interpreter; no code index is negative.
const TO_OUTER: i64 = -1;

impl Vm<'_> {
    /// Runs the entry `xt` from the outer interpreter.
    pub fn execute(&mut self, xt: usize) -> Result<Flow, RunError> {
        let entry = self.dict.get(xt).ok_or_else(|| fault("invalid-xt"))?;
        match entry.word {
            Word::Prim(Prim::Bye) => Ok(Flow::Bye),
            Word::Prim(Prim::Execute) => {
                let xt = usize::try_from(self.m.pop()?).map_err(|_| fault("invalid-xt"))?;
                self.execute(xt)
            }
            Word::Prim(p) => self.m.prim(p).map(|()| Flow::Go),
            Word::Constant(v) | Word::Address(v) => self.m.push(v).map(|()| Flow::Go),
            Word::Colon(start) => self.inner(start),
        }
    }

    /// Runs compiled code from `start` until its definition returns to the outer interpreter.
    fn inner(&mut self, start: usize) -> Result<Flow, RunError> {
        let base = self.m.rstack.len();
        self.m.rpush(TO_OUTER)?;
        let mut ip = start;
        loop {
            self.m.meter.step()?;
            let (instr, at) = self
                .code
                .get(ip)
                .copied()
                .zip(self.at.get(ip).copied())
                .ok_or_else(|| fault("return-stack"))?;
            ip += 1;
            if let Some(flow) = self.instr(instr, &mut ip, base).map_err(|e| locate(e, at))? {
                return Ok(flow);
            }
        }
    }

    /// Runs one instruction; `Some` when control leaves compiled code.
    fn instr(&mut self, instr: Instr, ip: &mut usize, base: usize) -> Result<Option<Flow>, RunError> {
        match instr {
            Instr::Call(xt) => return self.call(xt, ip),
            Instr::Lit(v) => self.m.push(v)?,
            Instr::Branch(t) => *ip = t,
            Instr::Branch0(t) => {
                if self.m.pop()? == 0 {
                    *ip = t;
                }
            }
            Instr::Do | Instr::QDo(_) => {
                let index = self.m.pop()?;
                let limit = self.m.pop()?;
                match instr {
                    Instr::QDo(t) if index == limit => *ip = t,
                    _ => {
                        self.m.rpush(limit)?;
                        self.m.rpush(index)?;
                    }
                }
            }
            Instr::Loop(body) => self.step_loop(1, body, ip)?,
            Instr::PlusLoop(body) => {
                let n = self.m.pop()?;
                self.step_loop(n, body, ip)?;
            }
            Instr::Leave(t) => {
                self.unloop()?;
                *ip = t;
            }
            Instr::Unloop => self.unloop()?,
            Instr::Exit => {
                let to = self.m.rpop()?;
                if to == TO_OUTER && self.m.rstack.len() == base {
                    return Ok(Some(Flow::Go));
                }
                *ip = usize::try_from(to)
                    .ok()
                    .filter(|&t| t < self.code.len())
                    .ok_or_else(|| fault("return-stack"))?;
            }
        }
        Ok(None)
    }

    /// Calls entry `xt` from compiled code: a definition is entered without growing the Rust stack.
    fn call(&mut self, xt: usize, ip: &mut usize) -> Result<Option<Flow>, RunError> {
        let entry = self.dict.get(xt).ok_or_else(|| fault("invalid-xt"))?;
        match entry.word {
            Word::Prim(Prim::Bye) => return Ok(Some(Flow::Bye)),
            Word::Prim(Prim::Execute) => {
                let xt = usize::try_from(self.m.pop()?).map_err(|_| fault("invalid-xt"))?;
                return self.call(xt, ip);
            }
            Word::Prim(p) => self.m.prim(p)?,
            Word::Constant(v) | Word::Address(v) => self.m.push(v)?,
            Word::Colon(start) => {
                self.m.rpush(i64::try_from(*ip).map_err(|_| fault("internal"))?)?;
                *ip = start;
            }
        }
        Ok(None)
    }

    /// Adds `n` to the loop index; the loop ends when the index crosses the boundary between limit - 1 and limit,
    /// in either direction, as the standard's `+LOOP` says.
    fn step_loop(&mut self, n: i64, body: usize, ip: &mut usize) -> Result<(), RunError> {
        let index = self.m.rpeek(0)?;
        let limit = self.m.rpeek(1)?;
        let d = index.wrapping_sub(limit);
        let next = d.wrapping_add(n);
        if (d ^ next) & (d ^ n) < 0 {
            self.unloop()
        } else {
            let top = self.m.rstack.len() - 1;
            self.m.rstack[top] = index.wrapping_add(n);
            *ip = body;
            Ok(())
        }
    }

    fn unloop(&mut self) -> Result<(), RunError> {
        self.m.rpop()?;
        self.m.rpop().map(drop)
    }
}
