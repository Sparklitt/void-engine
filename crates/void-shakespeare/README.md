# void-shakespeare

A Shakespeare Programming Language interpreter behind void-stage's interpreter port. Pure: no I/O, clock, randomness or
environment.

Example: `cargo run -p void-shakespeare --example shakespeare`.

## Edge cases

| # | Case | Expected | Test |
|---|---|---|---|
| E41 | A Shakespeare play overflows 64 bits, divides or takes a root past where the reference's floating point is exact (2^53, 2^52), prints a code that is no character, or breaks the reference's rules (a character off stage, talking to nobody, `you` among three, an empty stack, a missing scene) | Refused with `RunError::Program` (`overflow`, `inexact`, `invalid-character`, `not-on-stage`, `talking-to-nobody`, `ambiguous-you`, `empty-stack`, `no-such-scene`, ...); a jump to the jumping sentence moves on, as the reference does | `what_the_reference_refuses_is_refused`, `integers_follow_the_reference_or_are_refused` |
