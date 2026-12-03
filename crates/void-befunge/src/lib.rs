//! Befunge-93 (Chris Pressey, 1993): a program is a grid of at most 80 by 25 cells that an instruction pointer
//! walks in four directions, wrapping at the edges, over one stack of integers. Popping an empty stack gives 0, as
//! the specification says. Where it leaves a choice open, this interpreter refuses with a typed error rather than
//! guess: `?` (random, so not reproducible, E34), division or remainder by zero, a `p` or `g` outside
//! the grid, a `,` of a value that is no byte, an unknown instruction, an overflow. End of input reads as -1.
//! Every move of the pointer is a step (E01), so a program of spaces still stops at the budget. Pure.

mod constants;
use crate::constants::{HEIGHT, RADIX, WIDTH};
use void_stage::{Budget, Interpreter, Meter, Ran, RunError};

/// What `&` and `~` push at the end of the input.
const END_OF_INPUT: i64 = -1;

/// The Befunge-93 interpreter.
#[derive(Clone, Copy, Debug, Default)]
pub struct Befunge;

impl Interpreter for Befunge {
    fn run(&self, program: &[u8], input: &[u8], budget: Budget) -> Result<Ran, RunError> {
        let mut m = Machine::load(program)?;
        let mut meter = Meter::new(budget);
        let mut input = input.iter().copied().peekable();
        loop {
            meter.step()?;
            let cell = m.grid[m.y][m.x];
            if m.string_mode {
                if cell == i64::from(b'"') {
                    m.string_mode = false;
                } else {
                    m.stack.push(cell);
                }
                m.advance();
                continue;
            }
            let op = u8::try_from(cell).map_err(|_| m.error("unknown-instruction"))?;
            if m.execute(op, &mut meter, &mut input)? {
                return Ok(meter.finish());
            }
            m.advance();
        }
    }
}

/// `&`: skips to the next digit, reads the digits there; -1 when the input ends first.
fn read_number(input: &mut std::iter::Peekable<impl Iterator<Item = u8>>) -> i64 {
    while input.peek().is_some_and(|b| !b.is_ascii_digit()) {
        input.next();
    }
    let mut n: Option<i64> = None;
    while let Some(d) = input.peek().and_then(|b| char::from(*b).to_digit(RADIX)) {
        input.next();
        let acc = n.unwrap_or(0);
        n = Some(acc.saturating_mul(i64::from(RADIX)).saturating_add(i64::from(d)));
    }
    n.unwrap_or(END_OF_INPUT)
}

struct Machine {
    grid: Vec<Vec<i64>>,
    /// Where each line of the program starts, for error positions.
    starts: Vec<usize>,
    lens: Vec<usize>,
    x: usize,
    y: usize,
    dir: (isize, isize),
    stack: Vec<i64>,
    string_mode: bool,
}

impl Machine {
    fn load(program: &[u8]) -> Result<Self, RunError> {
        let mut grid = vec![vec![i64::from(b' '); WIDTH]; HEIGHT];
        let (mut starts, mut lens) = (Vec::new(), Vec::new());
        let mut start = 0;
        for (y, line) in program.split(|b| *b == b'\n').enumerate() {
            let line = line.strip_suffix(b"\r").unwrap_or(line);
            let fits = y < HEIGHT && line.len() <= WIDTH;
            if !fits && !line.iter().all(|b| *b == b' ') {
                return Err(RunError::Program {
                    kind: "too-large",
                    at: Some(start),
                });
            }
            if let Some(row) = grid.get_mut(y) {
                for (x, b) in line.iter().enumerate().take(WIDTH) {
                    row[x] = i64::from(*b);
                }
            }
            starts.push(start);
            lens.push(line.len());
            start += line.len() + 1;
        }
        Ok(Self {
            grid,
            starts,
            lens,
            x: 0,
            y: 0,
            dir: (1, 0),
            stack: Vec::new(),
            string_mode: false,
        })
    }

