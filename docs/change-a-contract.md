# Change a contract

Two services never move to a new version in the same minute. For a while, one follows the new contract
and the other still the old one. This page says how to change a contract so that both keep working.

## The one rule: the reader goes first

A reader refuses every field and every value it does not know. That is on purpose: a difference between
two services shows at once, and not weeks later as missing data. It also means that **the side that reads
the JSON has to know something new before the other side sends it.**

| The JSON is | It is read by | So you update first |
|---|---|---|
| The query or the body of a request | The service | The service, then its callers |
| An answer | The callers | The callers, then the service |
| An event | The services that listen | Those that listen, then the one that announces |

## An example

The image service answers with a [`ResizeJob`](rules-between-fields.md), whose `status` is `queued`, `done`
or `failed`. Now a job can also be `paused`. The type is only in answers, so its readers are the callers.

1. **Change the contract.** Add `paused` to the `enum`, and its row to the `when` table. Raise the version
   from `"0.0.1"` to `"0.0.2"`, and generate the packages.
2. **Move the callers to `0.0.2`.** They know `paused` now. Nobody sends it yet, and nothing breaks.
3. **Move the image service to `0.0.2`.** From here on it may answer with `paused`.

In the other order, a caller that still has `0.0.1` would refuse every job that is paused.

## Common changes

| You want to | Do this |
|---|---|
| Add a field | Add it with a `?`, so both sides can live without it. Then the reader goes first. |
| Add a value to an `enum`, or a type to a `oneOf` | The reader goes first. |
| Make sure a field is always there | Add it with a `?` first. When every sender sends it, take the `?` away in another version. |
| Remove a field | Make it optional with a `?`, reader first. When nobody sends it any more, remove it in another version. |
| Rename a field | Add the new one and remove the old one, as in the rows above. |
| Loosen a limit | The reader goes first. |
| Tighten a limit | The other way round: whoever sends the JSON goes first. |

**Is the type in requests and in answers?** Then both sides are readers. Move both to the new version
first, and only then let one of them send something new.

A type with [`open: true`](describe-an-object.md#objects-with-unknown-fields) accepts unknown fields, so
there the order does not matter for a new one.

## Raise the version

Every change of a contract needs a new `version` in its `contract.yaml`, also when only one
[part](write-a-contract.md#parts) changes. A service stays on the version it has until it moves by itself
([in Rust](use-in-rust.md#add-the-package), [in TypeScript](use-in-typescript.md#add-the-package)). The
program does not notice when you forget to raise the version.

Then see whether [the pages of the contract](write-a-contract.md#write-its-pages) are still true.

dizge is in development, and every version is `0.0.*`. So **raise the last number**, however large the
change is: `"0.0.1"` becomes `"0.0.2"`.

Does another contract [use yours](use-another-contract.md)? Then raise its version too. Cargo and npm
treat `0.0.1` and `0.0.2` as two separate packages, and in Rust a type of one does not fit where the
other is expected.

After the change, generate the packages again and commit them together with the YAML:

```bash
cargo run -- contracts .
```

---

That was the last page of the path for writing a contract. To see what the other side does with it, read
[Use a contract in Rust](use-in-rust.md) or [Use a contract in TypeScript](use-in-typescript.md). To look
up a word, use [the table](README.md#look-something-up).
