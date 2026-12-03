# void-forth

A Forth interpreter behind void-stage's interpreter port. Pure: no I/O, clock, randomness or environment.

Example: `cargo run -p void-forth --example forth`.

## Edge cases

| # | Case | Expected | Test |
|---|---|---|---|
| E36 | A Forth `/`, `mod` or `/mod` with a negative operand (floored or symmetric division: the standard leaves it open) | Refused with `RunError::Program { kind: "division-sign" }`; our programs divide positive numbers | `what_the_standard_leaves_open_is_refused` |
