# void-qr

A QR Code reader behind void-stage's interpreter port. Pure: no I/O, clock, randomness or environment.

Example: `cargo run -p void-qr --example qr`.

## Edge cases

| # | Case | Expected | Test |
|---|---|---|---|
| E43 | A QR seal is damaged past its error correction, rotated, photographed or scaled by a fraction, or uses ECI, Kanji, FNC1 or structured append | Corrected while Reed-Solomon allows, then refused with `RunError::Program` (`uncorrectable`, `not-aligned`, `format`, `version`, `mode`, `image`); the seal is read only from upright whole-pixel modules | `ruined_code_is_refused` |
