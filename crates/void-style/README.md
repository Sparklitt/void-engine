# void-style

Writes the stylesheet: each theme's tokens as custom properties, the computed tokens, then the base rules. Pure: no I/O,
clock, randomness or environment.

Example: `cargo run -p void-style --example style`.

## Edge cases

| # | Case | Expected | Test |
|---|---|---|---|
| E37 | Computed per-theme tokens (`site.themed`) name a theme with no folder, or leave a theme without a name another has | The stylesheet is refused with `StyleError::Themed` naming the theme: a theme switch never leaves a `var()` undefined | `themed_tokens_must_cover_every_theme_alike` |
