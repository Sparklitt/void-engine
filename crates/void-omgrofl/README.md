# void-omgrofl

An Omgrofl interpreter behind void-stage's interpreter port. Pure: no I/O, clock, randomness or environment.

Example: `cargo run -p void-omgrofl --example omgrofl`.

## Edge cases

| # | Case | Expected | Test |
|---|---|---|---|
| E90 | An Omgrofl program the reference refuses (a word left after a statement, a comment after one included; an unknown command; a number outside 0 to 255; a missing or misplaced operand, `iz`, `2` or `brb`; `tldr` outside a loop), a byte it reads another way (anything but printable ASCII, tab and line feed), blocks nested deeper than 128, reading a variable never set, or printing or sleeping a `4` loop variable that stepped outside 0 to 255 (the reference prints `?` or fails) | Refused with `RunError::Program` (`trailing`, `unknown-command`, `value`, `variable`, `missing-operand`, `operator`, `unmatched-brb`, `missing-brb`, `break-outside-loop`, `byte`, `depth`, `uninitialised`, `print-range`, `sleep-range`) at the byte offset | `what_the_reference_cannot_settle_is_refused` |
