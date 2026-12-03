# void-svg

An SVG scroll reader (groups are components) behind void-stage's interpreter port. Pure: no I/O, clock, randomness or
environment.

Example: `cargo run -p void-svg --example svg`.

## Edge cases

| # | Case | Expected | Test |
|---|---|---|---|
| E45 | An SVG scroll declares a document type (entity expansion), nests past 128, holds malformed XML, an unknown entity, a prop of no `#Prop` kind, or not exactly one component | Refused with `RunError::Program` (`doctype`, `depth`, `mismatched`, `entity`, `prop`, `one-component`, ...) at its byte; the full check has libxml2 accept every scroll | `what_is_no_scroll_is_refused` |
| V1 | Any text, or a scroll with random edits | Read or refused with a typed error, never a panic; two reads agree | `any_scroll_is_read_or_refused` |
