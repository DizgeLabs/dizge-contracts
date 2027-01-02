# dizge-contract-types

The packages of the [dizge contracts](https://github.com/DizgeLabs/dizge-contracts) have the error codes and the
operations of a service as constants. This package has the two types of these constants, `ErrorCode` and
`Operation`. So a function that takes an `ErrorCode` takes one from every package:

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

You rarely need to add it yourself: each package with error codes has the type too, such as
`dizge_contracts_lib::errors::ErrorCode`. Add it when your code works with the constants of any contract, and
not with those of one.
