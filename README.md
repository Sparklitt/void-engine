<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/banner-dark.svg">
    <source media="(prefers-color-scheme: light)" srcset="assets/banner-light.svg">
    <img alt="VOID engine: UI components in any language, mixed in one screen, rendered to HTML, CSS, SVG and PNG. Pure Rust." src="assets/banner-dark.svg" width="100%">
  </picture>
</p>

<p align="center"><b>A pure Rust engine for UI built ahead of time: write each component in any language it
interprets (APL, Befunge, Piet, Wenyan, LOLCODE and twelve more), mix them in one screen, and render the result to
HTML and CSS, behaviour attributes, SVG and PNG.</b></p>

<p align="center">
  <a href="https://github.com/Sparklitt/void-engine/actions/workflows/ci.yml"><img alt="CI" src="https://github.com/Sparklitt/void-engine/actions/workflows/ci.yml/badge.svg"></a>
  <a href="#licence"><img alt="Licence: MIT OR Apache-2.0" src="https://img.shields.io/badge/licence-MIT%20OR%20Apache--2.0-blue"></a>
  <img alt="Rust 1.99+" src="https://img.shields.io/badge/rust-1.99%2B-orange?logo=rust">
  <img alt="Pure: no I/O, clock or randomness" src="https://img.shields.io/badge/pure-no%20I%2FO%2C%20clock%20or%20randomness-blueviolet">
  <img alt="unsafe forbidden" src="https://img.shields.io/badge/unsafe-forbidden-success">
</p>

The VOID engine is the core of a static site generator, with the I/O left out. It holds:

- **One IR for a whole site**: pages, components, routes, design tokens and message references, with a contract per
  component kind (props, slots, events, states, role, messages), behaviour as data, collections, and money as exact
  message arguments.
- **An interpreter port** and twenty stages behind it: programs in seventeen languages, and readers for QR codes,
  SVG drawings and payloads boxed in PNG, JPEG and AVIF images. A program prints a fragment of the IR, so a site
  takes its components from as many languages as it likes, side by side in one screen.
- **A target port** and the targets behind it: the checked IR in, files out. HTML (every page in every locale, with
  behaviour as `data-on-*` attributes a small runtime reads), CSS from the theme tokens, and every page drawn as SVG
  and as PNG from one layout, so both show the same pixels.

Every crate is pure: values in, values out. The program that calls the engine reads the files, runs the stages and
writes the output folder. VOID.brr, a landing page built by a deliberately absurd polyglot pipeline, is the site
built with it.

## Quick example

Run a program under a budget: it prints, or it stops with a typed error; it never hangs.

```rust
use void_befunge::Befunge;
use void_stage::{Budget, Interpreter, RunError};

let ran = Befunge.run(br#""!dlrow ,olleh">:#,_@"#, b"", Budget::default())?;
assert_eq!(ran.output, b"hello, world!");

let spin = Befunge.run(b">", b"", Budget::default());
assert!(matches!(spin, Err(RunError::StepBudget { .. })));
```

That example is a test (`crates/void-befunge/tests/readme.rs`). Every interpreter has an example that runs a program
file on standard input, and the renderer has one that prints a page:

```sh
cargo run -p void-befunge --example befunge -- hello.b93 < /dev/null
cargo run -p void-render --example render          # the conformance site's home page as HTML
```

The crates are not on crates.io yet; take them from git, pinned to a commit:

```toml
[dependencies]
void-ir = { git = "https://github.com/Sparklitt/void-engine", rev = "<commit>" }
void-stage = { git = "https://github.com/Sparklitt/void-engine", rev = "<commit>" }
```

## Crates

