# void-emojicode

An Emojicode interpreter behind void-stage's interpreter port. Pure: no I/O, clock, randomness or environment.

Example: `cargo run -p void-emojicode --example emojicode`.

## Edge cases

| # | Case | Expected | Test |
|---|---|---|---|
| E19 | A source is saved in another Unicode normalization (Wenyan, Emojicode) | Sources must be NFC: `void_stage::nfc::check` refuses every character from the blocks NFC composes or replaces (combining marks, conjoining jamo, CJK compatibility ideographs, the Ohm-Angstrom signs), stricter than NFC and with no tables; `RunError::Program` `not-nfc` with the offset, the build naming the file | `a_source_in_another_normalization_is_refused` |
| E71 | An Emojicode program uses what the subset leaves out (classes, methods other than the print, conditions, operators, packages, interpolating an expression), would not compile (a type mismatch even in a statement never reached, rebinding a frozen name, an undeclared or redeclared name, an empty list literal, an unknown escape), or is not UTF-8 | Refused before it runs with `RunError::Program` (`unsupported`, `type`, `frozen`, `undeclared`, `redeclared`, `empty-list`, `escape`, `interpolation`, `expected-bang`, `unclosed-string`, `unclosed-comment`, `unclosed-block`, `no-start`, `overflow`, `encoding`) at its byte offset | `what_the_subset_refuses` |
