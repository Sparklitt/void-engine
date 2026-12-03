//! The machine: values, expressions and continuation frames live in arenas and point at each other by index, so a
//! continuation `c` captures is one index, and nothing is freed or dropped recursively during a run. Each
//! application is a step (E01), which also bounds the arenas.

use void_stage::{Budget, Meter, Ran, RunError};

/// A builtin, before it has an argument.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Builtin {
    K,
    S,
    I,
    V,
    D,
    C,
    E,
    /// `.x`, and `r` (`.` and a line feed).
    Dot(u8),
    /// `?x`
    Ques(u8),
    At,
    Pipe,
}

/// A function value: a builtin or one partly applied.
#[derive(Clone, Copy, Debug)]
enum Val {
    Builtin(Builtin),
    K1(usize),
    S1(usize),
    S2(usize, usize),
    /// A promise: `d` applied to an expression not yet evaluated.
    D1(usize),
    /// A continuation `c` captured: the frame to return to.
    Cont(Option<usize>),
}

/// An expression: an application, or a value already computed.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Ex {
    App(usize, usize),
    Val(usize),
    /// A value applied to a value, as `s` builds them.
    Applied(usize, usize),
}

/// What waits for a value.
#[derive(Clone, Copy, Debug)]
enum Wait {
    /// The operator is evaluating; then the operand (unless the operator is `d`).
    Operand(usize),
    /// The operand is evaluating; then this operator is applied to it.
    Apply(usize),
    /// A promise's expression is evaluating; then it is applied to this value.
    Forced(usize),
}

#[derive(Clone, Copy, Debug)]
struct Frame {
    wait: Wait,
    next: Option<usize>,
}

/// What the machine does next; `Halt` once the program has returned or `e` ended it.
enum Mode {
    Eval(usize),
    Return(usize),
    Apply(usize, usize),
    Halt,
}

/// The arenas, filled by the parser, then the run's state.
pub(crate) struct Machine {
    vals: Vec<Val>,
    exprs: Vec<Ex>,
    frames: Vec<Frame>,
    /// The frame waiting for the value being computed: the current continuation.
    frame: Option<usize>,
    /// The character `@` read last, if it read one.
    current: Option<u8>,
}

impl Machine {
    pub(crate) fn new() -> Self {
        Self {
            vals: Vec::new(),
            exprs: Vec::new(),
            frames: Vec::new(),
            frame: None,
            current: None,
        }
    }

    fn val(&mut self, v: Val) -> usize {
        self.vals.push(v);
        self.vals.len() - 1
    }

    pub(crate) fn expr(&mut self, e: Ex) -> usize {
        self.exprs.push(e);
        self.exprs.len() - 1
    }

    pub(crate) fn leaf(&mut self, b: Builtin) -> usize {
        let v = self.val(Val::Builtin(b));
        self.expr(Ex::Val(v))
    }

    /// Makes `wait` the current continuation, on top of the one there.
    fn push(&mut self, wait: Wait) {
        self.frames.push(Frame { wait, next: self.frame });
        self.frame = Some(self.frames.len() - 1);
    }

    /// Evaluates expression `root` on `input` until it returns or `e` ends it.
    pub(crate) fn run(mut self, root: usize, input: &[u8], budget: Budget) -> Result<Ran, RunError> {
        let mut meter = Meter::new(budget);
        let mut input = input.iter().copied();
        let mut mode = Mode::Eval(root);
        loop {
            mode = match mode {
                Mode::Eval(e) => self.eval(e),
                Mode::Return(v) => self.ret(v),
                Mode::Apply(f, x) => {
                    meter.step()?;
                    self.apply(f, x, &mut meter, &mut input)?
                }
                Mode::Halt => return Ok(meter.finish()),
            };
        }
    }

    fn eval(&mut self, e: usize) -> Mode {
        match self.exprs[e] {
            Ex::Val(v) => Mode::Return(v),
            Ex::Applied(f, x) => Mode::Apply(f, x),
            Ex::App(f, a) => {
                self.push(Wait::Operand(a));
                Mode::Eval(f)
            }
        }
    }

    /// Hands value `v` to the current continuation.
    fn ret(&mut self, v: usize) -> Mode {
        let Some(top) = self.frame else {
            return Mode::Halt;
        };
        let Frame { wait, next } = self.frames[top];
        self.frame = next;
        match wait {
            Wait::Operand(a) if matches!(self.vals[v], Val::Builtin(Builtin::D)) => Mode::Return(self.val(Val::D1(a))),
            Wait::Operand(a) => {
                self.push(Wait::Apply(v));
                Mode::Eval(a)
            }
            Wait::Apply(f) => Mode::Apply(f, v),
            Wait::Forced(x) => Mode::Apply(v, x),
        }
    }

    fn apply(
        &mut self,
        f: usize,
        x: usize,
        meter: &mut Meter,
        input: &mut impl Iterator<Item = u8>,
    ) -> Result<Mode, RunError> {
        Ok(match self.vals[f] {
            Val::Builtin(builtin) => self.builtin(builtin, f, x, meter, input)?,
            Val::K1(y) => Mode::Return(y),
            Val::S1(y) => Mode::Return(self.val(Val::S2(y, x))),
            Val::S2(a, b) => {
                let (ax, bx) = (self.expr(Ex::Applied(a, x)), self.expr(Ex::Applied(b, x)));
                Mode::Eval(self.expr(Ex::App(ax, bx)))
            }
            Val::D1(promised) => {
                self.push(Wait::Forced(x));
                Mode::Eval(promised)
            }
            Val::Cont(to) => {
                self.frame = to;
                Mode::Return(x)
            }
        })
    }

    /// Builtin `builtin` (the value `f`) applied to `x`.
    fn builtin(
        &mut self,
        builtin: Builtin,
        f: usize,
        x: usize,
        meter: &mut Meter,
        input: &mut impl Iterator<Item = u8>,
    ) -> Result<Mode, RunError> {
        let answer = |m: &mut Self, yes: bool| {
            let r = m.val(Val::Builtin(if yes { Builtin::I } else { Builtin::V }));
            Mode::Apply(x, r)
        };
        Ok(match builtin {
            Builtin::K => Mode::Return(self.val(Val::K1(x))),
            Builtin::S => Mode::Return(self.val(Val::S1(x))),
            Builtin::I => Mode::Return(x),
            Builtin::V => Mode::Return(f),
            Builtin::D => {
                let promised = self.expr(Ex::Val(x));
                Mode::Return(self.val(Val::D1(promised)))
            }
            Builtin::C => {
                let cont = self.val(Val::Cont(self.frame));
                Mode::Apply(x, cont)
            }
            Builtin::E => Mode::Halt,
            Builtin::Dot(c) => {
                meter.emit(&[c])?;
                Mode::Return(x)
            }
            Builtin::At => {
                self.current = input.next();
                answer(self, self.current.is_some())
            }
            Builtin::Ques(c) => answer(self, self.current == Some(c)),
            Builtin::Pipe => match self.current {
                Some(c) => Mode::Apply(x, self.val(Val::Builtin(Builtin::Dot(c)))),
                None => answer(self, false),
            },
        })
    }
}