| Crate | What it is |
|---|---|
| [`void-ir`](crates/void-ir) | The model: the whole site as one document, its component contracts and their check |
| [`void-sexpr`](crates/void-sexpr) | The IR's JSON written as S-expressions and read back, one spelling per value |
| [`void-stage`](crates/void-stage) | The interpreter port: program, input and budget in; output or a typed error out; its conformance suite |
| [`void-target`](crates/void-target) | The target port: the checked IR in, files out; the conformance suite every target passes |
| [`void-render`](crates/void-render) | The `html` target: each page of each locale, behaviour as attributes |
| [`void-style`](crates/void-style) | The stylesheet: each theme's tokens as custom properties, then the base rules |
| [`void-picture`](crates/void-picture) | The `svg` and `png` targets: each page drawn as boxes and bars, as a vector and as pixels |
| [`void-sprite`](crates/void-sprite) | Pixel art as data (a palette and rows of characters) drawn as SVG |

| Language | Crate | | Language | Crate |
|---|---|---|---|---|
| APL | [`void-apl`](crates/void-apl) | | Malbolge | [`void-malbolge`](crates/void-malbolge) |
| ArnoldC | [`void-arnoldc`](crates/void-arnoldc) | | Omgrofl | [`void-omgrofl`](crates/void-omgrofl) |
| Rule 110 automaton | [`void-automaton`](crates/void-automaton) | | Piet | [`void-piet`](crates/void-piet) |
| Befunge-93 | [`void-befunge`](crates/void-befunge) | | Shakespeare | [`void-shakespeare`](crates/void-shakespeare) |
| Chicken | [`void-chicken`](crates/void-chicken) | | Thue | [`void-thue`](crates/void-thue) |
| Emojicode | [`void-emojicode`](crates/void-emojicode) | | Unlambda | [`void-unlambda`](crates/void-unlambda) |
| Forth | [`void-forth`](crates/void-forth) | | Wenyan | [`void-wenyan`](crates/void-wenyan) |
| INTERCAL | [`void-intercal`](crates/void-intercal) | | Whitespace | [`void-whitespace`](crates/void-whitespace) |
| LOLCODE | [`void-lolcode`](crates/void-lolcode) | | | |

| Reader | Crate |
|---|---|
| QR codes | [`void-qr`](crates/void-qr) |
| SVG scrolls: a drawing whose groups are components | [`void-svg`](crates/void-svg) |
| Fossils: AVIF, JPEG and PNG images carrying a fragment in a lossless box | [`void-raster`](crates/void-raster) |

Each crate's `README.md` lists its edge cases and the test of each.

## Adding a language

A language is one crate that implements `void_stage::Interpreter`, counts its steps and output through a `Meter`,
passes `void_stage::conformance::check`, and is tested against outputs taken from the language's reference
implementation. Nothing else in the engine names it. The steps are in [CONTRIBUTING.md](CONTRIBUTING.md#adding-a-language).

## Guarantees

| Guarantee | How it is checked |
|---|---|
| **Pure**: no file, clock, environment, randomness, process, thread or network in any crate | `clippy.toml` disallows the types and methods; `.claude/layers.conf` refuses async, clock, random and file crates |
| **Every run stops**: a step budget and an output budget, then a typed error | `void_stage::conformance` in each interpreter's tests |
| **No floats** for sizes or ratios: integers and exact fractions (`"5/4"`) | clippy's `float_arithmetic` denied for the workspace; `void_ir::Ratio` refuses any other spelling |
| **Same bytes**: one input gives the same output every time | the conformance suites run each case twice and compare; `clippy.toml` disallows hash maps and sets |
| **No words in code**: every word a person reads is a message id the site resolves | `scripts/literals` |
| **Every edge case on purpose**: a row in its crate's README, with its test | `scripts/edge_cases.py` |
| **No `unsafe`** | `unsafe_code = "forbid"` for the workspace |

All of it runs in one script, `scripts/check.sh`, locally and in CI (`--quick` before each commit; turn the hooks on
once with `scripts/install-hooks.sh`).

## Contributing

Issues and pull requests are welcome: see [CONTRIBUTING.md](CONTRIBUTING.md) and the
[code of conduct](CODE_OF_CONDUCT.md). Report a vulnerability privately, as [SECURITY.md](SECURITY.md) says.

## Licence

MIT OR Apache-2.0, at your option ([LICENSE-MIT](LICENSE-MIT), [LICENSE-APACHE](LICENSE-APACHE)).
