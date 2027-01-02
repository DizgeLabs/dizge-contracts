# dizge-contract-types

Each of the [dizge contracts](https://github.com/DizgeLabs/dizge-contracts) has a Rust package of its own. This
package has what is the same in all of them, so that one function can work with every contract:

| Name | What it is |
|---|---|
| `ErrorCode` | The type of the error codes, which every package has as constants |
| `Operation` | The type of the operations, the calls of an HTTP API |
| `Checked` | The trait of every type with rules. It checks a value without JSON. |

A function that takes an `ErrorCode` takes one from every package:

```rust
use dizge_contract_types::ErrorCode;

const IMAGE_NOT_FOUND: ErrorCode = ErrorCode {
    code: "IMAGE_NOT_FOUND",
    status: 404,
};

fn status_line(error: ErrorCode) -> String {
    format!("{} {}", error.status, error.code)
}

assert_eq!(status_line(IMAGE_NOT_FOUND), "404 IMAGE_NOT_FOUND");
```

A library that passes requests from one service to another can check them, whatever contract they come from:

```rust
use dizge_contract_types::Checked;

fn ask<T: Checked>(request: T) -> Result<T, String> {
    request.check()?;
    Ok(request)
}
```

[Check a value without JSON](https://github.com/DizgeLabs/dizge-contracts/blob/main/docs/use-in-rust.md#check-a-value-without-json)
says what the error looks like.

You rarely need to add this package yourself: each contract has the names too, such as
`dizge_contracts_lib::errors::ErrorCode` and `dizge_contracts_lib::Checked`. Add it when your code works with any
contract, and not with a certain one.
