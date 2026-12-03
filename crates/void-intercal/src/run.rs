//! The machine: variables with their stashes and IGNORE flags, the NEXT stack, abstentions and COME FROMs, one
//! statement (run or skipped) per step.

use crate::constants::run::NEXT_DEPTH;
use std::collections::BTreeMap;

use void_stage::{Budget, Meter, Ran, RunError};

use crate::ast::{Body, Statement};
use crate::store::Store;

/// Where control goes after a statement.
enum Flow {
    /// To the following statement, or to a COME FROM aimed at this one.
    On,
    /// Elsewhere (NEXT, RESUME): no COME FROM steals it.
    Jump(usize),
    Halt,
}

pub(crate) struct Machine<'a> {
    pub(crate) program: &'a [Statement],
    pub(crate) store: Store<'a>,
    pub(crate) meter: Meter,
    labels: BTreeMap<u64, usize>,
    /// For each statement, the COME FROM aimed at it.
    come_from: Vec<Option<usize>>,
    abstained: Vec<bool>,
    /// The NEXT statements not yet resumed to, innermost last.
    nexts: Vec<usize>,
    /// The statement running, for errors.
    at: usize,
}

/// A run-time error at the statement running.
pub(crate) fn fail(kind: &'static str) -> RunError {
    RunError::Program { kind, at: None }
}

impl<'a> Machine<'a> {
    pub(crate) fn new(program: &'a [Statement], input: &'a [u8], budget: Budget) -> Self {
        let labels: BTreeMap<u64, usize> = program
            .iter()
            .enumerate()
            .filter_map(|(i, s)| s.label.map(|l| (l, i)))
            .collect();
        let mut come_from = vec![None; program.len()];
        for (i, s) in program.iter().enumerate() {
            if let Body::ComeFrom(l) = s.body {
                come_from[labels[&l]] = Some(i);
            }
        }
        Self {
            program,
            store: Store::new(input),
            meter: Meter::new(budget),
            labels,
            come_from,
            abstained: program.iter().map(|s| s.not).collect(),
            nexts: Vec::new(),
            at: 0,
        }
    }

    /// Runs from the first statement to `GIVE UP`.
    pub(crate) fn run(mut self) -> Result<Ran, RunError> {
        let mut pc = 0;
        loop {
            let statement = self.program.get(pc).ok_or(RunError::Program {
                kind: "fell-off-the-edge",
                at: None,
            })?;
            self.meter.step()?;
            self.at = statement.at;
            let flow = if self.abstained[pc] {
                Flow::On
            } else {
                self.execute(&statement.body, pc).map_err(|e| self.locate(e))?
            };
            pc = match flow {
                Flow::On => self.after(pc),
                Flow::Jump(to) => to,
                Flow::Halt => return Ok(self.meter.finish()),
            };
        }
    }

    /// Where control goes once statement `pc` finishes: an active COME FROM aimed at it, or the next statement.
    fn after(&self, pc: usize) -> usize {
        match self.come_from[pc] {
            Some(c) if !self.abstained[c] => c,
            _ => pc + 1,
        }
    }

    fn locate(&self, e: RunError) -> RunError {
        match e {
            RunError::Program { kind, at: None } => RunError::Program {
                kind,
                at: Some(self.at),
            },
            other => other,
        }
    }

    fn execute(&mut self, body: &Body, pc: usize) -> Result<Flow, RunError> {
        match body {
            Body::Assign(target, e) => {
                let value = self.store.eval(e)?;
                self.store.assign(target, value)?;
            }
            Body::Dimension(array, dims) => self.store.dimension(*array, dims)?,
            Body::Next(l) => {
                if self.nexts.len() >= NEXT_DEPTH {
                    return Err(fail("next-stack-overflow"));
                }
                self.nexts.push(pc);
                return Ok(Flow::Jump(self.labels[l]));
            }
            Body::Forget(e) => {
                let n = usize::try_from(self.store.eval(e)?).unwrap_or(usize::MAX);
                self.nexts.truncate(self.nexts.len().saturating_sub(n));
            }
            Body::Resume(e) => return self.resume(e),
            Body::Stash(vars) => {
                for v in vars {
                    self.store.stash(*v);
                }
            }
            Body::Retrieve(vars) => {
                for v in vars {
                    self.store.retrieve(*v)?;
                }
            }
            Body::Ignore(vars) | Body::Remember(vars) => {
                let ignore = matches!(body, Body::Ignore(_));
                for v in vars {
                    self.store.set_ignored(*v, ignore);
                }
            }
            Body::AbstainLabel(_) | Body::ReinstateLabel(_) | Body::AbstainGerunds(_) | Body::ReinstateGerunds(_) => {
                self.abstention(body);
            }
            Body::WriteIn(items) => {
                for item in items {
                    self.store.write_in(item)?;
                }
            }
            Body::ReadOut(items) => {
                for item in items {
                    let bytes = self.store.read_out(item)?;
                    self.meter.emit(&bytes)?;
                }
            }
            Body::GiveUp => return Ok(Flow::Halt),
            Body::ComeFrom(_) => {}
            Body::Splat => return Err(fail("splat")),
            Body::Unsupported => return Err(fail("unsupported")),
        }
        Ok(Flow::On)
    }

    /// `ABSTAIN FROM` and `REINSTATE`, by label or gerund; a `GIVE UP` is never reinstated (`feh2.c`).
    fn abstention(&mut self, body: &Body) {
        match body {
            Body::AbstainLabel(l) => self.abstained[self.labels[l]] = true,
            Body::ReinstateLabel(l) => {
                let target = self.labels[l];
                if self.program[target].body != Body::GiveUp {
                    self.abstained[target] = false;
                }
            }
            Body::AbstainGerunds(gs) | Body::ReinstateGerunds(gs) => {
                let abstain = matches!(body, Body::AbstainGerunds(_));
                for (i, s) in self.program.iter().enumerate() {
                    if s.body.gerund().is_some_and(|g| gs.contains(&g)) {
                        self.abstained[i] = abstain;
                    }
                }
            }
            _ => {}
        }
    }

    /// `RESUME n`: pops n return points and goes back to the last; a COME FROM aimed at that NEXT takes it.
    fn resume(&mut self, e: &crate::ast::Expr) -> Result<Flow, RunError> {
        let n = usize::try_from(self.store.eval(e)?).unwrap_or(usize::MAX);
        if n == 0 {
            return Err(fail("resume-zero"));
        }
        let keep = self.nexts.len().checked_sub(n).ok_or(fail("next-stack-ruptured"))?;
        let next = self.nexts[keep];
        self.nexts.truncate(keep);
        Ok(Flow::Jump(self.after(next)))
    }
}
