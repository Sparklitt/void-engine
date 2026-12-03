# void-chicken

A Chicken interpreter behind void-stage's interpreter port. Pure: no I/O, clock, randomness or environment.

Example: `cargo run -p void-chicken --example chicken`.

## Edge cases

| # | Case | Expected | Test |
|---|---|---|---|
| E70 | A Chicken program does what chickenpy and the original JavaScript implementation do differently, or what chickenpy crashes on: a number past 2^53, `true` printed, concatenated or used as an index, a string compared with a number or read as one, an opcode cell written as text, a number below ten or a string run as code, an index or a jump out of range (chickenpy reads `""` or wraps), `BBQ` on a code HTML does not read back as itself (0, the C1 controls, past the Basic Multilingual Plane), input outside it, a byte other than `chicken`, space, tab and line feed | Refused with `RunError::Program` (`overflow`, `bool-text`, `bool-index`, `mixed-compare`, `not-a-number`, `opcode-text`, `data-opcode`, `executes-data`, `jump-range`, `load-range`, `load-source`, `store-range`, `off-the-end`, `char-range`, `input`, `not-chicken`) at the line's byte offset; a string past the output budget stops the run (E02) | `what_the_implementations_disagree_on_is_refused` |
