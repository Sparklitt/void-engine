# void-piet

A Piet interpreter behind void-stage's interpreter port. Pure: no I/O, clock, randomness or environment.

Example: `cargo run -p void-piet --example piet`.

## Edge cases

| # | Case | Expected | Test |
|---|---|---|---|
| E38 | A Piet program with a colour outside the twenty, an integer division with a negative operand, an overflow, or an `out(char)` of no byte (the specification leaves each open) | Refused with `RunError::Program` (`unknown-colour` with the pixel index, `division-sign`, `overflow`, `char-range`); what the specification recommends ignoring is ignored | `a_colour_outside_the_twenty_is_refused`, `what_the_specification_leaves_open_is_refused` |
