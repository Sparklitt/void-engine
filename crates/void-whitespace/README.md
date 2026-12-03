# void-whitespace

A Whitespace interpreter behind void-stage's interpreter port. Pure: no I/O, clock, randomness or environment.

Example: `cargo run -p void-whitespace --example whitespace`.

## Edge cases

| # | Case | Expected | Test |
|---|---|---|---|
| E50 | A Whitespace program overflows 64 bits, pops an empty stack, reads a heap address never stored to or a negative one, jumps to no label, returns outside a call, prints a code that is no character, reads past the input or a line that is no decimal number, or runs off its end (`wspace` crashes or its integers are unbounded) | Refused with `RunError::Program` (`overflow`, `empty-stack`, `heap-unset`, `negative-address`, `missing-label`, `return-outside-call`, `invalid-character`, `end-of-input`, `not-a-number`, `no-end`, ...) at the instruction's byte offset; a number with no digits is 0, as in `wspace` | `what_the_specification_leaves_open_is_refused` |
