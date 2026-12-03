# void-automaton

An elementary cellular automaton (Rule 110) machine behind void-stage's interpreter port. Pure: no I/O, clock,
randomness or environment.

Example: `cargo run -p void-automaton --example automaton`.

## Edge cases

| # | Case | Expected | Test |
|---|---|---|---|
| E42 | A Rule 110 program names a rule over 255, a width of 0 or over 65 536, a seed of another length or other cells than `.` and `#`, a prefix that is no id, or misses, repeats or misspells a key | Refused with `RunError::Program` (`rule-range`, `width-range`, `seed`, `prefix`, `missing-key`, `repeated-key`, `unknown-key`, `number`) at its line; a row too wide for the step budget prints nothing | `what_is_no_program_is_refused`, `the_port_holds` |
