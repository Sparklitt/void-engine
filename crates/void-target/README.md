# void-target

A site generator's target port: the checked IR in, files out, and the conformance suite every target passes. Pure: no
I/O, clock, randomness or environment.

Example: `cargo run -p void-target --example target`.

## Edge cases

| # | Case | Expected | Test |
|---|---|---|---|
| E113 | A target writes a path that could leave its folder: empty, absolute, an empty, `.` or `..` segment, an upper-case or non-ASCII character | `void_target::check_files` refuses it (`FileError::Path`); the build stops with `BuildError::Files` before writing anything | `paths_stay_under_the_folder_in_order`, `unsafe_paths_are_refused` |
| E114 | A target writes two files at one path (two routes with one path), or its files out of path order | `FileError::Order` at the second; the build stops with `BuildError::Files`, no file silently overwritten | `paths_stay_under_the_folder_in_order` |
| E115 | A target writes other bytes on a second run | The conformance suite fails it (`Failure::NotReproducible`) | `a_target_must_be_reproducible` |
| E116 | A target given no words writes the site anyway (ids or empty text in place of words) | The suite fails it (`Failure::SilentMessage`); a target refuses with `Fault::UnknownMessage` | `missing_words_must_stop_a_target` |
