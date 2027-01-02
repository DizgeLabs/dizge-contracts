# How it works

This page is for people who change the program that turns contracts into code. What a contract is and how
it is written is in the [documentation](../README.md).

The program is the crate `crates/generator`. It reads every contract, looks for mistakes, and only then
writes files. One more crate is written by hand, `crates/contract-types`: the Rust types that
[all packages share](#decisions).

## From YAML to code

| Step | Where |
|---|---|
| 1. Find the files of each contract and refuse the ones it does not know. | `folder.rs` |
| 2. Read the YAML into Rust types. A mistake is shown with its line. | `yaml.rs`, `contract.rs`, `definition.rs`, `type_ref.rs`, `operation.rs` |
| 3. Look for everything that YAML cannot know: a type that does not exist, a limit that makes no sense, a `when` table with a missing row, two names that would be one in Rust. All problems are reported together. | `check.rs`, `check/`, `base.rs` |
| 4. Write the JSON Schema. | `schema.rs` |
| 5. Write the Rust package. | `rust.rs`, `rust/`, `templates/rust/` |
| 6. Write the TypeScript package. | `typescript.rs`, `typescript/`, `templates/typescript/` |

`main.rs` is the command line. The files in `templates/` hold the code that is the same in every package,
so it can be read as normal Rust and JavaScript. Whatever depends on the contract is written by `src/`.

`base.rs` follows a name to what it stands for. That is how `maxLength` is allowed on a field of the type
`ImageName`, which is a text in the end.

## How a package checks JSON

A type of Rust or TypeScript cannot say that a name has at most 20 letters, or that a job in the queue
has no end yet. JSON Schema can. So the types give the shape, and **one JSON Schema checks the rules in
both languages**. No rule is written by hand for each language.

- **Rust:** serde first reads the JSON into the struct, which finds unknown and missing fields. The
  generated code then checks the result with the schema. This is part of `Deserialize`, so nobody can
  forget it. A type with a `<T>` and no rule for what is around it needs no second check, so serde alone
  reads it. `templates/rust/read.rs` turns each mistake into a [line with a code](../use-in-rust.md#when-json-is-refused).
  A new code is also in the type `RuleCode` of the contract `lib`, and a test compares the two.
- **TypeScript:** `ajv` checks the JSON with the same schema, in the functions `read...`.

## After a change

```bash
cargo run -- contracts .
cargo run -- crates/generator/tests/sample/contracts crates/generator/tests/sample
```

The first line generates the real packages again, the second the ones the tests use. A test fails when
you forget one, and tells you the command. Then run `task check`, `task test` and `task typescript`.

**When Cargo does not start:** it reads every `Cargo.toml` before it runs anything, also the generated
ones. If one of them is broken, the program that could repair it does not run either. Bring back the
last good state with `git restore crates/contracts crates/generator/tests/sample`.

## Tests

Everything about tests is in a folder `tests`. For the generator that is `crates/generator/tests`:

| Folder | What it tests |
|---|---|
| `unit/` | One part of the program at a time |
| `integration/` | The program as a whole, and whether generated files and pages are up to date |
| `sample/` | Two made-up contracts, and the packages generated from them. The tests in these packages use them as a service would. One of them spoils good JSON in every place, and compares the answers of the JSON Schema, Rust and TypeScript. |
| `pages/` | The Rust examples of the pages, which are compiled and run, and the JSON on the pages of the contracts, which is read with their types. |

`crates/contract-types/tests` gives the constants and the values of two packages to one function.

The sample contains every part of the YAML notation. When you add a part, a test asks for it in the
sample.

The YAML on the pages is copied from the sample, where the contracts are named `sample-images` and
`sample-text-search`. A test fails when a page shows YAML that the sample does not have, or a link that
leads nowhere, or when a contract or a part of it has
[no page](../write-a-contract.md#write-its-pages).

## Decisions

**Unknown fields are refused, unless a type is `open`.** A difference between two services should show
at once. The price is that the reader has to be updated first, as
[Change a contract](../change-a-contract.md) says.

**A field is absent, null, or has a value.** The three are never mixed. That is why Rust has an `Option`
in an `Option`, and why there are no default values: Rust could fill one in, TypeScript would not, and
the two would see different data.

**`uuid` and `timestamp` stay texts.** `new Date()` in JavaScript drops everything after the
milliseconds. If such a moment is sent back to say which version of a row was meant, it means another
version.

**Each service or library has one contract, and each contract is a package with its own version.** With one
package for all, a service could not take a new `images` and keep the old `text-search`. With one for each
topic, there would soon be too many to keep track of, so a topic is only a
[part](../write-a-contract.md#parts) of a contract.

**A type with [`of`](../a-part-that-the-code-chooses.md) is used only by code.** A contract could name its `T`
too, as in `SearchAnswer<ImageDto>`. No contract has needed that so far. The JSON Schema allows anything in
place of the `T`, and that is why the function `read...` in TypeScript returns `unknown` there. It would be
wrong to promise more than was checked.

**A type is never copied into another contract.** A copy becomes a second type that looks the same and
does not fit. A contract names what it [takes from another](../use-another-contract.md) instead.

**`ErrorCode`, `Operation` and `Checked` are in a package of their own, `dizge-contract-types`.** When each package had its
own `ErrorCode`, they looked the same, but for Rust they were different types, and no function could take the
codes of two contracts. They are not in `lib`, because `lib` gets a new version often. Cargo treats `0.0.1` and
`0.0.2` as two separate packages, so the types would be different again. That is why this package should almost
never change. Only a Rust type that would be the same in every package belongs there. JSON that several
services share belongs in the contract [`lib`](../contracts/lib/README.md).

**Reading checks by itself, and a value of Rust only when it is asked to.** A service would forget to call `check`
one day, so [reading JSON](#how-a-package-checks-json) never depends on it. The trait `Checked` is for
[a value that never becomes JSON](../use-in-rust.md#check-a-value-without-json), and for one place that all of them
go through. A `String` does not have the trait. It would always be fine, also where the contract has a rule for it,
and nobody would notice.

**The packages belong on crates.io and npm.** From two git tags of this repository, Cargo would make two
packages even out of the same version.

**A contract has no test JSON of its own.** The sample shows once that a rule such as `max` is right in
every language, and then it is right in every contract. Whether 9000 is the right number is for the people
who write the contract.

**Every pattern has examples, and `\d` is refused.** A wrong pattern would be wrong in every language at
once. A test also loads every schema in JavaScript, because it cannot read some patterns that Rust can,
such as `(?i)`.

**The error codes are no `enum`.** A service may answer with a code that the caller's version does not
have.

## What a contract cannot say yet

All of these are *planned*. Each gets a notation when the first contract needs it.

- An operation that names the JSON around its answer, such as the `PagedResponse` of
  [`lib`](../contracts/lib/http.md), and the JSON around a whole list or a cursor
- The JSON around the data of an event
- What a part of a path looks like, such as `{imageId}`
- Calls that do not send or answer JSON: uploads, downloads, an empty answer
- An object whose keys are not known, with a rule for the keys
- Exactly one, at least one, or all of several fields
- A rule that depends on two fields, or on whether a field is there
- A rule that narrows a field and still lets it be absent
- A text that must not match a pattern
- A list with a fixed length and a type for each place
- A limit that leaves out its own value, such as "more than 0"

How two services behave, such as "after this answer, the client tries again", is no part of a contract. A
contract describes data.
