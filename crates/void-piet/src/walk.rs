//! The pointer's walk from block to block and the commands the transitions make.

use crate::constants::walk::{
    ADD, ATTEMPTS, Command, DIVIDE, DUPLICATE, GREATER, IN_CHAR, IN_NUMBER, MOD, MULTIPLY, NOT, OUT_CHAR, OUT_NUMBER,
    POINTER, POP, PUSH, RADIX, ROLL, SUBTRACT, SWITCH,
};
use std::collections::BTreeSet;

use void_stage::{Meter, RunError};

use crate::blocks::{Blocks, CC_LEFT, DIRECTIONS, DOWN, LEFT, RIGHT};
use crate::fault;
use crate::image::{Codel, Grid, HUES, LIGHTS};

pub struct Walk<'a> {
    grid: &'a Grid,
    blocks: &'a Blocks,
    input: &'a [u8],
    read: usize,
    stack: Vec<i64>,
    block: usize,
    dp: usize,
    cc: usize,
}

/// Where the pointer goes next.
enum Next {
    Block(usize),
    White(usize, usize),
    Blocked,
}

impl<'a> Walk<'a> {
    pub fn new(grid: &'a Grid, blocks: &'a Blocks, input: &'a [u8]) -> Self {
        Self {
            grid,
            blocks,
            input,
            read: 0,
            stack: Vec::new(),
            block: 0,
            dp: RIGHT,
            cc: CC_LEFT,
        }
    }

    /// Runs until no way out is left; a program whose first codel is not coloured has nothing to run.
    pub fn run(&mut self, meter: &mut Meter) -> Result<(), RunError> {
        let Some(first) = self.blocks.of.first().copied().flatten() else {
            return Ok(());
        };
        self.block = first;
        let mut failed = 0;
        while failed < ATTEMPTS {
            meter.step()?;
            let (x, y) = self.blocks.list[self.block].exit[self.dp][self.cc];
            match self.next(x, y) {
                Next::Blocked => {
                    failed += 1;
                    self.turn(failed);
                }
                Next::Block(to) => {
                    failed = 0;
                    self.command(to, meter)?;
                    self.block = to;
                }
                Next::White(x, y) => match self.slide(x, y, meter)? {
                    Some(to) => {
                        failed = 0;
                        self.block = to;
                    }
                    None => return Ok(()),
                },
            }
        }
        Ok(())
    }

    /// After the `failed`-th blocked attempt: toggle the CC, or every second time step the DP clockwise.
    fn turn(&mut self, failed: u32) {
        if failed % 2 == 1 {
            self.cc ^= 1;
        } else {
            self.dp = (self.dp + 1) % DIRECTIONS;
        }
    }

    /// What lies one codel from (x, y) in the DP.
    fn next(&self, x: usize, y: usize) -> Next {
        let (nx, ny) = match self.dp {
            RIGHT => (x.checked_add(1), Some(y)),
            DOWN => (Some(x), y.checked_add(1)),
            LEFT => (x.checked_sub(1), Some(y)),
            _ => (Some(x), y.checked_sub(1)),
        };
        let (Some(nx), Some(ny)) = (nx, ny) else {
            return Next::Blocked;
        };
        if nx >= self.grid.width || ny >= self.grid.height {
            return Next::Blocked;
        }
        match self.grid.at(nx, ny) {
            Codel::Black => Next::Blocked,
            Codel::White => Next::White(nx, ny),
            Codel::Colour { .. } => self.blocks.of[ny * self.grid.width + nx].map_or(Next::Blocked, Next::Block),
        }
    }

    /// Slides across white from (x, y) to a coloured block, turning at each restriction; `None` when the slide
    /// retraces its route, which the specification ends the program on.
    fn slide(&mut self, mut x: usize, mut y: usize, meter: &mut Meter) -> Result<Option<usize>, RunError> {
        let mut seen = BTreeSet::new();
        loop {
            meter.step()?;
            if !seen.insert((x, y, self.dp)) {
                return Ok(None);
            }
            match self.next(x, y) {
                Next::Block(to) => return Ok(Some(to)),
                Next::White(nx, ny) => (x, y) = (nx, ny),
                Next::Blocked => {
                    self.cc ^= 1;
                    self.dp = (self.dp + 1) % DIRECTIONS;
                }
            }
        }
    }

