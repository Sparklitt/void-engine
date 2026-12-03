# void-raster

A reader of payload boxes in AVIF, JPEG and PNG fossils behind void-stage's interpreter port. Pure: no I/O, clock,
randomness or environment.

Example: `cargo run -p void-raster --example raster`.

## Edge cases

| # | Case | Expected | Test |
|---|---|---|---|
| E03 | AVIF or JPEG re-encoding destroys a pixel payload | Payloads live in a lossless box with a CRC-32; a mismatch, a wrong length or version, or two boxes is a typed error naming the file | `a_missing_or_damaged_box_is_refused` |
| E04 | An image optimizer strips metadata | `RunError::Program` `no-payload` naming the file; `dist/` images come from the build, never from sources | `a_missing_or_damaged_box_is_refused` |
