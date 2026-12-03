# void-befunge

A Befunge-93 interpreter behind void-stage's interpreter port. Pure: no I/O, clock, randomness or environment.

Example: `cargo run -p void-befunge --example befunge`.

## Edge cases

| # | Case | Expected | Test |
|---|---|---|---|
| E34 | A Befunge program uses `?` (a random direction) | Refused with `RunError::Program { kind: "random" }`: two builds must agree | `random_direction_is_refused` |
