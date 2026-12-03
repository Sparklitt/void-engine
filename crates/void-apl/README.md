# void-apl

An APL interpreter behind void-stage's interpreter port. Pure: no I/O, clock, randomness or environment.

Example: `cargo run -p void-apl --example apl`.

## Edge cases

| # | Case | Expected | Test |
|---|---|---|---|
| E40 | An APL program divides to a fraction, raises to a negative power, overflows, asks for `?` (random), uses a dfn guard (GNU APL refuses one in a script), prints a nested or rank-3 array or a line wider than `⎕PW`, or nests over 128 groups and calls | Refused with `RunError::Program` (`inexact-division`, `overflow`, `random`, `guard`, `display`, `print-width`, `depth`); arrays hold at most 2^20 items (`array-size`) | `refuses_what_integers_cannot_hold`, `refuses_what_it_cannot_print_as_gnu_apl`, `errors_name_the_statement` |
