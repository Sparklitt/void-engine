# void-wenyan

A Wenyan interpreter behind void-stage's interpreter port. Pure: no I/O, clock, randomness or environment.

Example: `cargo run -p void-wenyan --example wenyan`.

## Edge cases

| # | Case | Expected | Test |
|---|---|---|---|
| E19 | A source is saved in another Unicode normalization (Wenyan, Emojicode) | Sources must be NFC: `void_stage::nfc::check` refuses every character from the blocks NFC composes or replaces (combining marks, conjoining jamo, CJK compatibility ideographs, the Ohm-Angstrom signs), stricter than NFC and with no tables; `RunError::Program` `not-nfc` with the offset, the build naming the file | `refuses_a_source_in_another_normalization` |
| E39 | A Wenyan program divides to a fraction, takes a remainder of a negative operand, overflows, or prints a function or nothing (JavaScript would keep a fraction or print `undefined`) | Refused with `RunError::Program` (`inexact-division`, `division-sign`, `overflow`, `print-kind`); calls nest at most 256 deep (`call-depth`) | `refuses_what_integers_cannot_hold`, `errors_name_the_statement` |
| V2 | A published program with random edits | Runs, stops at the budget or is refused with a typed error, never a panic; two runs agree | `any_edited_program_runs_stops_or_is_refused` |
