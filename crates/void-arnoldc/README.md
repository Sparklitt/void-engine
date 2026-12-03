# void-arnoldc

An ArnoldC interpreter behind void-stage's interpreter port. Pure: no I/O, clock, randomness or environment.

Example: `cargo run -p void-arnoldc --example arnoldc`.

## Edge cases

| # | Case | Expected | Test |
|---|---|---|---|
| E62 | An ArnoldC program the jar refuses, or compiles into a class the JVM will not load or run: a syntax error, no or two mains, a duplicate or undeclared name, a wrong arity, a void method's value, a return of the wrong kind or in main, a loop right after an `if`, a loop, a return or `BULLSHIT` (two frames at one offset), a return in a block before any frame in a method with variables, a declaration after other statements, over 100 variables, a division by zero, a read with no number or a second read | Refused with `RunError::Program` (`syntax`, `no-main`, `duplicate-method`, `undeclared-variable`, `arity`, `void-value`, `return-value`, `return-in-main`, `loop-placement`, `return-frame`, `declaration-place`, `locals`, `division-by-zero`, `input-spent`, ...); also a statement after a return (`unreachable`), a byte outside ASCII, nesting past 128 (`depth`) and a program over 32 KiB | `what_the_jar_refuses_is_refused`, `what_the_jar_cannot_frame_is_refused`, `what_the_jvm_refuses_is_refused`, `what_the_jar_cannot_settle_is_refused` |
| E63 | An ArnoldC number outside 16 bits (the jar's `SIPUSH` keeps the low 16: 40000 prints -25536) | Refused with `RunError::Program { kind: "literal-range" }` | `what_the_jar_cannot_settle_is_refused` |
