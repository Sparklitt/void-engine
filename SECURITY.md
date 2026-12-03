# Security

The engine runs programs and reads files that a site's author, or anyone they take input from, wrote. Every crate is
meant to stay safe on hostile input, so we take reports seriously.

## Reporting a vulnerability

Please report privately, not in a public issue: use GitHub's **"Report a vulnerability"** button on the repository's
Security tab (private vulnerability reporting). Describe the problem and the smallest program or file that shows it.

We aim to acknowledge a report within a week and to publish a fix and an advisory once it is ready, crediting you if
you wish.

## In scope

- A program that runs past its step or output budget, never stops, or takes memory far beyond what its budget allows.
- A program, image, scroll or S-expression that makes a crate panic, overflow or loop instead of returning a typed
  error.
- A target writing a file whose path leaves its output folder.
- Two runs on the same input giving different bytes.
- Program text or input text appearing in an error (errors carry positions, counts and kinds only).

## Out of scope

- What a site does with the files the engine returns: the program that calls the engine does the I/O.
- Bugs in a language's reference implementation that the engine reproduces on purpose.
