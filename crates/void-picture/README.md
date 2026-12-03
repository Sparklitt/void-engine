# void-picture

The svg and png targets: each page drawn as boxes and bars, as a vector and as pixels. Pure: no I/O, clock, randomness
or environment.

## Edge cases

| # | Case | Expected | Test |
|---|---|---|---|
| E141 | A theme without one of the picture's inks (`color-bg`, `color-ink`, `color-ink-muted`, `color-accent`, `color-accent-2`), or one that is not a colour | Both picture targets refuse the site with `TargetError::Theme` naming the theme | `tests/target.rs` (a theme without an ink is refused) |
| E142 | A page taller than `pictures.max_side`, or nested so deep a box has no room inside | Refused with `Fault::Size`, never cut or written huge | `tests/target.rs` (a page past the largest side is refused) |
| E143 | A right-to-left locale's picture | Text bars start at the right edge of their box | `tests/target.rs` (text starts at the start edge) |
| E144 | A page title with `<`, `&` or quotes, as a picture's accessible name | Escaped as XML text in the SVG's `title`, beside `role="img"` | `tests/target.rs` (the picture is named by the title) |
