# The contract `lib`

Some of the JSON of a service has nothing to do with what the service does. A service that stores images and
one that searches texts do different work, but both are asked whether they are healthy. When all services
answer that in the same form, one dashboard can show all of them.

`lib` describes this shared JSON. What only one service has, such as an image, is in the contract of that
service.

## What is in it

Each topic is a part of the contract, with a page of its own:

| Part | What it describes |
|---|---|
| [`health`](health.md) | How a service is, and the result of each of its checks |
| [`http`](http.md) | What a service answers over HTTP: one value, one page of a list, or an error. And the header that says who is asking. |

## Who uses it

- **A service** fills the types and answers with them.
- **A program that asks many services**, such as a dashboard, reads the answers with the same types. An
  answer that does not follow the contract is refused, and the error says where and why.

## The package

All parts are in one package, `dizge-contracts-lib`. It is for Rust only, so a website cannot use it.

- **Add it** as in [Use a contract in Rust](../../use-in-rust.md#add-the-package), with
  `dizge-contracts-lib` in place of `dizge-contracts-images`.
- **The part is not in the path of a type.** It is `dizge_contracts_lib::HealthReport`, without `health`.
- **All parts have one version.** A new version may be about a part that you do not use. Then nothing
  changes for you. [Releases](https://github.com/DizgeLabs/dizge-contracts/releases?q=dizge-contracts-lib)
  says what changed in each version.

---

Next: [the health of a service](health.md) or [requests and answers over HTTP](http.md). The YAML is in
[contracts/lib](../../../contracts/lib). Back to [all pages](../../README.md)
