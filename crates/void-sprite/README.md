# void-sprite

Pixel art as data (a palette and rows of characters) drawn as SVG. Pure: no I/O, clock, randomness or environment.

Example: `cargo run -p void-sprite --example sprite`.

## Edge cases

| # | Case | Expected | Test |
|---|---|---|---|
| E49 | A piece of art is wrong: a ragged, empty, oversized or unknown-pixel sprite, a bad palette entry, a file of the wrong kind, missing or outside the site's art folder, a font family that could leave its CSS string | The build stops with `BuildError::Art` naming the piece and the kind (`SpriteError` with row and column); nothing is published | `bad_sprites_are_refused_with_their_position`, `a_sprite_over_the_budget_is_refused`, `a_sprite_reads_from_json_and_refuses_unknown_fields` |
