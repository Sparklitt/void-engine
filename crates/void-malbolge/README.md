# void-malbolge

A Malbolge interpreter behind void-stage's interpreter port. Pure: no I/O, clock, randomness or environment.

Example: `cargo run -p void-malbolge --example malbolge`.

## Edge cases

| # | Case | Expected | Test |
|---|---|---|---|
| E80 | A Malbolge program `malbolge.c` refuses or has no defined behaviour for: fewer than two words (its fill reads before the array), a byte that is neither white space nor `!` to `~` (stored unchecked), a character that is no instruction at its place, more than 59049 words, a word to encipher outside `!` to `~` (read past its table) | Refused with `RunError::Program` (`too-short`, `byte`, `instruction`, `too-long`, `encipher-range`); a word to run outside `!` to `~` spins as in `malbolge.c`, a step per turn, until the step budget (E01) | `refuses`, `spins_until_the_budget` |
