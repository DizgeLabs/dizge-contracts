# dizge-contracts

Services talk to each other in JSON. When each side writes down for itself what that JSON looks like,
the two slowly drift apart, and nobody notices until data is missing.

Here the JSON is described once, in short YAML files. A program turns them into types for Rust and
TypeScript, so both sides work from the same description. JSON that does not follow it is refused the
moment it is read, and the error says where and why.

The JSON of one service or library is described in its **contract**, and each contract becomes a package
of its own. The contracts here are those of *dizge*, a set of repositories for writing backend services in
Rust.

> **Status:** the program works, and the first Rust package is on crates.io. Nothing is on npm yet. The contract `images` on these pages is an example, [these exist](#contracts).

## Install

```bash
git clone https://github.com/DizgeLabs/dizge-contracts.git
cd dizge-contracts
```

You need [Rust](https://rustup.rs) 1.99 or later. To work on the TypeScript packages you also need
Node.js 24 and [pnpm](https://pnpm.io).

## Use

Say an image service lets others rename an image. They send it JSON like
`{ "name": "beach-2026", "note": "From the summer" }`.

**1. Describe the JSON.** `contracts/images/contract.yaml` names the contract:

```yaml
contract: images
version: "0.0.1"
languages: [rust, typescript]
```

`contracts/images/types/RenameImageRequest.yaml` describes the object:

```yaml
RenameImageRequest:
  fields:
    name: ImageName
    note?: string | null

ImageName:
  type: string
  pattern: "^[a-z0-9]+(-[a-z0-9]+)*$"
  form: small letters, digits and hyphens
  maxLength: 20
  valid: [beach, beach-2026]
  invalid: [Beach, beach-, my beach]
```

`note?` may be left out, and `| null` lets it be null. `form` says in words what the pattern asks for. `valid`
and `invalid` are examples: the program tries them, so a wrong pattern is found here and not in a running
service.

**2. Generate the code.** This checks every contract and writes the packages. If something is wrong, it
says what and where. Otherwise the program prints nothing:

```bash
cargo run -- contracts .
```

```text
contracts/images/                you write this
   │
   │  cargo run -- contracts .
   ▼
crates/contracts/images/         a Rust package
packages/images/                 a TypeScript package
schemas/images.json              the same rules as JSON Schema, which most languages have tools for
```

**3. Read JSON with it.** In a Rust service that has the package as a
[dependency](docs/use-in-rust.md#add-the-package):

```rust
use dizge_contracts_images::RenameImageRequest;

fn main() -> Result<(), serde_json::Error> {
    let request: RenameImageRequest = serde_json::from_str(r#"{ "name": "beach-2026" }"#)?;
    assert_eq!(request.name, "beach-2026");

    let refused = serde_json::from_str::<RenameImageRequest>(r#"{ "name": "My Beach" }"#);
    println!("{}", refused.unwrap_err());
    Ok(())
}
```

```text
/name: WRONG_FORM: has the wrong form: small letters, digits and hyphens
```

In TypeScript, [with the package added](docs/use-in-typescript.md#add-the-package) as well:

```ts
import { readRenameImageRequest } from "dizge-contracts-images";

readRenameImageRequest(JSON.parse('{ "name": "My Beach" }'));
```

```text
Error: /name: must match pattern "^[a-z0-9]+(-[a-z0-9]+)*$"
```

## Contracts

| Contract | What it describes | Packages |
|---|---|---|
| [`lib`](docs/contracts/lib/README.md) | What all services have in common. So far that is `health`: how a service is, with the result of each of its checks, and `http`: the JSON around its answers, its errors, and the header that says who is asking. | [Rust](https://crates.io/crates/dizge-contracts-lib) |

## Where to go next

| You want to | Read |
|---|---|
| Write a contract | [Write a contract](docs/write-a-contract.md), the first of six short pages |
| Use a contract in a Rust service | [Use a contract in Rust](docs/use-in-rust.md) |
| Use a contract in TypeScript | [Use a contract in TypeScript](docs/use-in-typescript.md) |
| Know what a word or a sign in a YAML file means | [Look something up](docs/README.md#look-something-up) |
| Change the program that generates the code | [How it works](docs/development/how-it-works.md) |

## Good to know

- **Unknown means refused.** A field or a value that the contract does not have is an error, unless the
  contract marks the object as open. [Change a contract](docs/change-a-contract.md) says how two
  services still get to a new version one after the other.
- **JSON is checked when your code reads it, not when it writes it.** A mistake of the writer shows at
  the one who reads.
- **The TypeScript packages do not work where `eval` is forbidden**, such as a VS Code webview or a page
  with a strict content security policy.
- **It is an early version.** The YAML and the generated code can still change. Some JSON cannot be
  described yet, [here is the list](docs/development/how-it-works.md#what-a-contract-cannot-say-yet).

## Development

You need [Task](https://taskfile.dev). Most tasks come from
[dizge-repo-kit](https://github.com/DizgeLabs/dizge-repo-kit).

```bash
task tools        # once, installs what the tasks use
task check        # before a push
task test         # every Rust test
task typescript   # checks and tests the TypeScript packages
```

[How it works](docs/development/how-it-works.md) explains the code, and what to run after a change.

## License

[MIT](LICENSE)
