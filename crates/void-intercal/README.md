# void-intercal

An INTERCAL interpreter behind void-stage's interpreter port. Pure: no I/O, clock, randomness or environment.

Example: `cargo run -p void-intercal --example intercal`.

## Edge cases

| # | Case | Expected | Test |
|---|---|---|---|
| E51 | An INTERCAL program fails as C-INTERCAL fails it (falls off the edge, RESUME #0 or past the NEXT stack, an 81st NEXT, RETRIEVE before STASH, a bad subscript or zero dimension, mingle or 16-bit overflow, input it cannot read, a running comment), is too rude or too polite, uses `%` (random), the system library, an extension past `COME FROM (label)`, or reads an array element never assigned (C-INTERCAL reads uninitialised memory) | Refused with `RunError::Program` (`fell-off-the-edge`, `resume-zero`, `next-stack-ruptured`, `next-stack-overflow`, `retrieve-unstashed`, `subscript`, `dimension-zero`, `mingle-overflow`, `overflow`, `not-a-number`, `end-of-input`, `splat`, `insufficiently-polite`, `overly-polite`, `random`, `chance-range`, `constant-range`, `system-library`, `missing-label`, `duplicate-label`, `label-range`, `come-from-shared`, `unsupported`, `unset-element`, `array-size`) at the statement's byte offset | `what_c_intercal_refuses_is_refused`, `miss_manners` |
