//! The machine (stacks, data space, output) and the primitive words that act on it.

use void_stage::{Budget, Meter, RunError};

use crate::prims::Prim;
use crate::{CELL_BYTES, MEMORY_BYTES, STACK_CELLS, fault};

/// Forth's true flag: every bit set.
const TRUE: i64 = -1;
/// The byte `cr` prints.
const NEWLINE: u8 = b'\n';
/// The byte `space`, `spaces` and `.` print.
const BLANK: u8 = b' ';

/// The state a program runs on.
pub struct Machine {
    pub stack: Vec<i64>,
    pub rstack: Vec<i64>,
    pub memory: Vec<u8>,
    pub meter: Meter,
}

fn flag(b: bool) -> i64 {
    if b { TRUE } else { 0 }
}

impl Machine {
    pub fn new(budget: Budget) -> Self {
        Self {
            stack: Vec::new(),
            rstack: Vec::new(),
            memory: Vec::new(),
            meter: Meter::new(budget),
        }
    }

    pub fn push(&mut self, v: i64) -> Result<(), RunError> {
        if self.stack.len() >= STACK_CELLS {
            return Err(fault("stack-overflow"));
        }
        self.stack.push(v);
        Ok(())
    }

    pub fn pop(&mut self) -> Result<i64, RunError> {
        self.stack.pop().ok_or_else(|| fault("stack-underflow"))
    }

    pub fn rpush(&mut self, v: i64) -> Result<(), RunError> {
        if self.rstack.len() >= STACK_CELLS {
            return Err(fault("return-stack-overflow"));
        }
        self.rstack.push(v);
        Ok(())
    }

    pub fn rpop(&mut self) -> Result<i64, RunError> {
        self.rstack.pop().ok_or_else(|| fault("return-stack-underflow"))
    }

    /// The return stack's cell `depth` places below its top (0: the top).
    pub fn rpeek(&self, depth: usize) -> Result<i64, RunError> {
        self.rstack
            .len()
            .checked_sub(depth + 1)
            .map(|i| self.rstack[i])
            .ok_or_else(|| fault("return-stack-underflow"))
    }

    /// Runs `p`; `execute` and `bye` belong to the caller, which owns the dictionary and the run.
    pub fn prim(&mut self, p: Prim) -> Result<(), RunError> {
        match p {
            Prim::Add
            | Prim::Sub
            | Prim::Mul
            | Prim::Min
            | Prim::Max
            | Prim::Eq
            | Prim::Ne
            | Prim::Lt
            | Prim::Gt
            | Prim::And
            | Prim::Or
            | Prim::Xor => self.binary(p),
            Prim::Div | Prim::Mod | Prim::DivMod => self.divide(p),
            Prim::Negate
            | Prim::Abs
            | Prim::OnePlus
            | Prim::OneMinus
            | Prim::ZeroEq
            | Prim::ZeroLt
            | Prim::ZeroGt
            | Prim::Invert
            | Prim::Cells
            | Prim::CellPlus
            | Prim::Chars
            | Prim::CharPlus => self.unary(p),
            Prim::ToR | Prim::RFrom | Prim::RFetch | Prim::I | Prim::J => self.returns(p),
            Prim::Emit | Prim::Type | Prim::Cr | Prim::Space | Prim::Spaces => self.print(p),
            Prim::Dot | Prim::UDot | Prim::DotR => self.number(p),
            Prim::Store | Prim::Fetch | Prim::PlusStore | Prim::CStore | Prim::CFetch => self.memory(p),
            Prim::Here | Prim::Allot | Prim::Comma => self.space(p),
            Prim::True => self.push(TRUE),
            Prim::False => self.push(0),
            Prim::Execute | Prim::Bye => Err(fault("internal")),
            _ => self.shuffle(p),
        }
    }

    fn binary(&mut self, p: Prim) -> Result<(), RunError> {
        let b = self.pop()?;
        let a = self.pop()?;
        self.push(match p {
            Prim::Add => a.wrapping_add(b),
            Prim::Sub => a.wrapping_sub(b),
            Prim::Mul => a.wrapping_mul(b),
            Prim::Min => a.min(b),
            Prim::Max => a.max(b),
            Prim::Eq => flag(a == b),
            Prim::Ne => flag(a != b),
            Prim::Lt => flag(a < b),
            Prim::Gt => flag(a > b),
            Prim::And => a & b,
            Prim::Or => a | b,
            _ => a ^ b,
        })
    }