    /// The command of the transition from the current block to `to`.
    fn command(&mut self, to: usize, meter: &mut Meter) -> Result<(), RunError> {
        let from = &self.blocks.list[self.block];
        let next = &self.blocks.list[to];
        let hue = (usize::from(next.hue) + HUES - usize::from(from.hue)) % HUES;
        let light = (usize::from(next.light) + LIGHTS - usize::from(from.light)) % LIGHTS;
        let cmd = (hue, light);
        match cmd {
            PUSH => self
                .stack
                .push(i64::try_from(from.size).map_err(|_| fault("overflow"))?),
            POP => drop(self.stack.pop()),
            ADD | SUBTRACT | MULTIPLY | DIVIDE | MOD | GREATER => self.arithmetic(cmd)?,
            NOT => self.unary(|a| Ok(i64::from(a == 0)))?,
            POINTER => {
                if let Some(n) = self.stack.pop() {
                    let turns = i64::try_from(DIRECTIONS).map_or(0, |d| n.rem_euclid(d));
                    self.dp = (self.dp + usize::try_from(turns).unwrap_or(0)) % DIRECTIONS;
                }
            }
            SWITCH => {
                if let Some(n) = self.stack.pop() {
                    self.cc ^= usize::from(n % 2 != 0);
                }
            }
            DUPLICATE => {
                if let Some(&v) = self.stack.last() {
                    self.stack.push(v);
                }
            }
            ROLL => self.roll(),
            IN_NUMBER | IN_CHAR => self.read(cmd == IN_CHAR),
            OUT_NUMBER => {
                if let Some(v) = self.stack.pop() {
                    meter.emit(v.to_string().as_bytes())?;
                }
            }
            OUT_CHAR => {
                if let Some(v) = self.stack.pop() {
                    meter.emit(&[u8::try_from(v).map_err(|_| fault("char-range"))?])?;
                }
            }
            _ => {}
        }
        Ok(())
    }

    fn unary(&mut self, f: impl Fn(i64) -> Result<i64, RunError>) -> Result<(), RunError> {
        if let Some(a) = self.stack.pop() {
            self.stack.push(f(a)?);
        }
        Ok(())
    }

    /// The two-operand commands; with fewer than two values, or a zero divisor, the command is ignored.
    fn arithmetic(&mut self, cmd: Command) -> Result<(), RunError> {
        let [.., a, b] = self.stack[..] else {
            return Ok(());
        };
        let overflow = || fault("overflow");
        let v = match cmd {
            ADD => a.checked_add(b).ok_or_else(overflow)?,
            SUBTRACT => a.checked_sub(b).ok_or_else(overflow)?,
            MULTIPLY => a.checked_mul(b).ok_or_else(overflow)?,
            DIVIDE | MOD if b == 0 => return Ok(()),
            // E38: the specification says integer division, not which rounding a negative operand gets.
            DIVIDE if a < 0 || b < 0 => return Err(fault("division-sign")),
            DIVIDE => a / b,
            // mod: the result has the divisor's sign (floored).
            MOD => {
                let r = a % b;
                if r != 0 && (r < 0) != (b < 0) { r + b } else { r }
            }
            _ => i64::from(a > b),
        };
        self.stack.truncate(self.stack.len() - 2);
        self.stack.push(v);
        Ok(())
    }

    /// Buries the third value `rolls` times to the depth of the second; ignored when that is impossible.
    fn roll(&mut self) {
        let [.., depth, rolls] = self.stack[..] else {
            return;
        };
        let len = self.stack.len() - 2;
        let Ok(depth) = usize::try_from(depth) else {
            return;
        };
        if depth > len {
            return;
        }
        self.stack.truncate(len);
        if depth == 0 {
            return;
        }
        let part = &mut self.stack[len - depth..];
        let n = usize::try_from(rolls.rem_euclid(i64::try_from(depth).unwrap_or(1))).unwrap_or(0);
        part.rotate_right(n);
    }

    /// `in(char)` reads a byte, `in(number)` a decimal integer after any blanks; at the end of the input, or
    /// without digits, the command is ignored.
    fn read(&mut self, char: bool) {
        let rest = &self.input[self.read.min(self.input.len())..];
        if char {
            if let Some(&b) = rest.first() {
                self.read += 1;
                self.stack.push(i64::from(b));
            }
            return;
        }
        let blanks = rest.iter().take_while(|b| b.is_ascii_whitespace()).count();
        let body = &rest[blanks..];
        let sign = usize::from(body.first() == Some(&b'-'));
        let digits = body[sign..].iter().take_while(|b| b.is_ascii_digit()).count();
        let text = std::str::from_utf8(&body[..sign + digits]).unwrap_or_default();
        if let (true, Ok(v)) = (digits > 0, i64::from_str_radix(text, RADIX)) {
            self.read += blanks + sign + digits;
            self.stack.push(v);
        }
    }
}
