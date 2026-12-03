//! Runs a checked program as the JVM runs the jar's class: 32-bit integers that wrap, `idiv` and `irem`, `println`.

use crate::constants::run::FILE_SEPARATOR;
use void_stage::{Meter, RunError};

use crate::ast::{Kind, Op, Operand, Program, Statement};
use crate::{RUN_DEPTH, error};

/// The bytes Java's `Scanner` skips between numbers (`Character.isWhitespace` on ASCII).
const fn is_java_space(b: u8) -> bool {
    matches!(b, b'\t'..=b'\r' | FILE_SEPARATOR..=b' ')
}

/// What a non-void method returns when it ends without `I'LL BE BACK` (the jar's `ICONST_1; IRETURN`).
const FALL_THROUGH: i32 = 1;

enum Flow {
    Next,
    Return(Option<i32>),
}

pub struct Machine<'a> {
    program: &'a Program,
    input: &'a [u8],
    read: bool,
    depth: usize,
    pub meter: Meter,
}

impl<'a> Machine<'a> {
    pub fn new(program: &'a Program, input: &'a [u8], meter: Meter) -> Self {
        Self {
            program,
            input,
            read: false,
            depth: 0,
            meter,
        }
    }

    pub fn run(&mut self, main: usize) -> Result<(), RunError> {
        self.call(main, Vec::new(), 0).map(|_| ())
    }

    fn call(&mut self, index: usize, args: Vec<i32>, at: usize) -> Result<i32, RunError> {
        let program = self.program;
        let method = program
            .methods
            .get(index)
            .ok_or_else(|| error("undeclared-method", at))?;
        let mut frame = args;
        frame.resize(method.slots, 0);
        let flow = self.block(&method.body, &mut frame, at)?;
        Ok(match flow {
            Flow::Return(Some(v)) => v,
            Flow::Return(None) | Flow::Next => FALL_THROUGH,
        })
    }

    /// Calls and blocks share one depth (E62), so nesting cannot exhaust the stack.
    fn block(&mut self, body: &[Statement], frame: &mut [i32], at: usize) -> Result<Flow, RunError> {
        if self.depth >= RUN_DEPTH {
            return Err(error("depth", at));
        }
        self.depth = self.depth.saturating_add(1);
        let mut flow = Flow::Next;
        for s in body {
            self.meter.step()?;
            flow = self.statement(s, frame)?;
            if matches!(flow, Flow::Return(_)) {
                break;
            }
        }
        self.depth = self.depth.saturating_sub(1);
        Ok(flow)
    }

    fn statement(&mut self, s: &Statement, frame: &mut [i32]) -> Result<Flow, RunError> {
        let at = s.at;
        match &s.kind {
            Kind::Declare { var, init } => set(frame, var.index, value(frame, init, at)?, at)?,
            Kind::PrintInt(op) => {
                let line = format!("{}\n", value(frame, op, at)?);
                self.meter.emit(line.as_bytes())?;
            }
            Kind::PrintText(text) => self.meter.emit(&[text.as_slice(), b"\n"].concat())?,
            Kind::Assign { var, first, ops } => {
                let v = self.expression(first, ops, frame, at)?;
                set(frame, var.index, v, at)?;
            }
            Kind::If { cond, then, otherwise } => {
                let branch = if value(frame, cond, at)? != 0 { then } else { otherwise };
                return self.block(branch, frame, at);
            }
            Kind::While { cond, body } => {
                while value(frame, cond, at)? != 0 {
                    self.meter.step()?;
                    if let Flow::Return(v) = self.block(body, frame, at)? {
                        return Ok(Flow::Return(v));
                    }
                }
            }
            Kind::Call { target, method, args } => {
                let values = args.iter().map(|a| value(frame, a, at));
                let result = self.call(method.index, values.collect::<Result<_, _>>()?, at)?;
                if let Some(target) = target {
                    set(frame, target.index, result, at)?;
                }
            }
            Kind::Read { target } => {
                let index = target.as_ref().map(|t| t.index);
                set(
                    frame,
                    index.ok_or_else(|| error("undeclared-variable", at))?,
                    self.read(at)?,
                    at,
                )?;
            }
            Kind::Return(v) => {
                let v = v.as_ref().map(|op| value(frame, op, at)).transpose()?;
                return Ok(Flow::Return(v));
            }
        }
        Ok(Flow::Next)
    }

    /// An assignment's value: its first operand, then each operation applied to the value so far.
    fn expression(
        &mut self,
        first: &Operand,
        ops: &[(Op, Operand)],
        frame: &[i32],
        at: usize,
    ) -> Result<i32, RunError> {
        let mut acc = value(frame, first, at)?;
        for (op, operand) in ops {
            self.meter.step()?;
            acc = apply(*op, acc, value(frame, operand, at)?, at)?;
        }
        Ok(acc)
    }

    /// `new Scanner(System.in).nextInt()`: the first number of the input. The first `Scanner` buffers the input,
    /// so a second read finds nothing in the jar and is refused here (E62); only a plain decimal is read.
    fn read(&mut self, at: usize) -> Result<i32, RunError> {
        if self.read {
            return Err(error("input-spent", at));
        }
        self.read = true;
        let token = self
            .input
            .split(|b| is_java_space(*b))
            .find(|t| !t.is_empty())
            .ok_or_else(|| error("input-empty", at))?;
        let (negative, digits) = match token.split_first() {
            Some((b'-', rest)) => (true, rest),
            Some((b'+', rest)) => (false, rest),
            _ => (false, token),
        };
        let number = (!digits.is_empty() && digits.iter().all(u8::is_ascii_digit))
            .then(|| std::str::from_utf8(digits).ok())
            .flatten()
            .and_then(|d| d.parse::<i64>().ok())
            .map(|m| if negative { -m } else { m })
            .and_then(|n| i32::try_from(n).ok());
        number.ok_or_else(|| error("input-number", at))
    }
}

fn value(frame: &[i32], op: &Operand, at: usize) -> Result<i32, RunError> {
    match op {
        Operand::Number(n) => Ok(*n),
        Operand::Var(name) => frame
            .get(name.index)
            .copied()
            .ok_or_else(|| error("undeclared-variable", at)),
    }
}

fn set(frame: &mut [i32], index: usize, v: i32, at: usize) -> Result<(), RunError> {
    *frame.get_mut(index).ok_or_else(|| error("undeclared-variable", at))? = v;
    Ok(())
}

/// One operation as the JVM does it: `iadd`, `isub`, `imul` wrap; `idiv`, `irem` truncate and refuse zero; the
/// comparisons and logic give 1 or 0.
fn apply(op: Op, a: i32, b: i32, at: usize) -> Result<i32, RunError> {
    Ok(match op {
        Op::Plus => a.wrapping_add(b),
        Op::Minus => a.wrapping_sub(b),
        Op::Times => a.wrapping_mul(b),
        Op::Divide | Op::Modulo if b == 0 => return Err(error("division-by-zero", at)),
        Op::Divide => a.wrapping_div(b),
        Op::Modulo => a.wrapping_rem(b),
        Op::Or => i32::from(a != 0 || b != 0),
        Op::And => i32::from(a != 0 && b != 0),
        Op::Equal => i32::from(a == b),
        Op::Greater => i32::from(a > b),
    })
}