    /// E36: floored and symmetric division differ only on a negative operand; the standard leaves the choice open.
    fn divide(&mut self, p: Prim) -> Result<(), RunError> {
        let b = self.pop()?;
        let a = self.pop()?;
        if b == 0 {
            return Err(fault("division-by-zero"));
        }
        if a < 0 || b < 0 {
            return Err(fault("division-sign"));
        }
        match p {
            Prim::Div => self.push(a / b),
            Prim::Mod => self.push(a % b),
            _ => {
                self.push(a % b)?;
                self.push(a / b)
            }
        }
    }

    fn unary(&mut self, p: Prim) -> Result<(), RunError> {
        let a = self.pop()?;
        let cell = i64::try_from(CELL_BYTES).map_err(|_| fault("internal"))?;
        self.push(match p {
            Prim::Negate => a.wrapping_neg(),
            Prim::Abs => a.wrapping_abs(),
            Prim::OnePlus | Prim::CharPlus => a.wrapping_add(1),
            Prim::OneMinus => a.wrapping_sub(1),
            Prim::ZeroEq => flag(a == 0),
            Prim::ZeroLt => flag(a < 0),
            Prim::ZeroGt => flag(a > 0),
            Prim::Invert => !a,
            Prim::Cells => a.wrapping_mul(cell),
            Prim::CellPlus => a.wrapping_add(cell),
            _ => a,
        })
    }

    fn shuffle(&mut self, p: Prim) -> Result<(), RunError> {
        match p {
            Prim::Drop => self.pop().map(drop),
            Prim::Dup => self.pick(0),
            Prim::Over => self.pick(1),
            Prim::TwoDup => self.pick(1).and_then(|()| self.pick(1)),
            Prim::TwoDrop => self.pop().and_then(|_| self.pop()).map(drop),
            Prim::Pick => {
                let n = usize::try_from(self.pop()?).map_err(|_| fault("stack-underflow"))?;
                self.pick(n)
            }
            Prim::Depth => self.push(i64::try_from(self.stack.len()).map_err(|_| fault("internal"))?),
            Prim::QDup => match self.stack.last() {
                Some(&v) if v != 0 => self.push(v),
                Some(_) => Ok(()),
                None => Err(fault("stack-underflow")),
            },
            _ => self.rearrange(p),
        }
    }

    /// Copies the cell `n` below the top (0: the top) to the top.
    fn pick(&mut self, n: usize) -> Result<(), RunError> {
        let i = self
            .stack
            .len()
            .checked_sub(n + 1)
            .ok_or_else(|| fault("stack-underflow"))?;
        self.push(self.stack[i])
    }

    fn rearrange(&mut self, p: Prim) -> Result<(), RunError> {
        let b = self.pop()?;
        let a = self.pop()?;
        match p {
            Prim::Swap => self.push(b).and_then(|()| self.push(a)),
            Prim::Nip => self.push(b),
            Prim::Tuck => self.push(b).and_then(|()| self.push(a)).and_then(|()| self.push(b)),
            _ => {
                // rot: ( x a b -- a b x )
                let x = self.pop()?;
                self.push(a)?;
                self.push(b)?;
                self.push(x)
            }
        }
    }

    fn returns(&mut self, p: Prim) -> Result<(), RunError> {
        match p {
            Prim::ToR => {
                let v = self.pop()?;
                self.rpush(v)
            }
            Prim::RFrom => {
                let v = self.rpop()?;
                self.push(v)
            }
            Prim::RFetch | Prim::I => self.push(self.rpeek(0)?),
            // Inside two loops the return stack holds limit, index, limit, index: the outer index is third.
            _ => self.push(self.rpeek(2)?),
        }
    }

