# void-stage

The port every site-generator stage interpreter implements: program and budget in, output or a typed error out. Pure: no
I/O, clock, randomness or environment.

Example: `cargo run -p void-stage --example stage`.

## Edge cases

| # | Case | Expected | Test |
|---|---|---|---|
| E01 | An esolang program never halts | Stopped at `constants::INTERPRETER_STEPS` by `void_stage::Meter`; `RunError::StepBudget` | `an_interpreter_that_ends_loops_early_fails_e01_and_e02` |
| E02 | A program prints without end | Stopped at `constants::INTERPRETER_OUTPUT_BYTES`, nothing past it kept; `RunError::OutputBudget` | `an_interpreter_that_ends_loops_early_fails_e01_and_e02` |
| E19 | A source is saved in another Unicode normalization (Wenyan, Emojicode) | Sources must be NFC: `void_stage::nfc::check` refuses every character from the blocks NFC composes or replaces (combining marks, conjoining jamo, CJK compatibility ideographs, the Ohm-Angstrom signs), stricter than NFC and with no tables; `RunError::Program` `not-nfc` with the offset, the build naming the file | `refuses_what_nfc_would_change`, `keeps_nfc_text` |
