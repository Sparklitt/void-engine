//! The machine: one memory array (itself, the input, the code, an exit, the stack), run cell by cell as chickenpy's
//! `Machine` runs it.

use crate::constants::run::{BBQ, BBQ_MAX, C1, COMPARE, FOX, FR, PECK, PICK, PUSH_FROM, ROOSTER};
use void_stage::{Budget, Meter, Ran, RunError};

use crate::parse::{Program, WORD};
use crate::value::{self, Cell, Refusal};

/// Where the input sits in memory, after the memory itself at 0; the code starts after it.
const INPUT: usize = 1;
/// Where the code starts.
const CODE: usize = 2;
/// The opcodes, by their word count.
const EXIT: u8 = 0;
const CHICKEN: u8 = 1;
const ADD: u8 = 2;

struct Machine<'a> {
    mem: Vec<Cell>,
    ip: usize,
    /// Each code line's byte offset, for errors.
    starts: &'a [usize],
    meter: Meter,
    budget: Budget,
}

/// Runs a parsed program on `input` until it reaches an exit; its output is the top of the memory then.
pub(crate) fn run(program: &Program, input: &[u8], budget: Budget) -> Result<Ran, RunError> {
    let input = std::str::from_utf8(input)
        .ok()
        .filter(|s| s.chars().all(|c| u32::from(c) <= BBQ_MAX))
        .ok_or(RunError::Program {
            kind: "input",
            at: None,
        })?;
    let mut mem = vec![Cell::Memory, Cell::Str(input.to_owned())];
    for &(words, at) in &program.lines {
        mem.push(match u8::try_from(words) {
            Ok(op) if op < PUSH_FROM => Cell::Op(op),
            _ => value::safe(i64::try_from(words).ok()).map_err(|kind| RunError::Program { kind, at: Some(at) })?,
        });
    }
    mem.push(Cell::Op(EXIT));
    let starts: Vec<usize> = program.lines.iter().map(|&(_, at)| at).collect();
    let mut m = Machine {
        mem,
        ip: CODE,
        starts: &starts,
        meter: Meter::new(budget),
        budget,
    };
    loop {
        let at = m.at();
        let cell = m.mem.get(m.ip).cloned().ok_or(RunError::Program {
            kind: "off-the-end",
            at,
        })?;
        if cell == Cell::Op(EXIT) {
            break;
        }
        m.meter.step()?;
        m.ip += 1;
        m.execute(&cell).map_err(|e| match e {
            Stop::Refused(kind) => RunError::Program { kind, at },
            Stop::Run(e) => e,
        })?;
    }
    let out = m
        .mem
        .last()
        .map_or(Err("no-output"), Cell::text)
        .map_err(|kind| RunError::Program { kind, at: None })?;
    m.meter.emit(out.as_bytes())?;
    Ok(m.meter.finish())
}

/// Why an instruction stopped the run: a refusal, named at the instruction by the caller, or a budget.
enum Stop {
    Refused(Refusal),
    Run(RunError),
}

impl From<Refusal> for Stop {
    fn from(kind: Refusal) -> Self {
        Self::Refused(kind)
    }
}

impl From<RunError> for Stop {
    fn from(e: RunError) -> Self {
        Self::Run(e)
    }
}

impl Machine<'_> {
    /// The byte offset of the line at the instruction pointer, if it is a line of the program.
    fn at(&self) -> Option<usize> {
        self.ip.checked_sub(CODE).and_then(|i| self.starts.get(i)).copied()
    }

    fn execute(&mut self, cell: &Cell) -> Result<(), Stop> {
        let op = match cell {
            Cell::Op(op) => *op,
            // chickenpy runs any plain number as a push of it minus ten; the original runs one below ten as an opcode.
            Cell::Int(n) if *n >= i64::from(PUSH_FROM) => {
                return self.push(Cell::Int(n - i64::from(PUSH_FROM)));
            }
            Cell::Int(_) => return Err("data-opcode".into()),
            Cell::Bool(_) | Cell::Str(_) | Cell::Memory => return Err("executes-data".into()),
        };
        match op {
            CHICKEN => self.push(Cell::Str(WORD.to_owned())),
            ADD => {
                let (a, b) = self.pop2()?;
                self.push(value::add(&a, &b)?)
            }
            FOX => {
                let (a, b) = self.pop2()?;
                self.push(value::arithmetic(&a, &b, i64::checked_sub)?)
            }
            ROOSTER => {
                let (a, b) = self.pop2()?;
                self.push(value::arithmetic(&a, &b, i64::checked_mul)?)
            }
            COMPARE => {
                let (a, b) = self.pop2()?;
                self.push(value::equal(&a, &b)?)
            }
            PICK => self.pick(),
            PECK => {
                let address = self.pop()?.index()?;
                let cell = self.pop()?;
                let slot = usize::try_from(address)
                    .ok()
                    .filter(|&a| a != 0)
                    .and_then(|a| self.mem.get_mut(a))
                    .ok_or("store-range")?;
                *slot = cell;
                Ok(())
            }
            FR => {
                let offset = self.pop()?.number()?;
                if self.pop()?.truthy() {
                    self.ip = i64::try_from(self.ip)
                        .ok()
                        .and_then(|ip| ip.checked_add(offset))
                        .and_then(|t| usize::try_from(t).ok())
                        .filter(|&t| t < self.mem.len())
                        .ok_or("jump-range")?;
                }
                Ok(())
            }
            BBQ => {
                let code = u32::try_from(self.pop()?.index()?).map_err(|_| "char-range")?;
                let c = char::from_u32(code)
                    .filter(|_| code != 0 && code <= BBQ_MAX && !C1.contains(&code))
                    .ok_or("char-range")?;
                self.push(Cell::Str(c.to_string()))
            }
            _ => Err("data-opcode".into()),
        }
    }

    /// `pick`: the next cell says where from (0 the memory, 1 the input register); the top of the stack, where.
    fn pick(&mut self) -> Result<(), Stop> {
        let source = self.mem.get(self.ip).ok_or("off-the-end")?.index()?;
        self.ip += 1;
        let index = self.pop()?.index()?;
        let index = usize::try_from(index).map_err(|_| "load-range")?;
        let cell = match source {
            0 if index != 0 => self.mem.get(index).cloned().ok_or("load-range")?,
            1 => match &self.mem[INPUT] {
                Cell::Str(s) => Cell::Str(s.chars().nth(index).ok_or("load-range")?.to_string()),
                _ => return Err("load-source".into()),
            },
            0 => return Err("load-range".into()),
            _ => return Err("load-source".into()),
        };
        self.push(cell)
    }

    /// Pushes a cell; a string costs a step per byte, and one longer than the output budget stops the run (E02).
    fn push(&mut self, cell: Cell) -> Result<(), Stop> {
        if let Cell::Str(s) = &cell {
            let len = u64::try_from(s.len()).unwrap_or(u64::MAX);
            if len > self.budget.output_bytes {
                return Err(RunError::OutputBudget {
                    bytes: self.budget.output_bytes,
                }
                .into());
            }
            for _ in 0..len {
                self.meter.step()?;
            }
        }
        self.mem.push(cell);
        Ok(())
    }

    /// Pops the top cell; the memory and the input under the code are never popped.
    fn pop(&mut self) -> Result<Cell, Refusal> {
        if self.mem.len() <= CODE {
            return Err("empty-stack");
        }
        self.mem.pop().ok_or("empty-stack")
    }

    /// Pops the top two cells, the one pushed first first.
    fn pop2(&mut self) -> Result<(Cell, Cell), Refusal> {
        let b = self.pop()?;
        Ok((self.pop()?, b))
    }
}
