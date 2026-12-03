## What and why

<!-- What this changes and why. Link the issue it fixes, if any (Fixes #123). -->

## Checklist

- [ ] The engine stays pure: no file, clock, environment, randomness, process, thread or network in any crate.
- [ ] A new interpreter runs under the budget and passes `void_stage::conformance`; a new target passes `void_target::conformance`.
- [ ] No floats for sizes or ratios; no words a person reads in code (they are message ids).
- [ ] Each new edge case is a row in its crate's `README.md` with its test.
- [ ] No stored name (IR field, format magic, message id) renamed or reused.
- [ ] `scripts/check.sh` passes.
- [ ] `CHANGELOG.md` updated under "Unreleased", if users of the crates will notice.
