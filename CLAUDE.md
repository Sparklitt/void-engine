# The VOID engine: working here

A static site generator's pure core: one IR for a whole site, a port that runs a program in any language under a
budget (with interpreters for seventeen esoteric ones), and targets that turn the checked IR into HTML, CSS, SVG
and PNG.
Short on purpose; loaded into every session. A crate's rules and edge cases are in its `README.md`.

## Invariants (never broken, whatever the task)

1. **Pure.** No crate does I/O, reads a clock, the environment or randomness, starts a process or a thread; the site
   generator that calls the engine feeds it bytes. Examples are the edge and say so in an `#[expect]`.
   Check: `clippy.toml` (disallowed types and methods) and `.claude/layers.conf` (no async, clock, random or file crate).
2. **Every interpreter stops.** A program runs under a step and output budget and stops at it with a typed error.
   Check: `void_stage::conformance` in each interpreter's tests.
3. **No floats for sizes or ratios.** Lengths are integers, ratios exact fractions (`"5/4"`).
   Check: clippy `float_arithmetic` denied in `Cargo.toml`; `void_ir::Ratio` refuses any other spelling.
4. **No words in code.** Every word a person reads is a message the site brings through the `Words` port; numbers
   are named constants in a crate's `constants` module. Check: `scripts/literals` (`.claude/literals.conf`).
5. **Reproducible.** One input gives the same bytes every time: no clock, no randomness, ordered maps only.
   Check: invariant 1's checks, `clippy.toml` (hash maps and sets disallowed), the conformance suites' second run,
   and the property tests' "two runs agree" (`tests/fuzz.rs`).
6. **Stored names grow additively.** An IR field, a format's magic or a message id a target names is never renamed or
   reused: add a new one, deprecate the old. Check: none (review).

## Work

- Search with `rg -n`, read with offset/limit. Small commits: the subject says what, the body says why.
- Done = `scripts/check.sh` green, shown with the command and its result. Prefix cargo with `RUSTC_WRAPPER=` where a cargo config wraps rustc in a
  compile cache: the cache would hide the compile times `scripts/build-budget.py` measures (CI has no wrapper).
- Every edge case is a row in its crate's `README.md` with its test (`scripts/edge_cases.py` checks the ids). Parsers get property tests (`tests/fuzz.rs`,
  a fixed-seed generator: no dependency).
- Licence MIT OR Apache-2.0; a dependency must allow both (`deny.toml`).