    fn print(&mut self, p: Prim) -> Result<(), RunError> {
        match p {
            Prim::Emit => {
                let c = u8::try_from(self.pop()?).map_err(|_| fault("emit-range"))?;
                self.meter.emit(&[c])
            }
            Prim::Type => {
                let len = self.pop()?;
                let addr = self.pop()?;
                let range = self.range(addr, len)?;
                let bytes = self.memory[range].to_vec();
                self.meter.emit(&bytes)
            }
            Prim::Cr => self.meter.emit(&[NEWLINE]),
            Prim::Space => self.meter.emit(&[BLANK]),
            _ => {
                let n = usize::try_from(self.pop()?).unwrap_or(0);
                self.meter.emit(&vec![BLANK; n.min(MEMORY_BYTES)])
            }
        }
    }

    fn number(&mut self, p: Prim) -> Result<(), RunError> {
        let text = match p {
            Prim::Dot => format!("{} ", self.pop()?),
            Prim::UDot => format!("{} ", self.pop()?.cast_unsigned()),
            _ => {
                let width = usize::try_from(self.pop()?).unwrap_or(0).min(MEMORY_BYTES);
                format!("{:>width$}", self.pop()?)
            }
        };
        self.meter.emit(text.as_bytes())
    }

    /// The bytes `addr .. addr + len` of data space.
    pub fn range(&self, addr: i64, len: i64) -> Result<std::ops::Range<usize>, RunError> {
        let start = usize::try_from(addr).map_err(|_| fault("memory-range"))?;
        let len = usize::try_from(len).map_err(|_| fault("memory-range"))?;
        let end = start.checked_add(len).ok_or_else(|| fault("memory-range"))?;
        if end > self.memory.len() {
            return Err(fault("memory-range"));
        }
        Ok(start..end)
    }

    fn memory(&mut self, p: Prim) -> Result<(), RunError> {
        let addr = self.pop()?;
        let cell = i64::try_from(CELL_BYTES).map_err(|_| fault("internal"))?;
        match p {
            Prim::Fetch => {
                let r = self.range(addr, cell)?;
                let mut bytes = [0; CELL_BYTES];
                bytes.copy_from_slice(&self.memory[r]);
                self.push(i64::from_le_bytes(bytes))
            }
            Prim::CFetch => {
                let r = self.range(addr, 1)?;
                self.push(i64::from(self.memory[r.start]))
            }
            Prim::CStore => {
                let r = self.range(addr, 1)?;
                // c! stores the low byte, as the standard says.
                self.memory[r.start] = self.pop()?.to_le_bytes()[0];
                Ok(())
            }
            _ => {
                let r = self.range(addr, cell)?;
                let v = self.pop()?;
                let mut bytes = [0; CELL_BYTES];
                bytes.copy_from_slice(&self.memory[r.clone()]);
                let old = i64::from_le_bytes(bytes);
                let new = if p == Prim::PlusStore { old.wrapping_add(v) } else { v };
                self.memory[r].copy_from_slice(&new.to_le_bytes());
                Ok(())
            }
        }
    }

    fn space(&mut self, p: Prim) -> Result<(), RunError> {
        match p {
            Prim::Here => self.push(i64::try_from(self.memory.len()).map_err(|_| fault("internal"))?),
            Prim::Allot => {
                let n = usize::try_from(self.pop()?).map_err(|_| fault("memory-range"))?;
                self.allot(n).map(drop)
            }
            _ => {
                let v = self.pop()?;
                let at = self.allot(CELL_BYTES)?;
                self.memory[at..].copy_from_slice(&v.to_le_bytes());
                Ok(())
            }
        }
    }

    /// Grows data space by `n` zero bytes; returns where they start.
    pub fn allot(&mut self, n: usize) -> Result<usize, RunError> {
        let at = self.memory.len();
        let end = at
            .checked_add(n)
            .filter(|&e| e <= MEMORY_BYTES)
            .ok_or_else(|| fault("memory-range"))?;
        self.memory.resize(end, 0);
        Ok(at)
    }

    /// Copies `bytes` into new data space; returns its address and length as cells.
    pub fn store(&mut self, bytes: &[u8]) -> Result<(i64, i64), RunError> {
        let at = self.allot(bytes.len())?;
        self.memory[at..].copy_from_slice(bytes);
        let addr = i64::try_from(at).map_err(|_| fault("internal"))?;
        let len = i64::try_from(bytes.len()).map_err(|_| fault("internal"))?;
        Ok((addr, len))
    }
}
