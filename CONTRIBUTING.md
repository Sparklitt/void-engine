# Contributing

Thanks for helping. A new language, a target, a fixed edge case or a clearer doc are all welcome.

## The rules of the code

These hold in every crate, whatever the change; each has a check, run by `scripts/check.sh`.

- **Pure.** No file, clock, environment, randomness, process, thread or network. The program that calls the engine
  reads files and passes bytes. Checked by `clippy.toml` (disallowed types and methods) and `.claude/layers.conf`
  (no async, clock, random or file crate).
- **Every interpreter stops.** A run counts its steps and output through `void_stage::Meter` and stops at the budget
  with a typed error. Checked by `void_stage::conformance` in each interpreter's tests.
- **No floats for sizes or ratios.** Lengths are integers, ratios exact fractions (`"5/4"`). Checked by clippy's
  `float_arithmetic`, denied in `Cargo.toml`.
- **No words in code.** Every word a person reads is a message id the site resolves through the `Words` port;
  numbers are named constants in a crate's `constants` module. Checked by `scripts/literals`.
- **Reproducible.** One input gives the same bytes every time: ordered maps only, no clock, no randomness.
- **Errors carry no input text**: positions, lengths and kinds only.
- **Stored names grow additively.** An IR field, a format's magic or a message id is never renamed or reused: add a
  new one and deprecate the old.
- `unsafe` is forbidden.

## Edge cases and tests

Every edge case is a row in its crate's `README.md` (`| E<n> | case | expected | test |`) with the test that proves
it; `scripts/edge_cases.py` refuses an id cited without a row. An interpreter's expected outputs come from the
language's reference implementation, never from running the crate under test. Parsers get property tests
(`tests/fuzz.rs`, a fixed-seed generator).

## Adding a language

1. `cargo new --lib crates/void-<language>` and add it to the workspace's `[workspace.dependencies]`.
2. Implement `void_stage::Interpreter`: count every step and every byte of output through a `Meter`, and refuse what
   would need a float, randomness or I/O with `RunError::Program`.
3. In `tests/`, run `void_stage::conformance::check` and the reference implementation's outputs for a set of
   programs; add `examples/<language>.rs` to run a program file.
4. Write `README.md`: what it reads, its edge cases as rows, each with its test.
5. Add its line to `.claude/layers.conf`: an interpreter depends only on `void-stage`.

## Checks

Before opening a pull request:

```sh
scripts/install-hooks.sh   # once per clone: the quick checks run before each commit
scripts/check.sh           # everything CI runs
```

The full check needs `python3` and, when installed, uses `cargo-nextest`, `cargo-deny` and `gitleaks`.

## Licence

The engine is licensed under MIT OR Apache-2.0, at your option. Unless you say otherwise, any contribution you
submit for inclusion is licensed the same way, without any additional terms or conditions.
