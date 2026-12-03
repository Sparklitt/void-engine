# void-thue

A Thue interpreter behind void-stage's interpreter port. Pure: no I/O, clock, randomness or environment.

Example: `cargo run -p void-thue --example thue`.

## Edge cases

| # | Case | Expected | Test |
|---|---|---|---|
| E81 | A Thue program `thue.rb` cannot run as we do: a byte outside ASCII in the program or the input (it reads characters, we read bytes), a read after the last input line (its `gets` gives nil and it crashes) | Refused with `RunError::Program` (`code-point`, `input-end`); a state past the output budget stops the run (E02); a palimpsest's head stops before a character it cannot print or an unknown placeholder, its output is no JSON and the build stops naming the stage and the program | `refuses`, `a_state_past_the_budget_stops` |