    /// Runs one instruction; `true` when it ends the program.
    fn execute(
        &mut self,
        op: u8,
        meter: &mut Meter,
        input: &mut std::iter::Peekable<impl Iterator<Item = u8>>,
    ) -> Result<bool, RunError> {
        match op {
            b'0'..=b'9' => self.stack.push(i64::from(op - b'0')),
            b'+' | b'-' | b'*' | b'/' | b'%' | b'`' => self.arithmetic(op)?,
            b'!' => {
                let v = self.pop();
                self.stack.push(i64::from(v == 0));
            }
            b'>' => self.dir = (1, 0),
            b'<' => self.dir = (-1, 0),
            b'^' => self.dir = (0, -1),
            b'v' => self.dir = (0, 1),
            b'_' => self.dir = if self.pop() == 0 { (1, 0) } else { (-1, 0) },
            b'|' => self.dir = if self.pop() == 0 { (0, 1) } else { (0, -1) },
            b'?' => return Err(self.error("random")),
            b'"' => self.string_mode = true,
            b':' => {
                let v = self.pop();
                self.stack.extend([v, v]);
            }
            b'\\' => {
                let (a, b) = (self.pop(), self.pop());
                self.stack.extend([a, b]);
            }
            b'$' => {
                self.pop();
            }
            b'.' => {
                let v = self.pop();
                meter.emit(format!("{v} ").as_bytes())?;
            }
            b',' => {
                let v = self.pop();
                let byte = u8::try_from(v).map_err(|_| self.error("not-a-byte"))?;
                meter.emit(&[byte])?;
            }
            b'#' => self.advance(),
            b'p' | b'g' => {
                let (y, x) = (self.pop(), self.pop());
                let (x, y) = self.cell_at(x, y)?;
                if op == b'p' {
                    self.grid[y][x] = self.pop();
                } else {
                    self.stack.push(self.grid[y][x]);
                }
            }
            b'&' => self.stack.push(read_number(input)),
            b'~' => self.stack.push(input.next().map_or(END_OF_INPUT, i64::from)),
            b'@' => return Ok(true),
            b' ' => {}
            _ => return Err(self.error("unknown-instruction")),
        }
        Ok(false)
    }

    /// `+ - * / %` and `` ` ``: pops `a`, then `b`, pushes `b op a`.
    fn arithmetic(&mut self, op: u8) -> Result<(), RunError> {
        let (a, b) = (self.pop(), self.pop());
        let value = match op {
            b'+' => b.checked_add(a),
            b'-' => b.checked_sub(a),
            b'*' => b.checked_mul(a),
            b'/' | b'%' if a == 0 => return Err(self.error("division-by-zero")),
            b'/' => b.checked_div(a),
            b'%' => b.checked_rem(a),
            _ => Some(i64::from(b > a)),
        };
        self.stack.push(value.ok_or_else(|| self.error("overflow"))?);
        Ok(())
    }

    fn pop(&mut self) -> i64 {
        self.stack.pop().unwrap_or(0)
    }

    fn advance(&mut self) {
        self.x = self.x.wrapping_add_signed(self.dir.0).wrapping_add(WIDTH) % WIDTH;
        self.y = self.y.wrapping_add_signed(self.dir.1).wrapping_add(HEIGHT) % HEIGHT;
    }

    fn cell_at(&self, x: i64, y: i64) -> Result<(usize, usize), RunError> {
        match (usize::try_from(x), usize::try_from(y)) {
            (Ok(x), Ok(y)) if x < WIDTH && y < HEIGHT => Ok((x, y)),
            _ => Err(self.error("out-of-bounds")),
        }
    }

    /// An error at the pointer, with its byte offset in the program when the cell came from it.
    fn error(&self, kind: &'static str) -> RunError {
        let at = match (self.starts.get(self.y), self.lens.get(self.y)) {
            (Some(start), Some(len)) if self.x < *len => Some(start + self.x),
            _ => None,
        };
        RunError::Program { kind, at }
    }
}
