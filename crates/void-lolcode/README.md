# void-lolcode

A LOLCODE interpreter behind void-stage's interpreter port. Pure: no I/O, clock, randomness or environment.

Example: `cargo run -p void-lolcode --example lolcode`.

## Edge cases

| # | Case | Expected | Test |
|---|---|---|---|
| E60 | A LOLCODE program uses what lci leaves to C or gets wrong: a NUMBAR, an array or `SRS`, `I DUZ` (a shell command), `CAN HAS`, `IT` read as a value (lci frees it after one read), a code point in a YARN, an overflow, a NUMBR read as a TROOF that lci truncates to an `int` or combines bit by bit, a YARN read as a NUMBR that is not a plain decimal (`%lli` reads `010` as octal), two functions compared, a byte order mark or a NUL | Refused with `RunError::Program` (`numbar`, `bukkit`, `srs`, `system-command`, `import`, `it-expression`, `code-point`, `overflow`, `truth-width`, `yarn-numbr`, `func-compare`, `byte-order-mark`, `nul`, ...); nesting past 128 (`depth`) and a YARN past 1 MiB (`yarn-size`) too | `what_lci_cannot_settle_is_refused` |
