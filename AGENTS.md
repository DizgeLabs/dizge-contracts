# AGENTS.md

Contracts in YAML that describe the JSON between services, and a program that generates Rust and
TypeScript packages from them.

## Layout

- `contracts/`: the contracts, one for each repository of dizge and named after it without `dizge-`, such as
  `lib`; in it a folder for each part, such as `health`
- `crates/contracts/`, `packages/`, `schemas/`: generated from them; only their folders `tests` are
  written by hand
- `crates/contract-types/`: written by hand; the Rust types that all generated packages share, such as
  `ErrorCode`. A new version means that every package has to be released again
- `crates/generator/`: the program; `docs/development/how-it-works.md` says what each file does and why
- `docs/`: one page for each thing a user wants to do; `docs/contracts/`: a folder for
  each contract

## Commands

- `cargo run -- contracts`: check the contracts
- `cargo run -- contracts .`: generate every package again
- `cargo run -- crates/generator/tests/sample/contracts crates/generator/tests/sample`: the same for the
  sample of the tests
- `task check`: lint and unit tests, before every commit
- `task test`: every Rust test
- `task typescript`: check and test the TypeScript packages

## Rules

- Never edit a generated file. Change the YAML, the generator or its templates, and generate again.
- Everything about tests is in a folder `tests`.
- A new part of the YAML notation is also in the sample of the tests, and on the page in `docs/` that a
  user would look at.
- A contract has a folder in `docs/contracts/`: its `README.md` is about the package as a whole, and each part
  has a page of its own. A change of the contract is on them too.
- YAML on a page is copied from the sample, without `sample-` in the names of the contracts.
- Every version is `0.0.*`. A change of a contract raises the last number.
- A tag such as `lib-v0.0.1` releases a package on crates.io, for good. Never push one without being asked.
- Write documentation for someone who has never seen this repository. Explain a term where it first
  appears, or link to the heading that does. End a page with where to go next.
- Run an example before you paste its output.
- Examples are about a service that stores and resizes images.
- A commit that changes `contracts/` changes only one contract and nothing else, except its pages. Its message
  is the changelog of the next release, so it says what is different for those who use the package.
- Start commit messages with `feat:`, `fix:` or `docs:`, and end them with `Assisted By Dizge`.
