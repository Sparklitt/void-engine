# void-sexpr

The IR's JSON written as S-expressions and read back, one spelling per value. Pure: no I/O, clock, randomness or
environment.

Example: `cargo run -p void-sexpr --example sexpr`.

## Edge cases

| # | Case | Expected | Test |
|---|---|---|---|
| E30 | IR arrays or objects nested past `constants::SEXPR_DEPTH` | Refused writing (`WriteError::TooDeep`) and reading (`ReadKind::TooDeep`), never a stack overflow | `nesting_deeper_than_the_budget_is_refused` |
| E31 | A fractional number in the IR JSON | Refused with `WriteError::NotInteger` | `a_fractional_number_is_refused` |
| E32 | An S-expression spelt another way (spacing, escapes, key order, leading zeros, `-0`) | Refused with its `ReadKind` and byte offset; one value has one spelling | `another_spelling_is_refused_where_it_breaks` |
