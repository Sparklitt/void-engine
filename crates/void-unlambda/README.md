# void-unlambda

An Unlambda interpreter behind void-stage's interpreter port. Pure: no I/O, clock, randomness or environment.

Example: `cargo run -p void-unlambda --example unlambda`.

## Edge cases

| # | Case | Expected | Test |
|---|---|---|---|
| E72 | An Unlambda program the reference fails on (an upper-case or unknown builtin, a program cut short), or with more than one expression (the reference reads the rest as the program's input), a non-ASCII byte after `.` or `?`, or input that is not ASCII | Refused with `RunError::Program` (`unknown-operator`, `end-of-file`, `trailing`, `non-ascii`, `input`) at the byte offset; whitespace and `#` comments may follow the expression | `what_the_reference_cannot_settle_is_refused` |
