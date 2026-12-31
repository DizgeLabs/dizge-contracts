# The answer when a request fails

A service cannot always do what a request asks. The image is not there, a value is wrong, or something in the
service is broken. It then answers with an **error**, and all services write it in the same form.

Here a service that stores images was asked for one that it does not have:

```json
{
  "title": "Not Found",
  "status": 404,
  "detail": "Image not found",
  "code": "IMAGE_NOT_FOUND",
  "context": { "resource": "image", "id": "9" }
}
```

The form follows [RFC 9457](https://www.rfc-editor.org/rfc/rfc9457.html), a standard for errors over HTTP. A
program that knows the standard understands `title`, `status` and `detail`. The standard allows more fields,
and `code` and `context` are ours.

> This part is not released yet. Version `0.0.1` on crates.io has only [`health`](health.md).

## The error

In Rust this is `ErrorResponse`.

| Field | What it holds |
|---|---|
| `title` | The name of the HTTP status, `Not Found` for 404. It is the same for every error with this status. |
| `status` | The HTTP status of the answer, from 400 to 599 |
| `detail` | What went wrong this time, for people |
| `code` | What went wrong, [for programs](#the-codes): capital letters, digits and `_`, with a letter first |
| `context` | More about the error, or `null`. What is in it depends on the code. |

- **No field is ever left out.** An error with nothing more to say has `"context": null`.
- **More fields are allowed**, unlike in most types of a contract. The standard asks those who read an error to
  ignore the fields that they do not know.

## Values that are refused

A request can have several mistakes at once. An error with the code `VALIDATION_ERROR` names all of them in its
`context`:

```json
{
  "title": "Unprocessable Content",
  "status": 422,
  "detail": "The request breaks a rule",
  "code": "VALIDATION_ERROR",
  "context": {
    "fieldErrors": [
      { "field": "body.size", "code": null, "message": "must be at least 1" },
      { "field": "query.page", "code": "NOT_A_NUMBER", "message": "must be a number" }
    ]
  }
}
```

In Rust this `context` is a `ValidationFailure`, and each mistake in `fieldErrors` is a `FieldError`:

| Field | What it holds |
|---|---|
| `field` | Which value: where it is in the request, then its name, such as `body.size` or `query.page`. It is only `body` when the body cannot be read at all. |
| `code` | What is wrong with it, for programs, or `null`. It is written like the `code` of the error. |
| `message` | What is wrong with it, for people |

## The codes

These codes can come from any service. They are about the request itself, not about what the service does:

| Status | Code | When |
|---|---|---|
| 404 | `NOT_FOUND` | There is no such address. |
| 405 | `METHOD_NOT_ALLOWED` | The address is there, but not for this method, such as `DELETE`. |
| 413 | `BODY_TOO_LARGE` | The body of the request is larger than allowed. |
| 415 | `UNSUPPORTED_MEDIA_TYPE` | The body of the request was not sent as JSON. |
| 422 | `VALIDATION_ERROR` | A value breaks a rule, or the body cannot be read. |
| 500 | `INTERNAL_ERROR` | Something unexpected went wrong. The `context` is always `null`. |

**Each service has more codes**, such as `IMAGE_NOT_FOUND`, in
[its own contract](../../operations-events-and-errors.md#errors). So whoever reads an error needs an answer to a
code that is new to them.

## In Rust

A service fills an `ErrorResponse`. The code and the status come from the package of a contract, here from that
of the images:

```rust
use dizge_contracts_images::errors;
use dizge_contracts_lib::ErrorResponse;
use serde_json::{Map, json};

fn main() {
    let error = ErrorResponse {
        title: "Not Found".into(),
        status: errors::IMAGE_NOT_FOUND.status.into(),
        detail: "Image not found".into(),
        code: errors::IMAGE_NOT_FOUND.code.into(),
        context: json!({ "resource": "image", "id": "9" }).as_object().cloned(),
        rest: Map::new(),
    };
    assert_eq!(json!(error)["status"], 404);
}
```

`rest` holds the fields that the contract does not name. A service that writes an error leaves it empty.

Whoever reads the error looks at its code first, and then knows what the `context` is:

```rust
use dizge_contracts_lib::{ErrorResponse, ValidationFailure, errors};
use serde_json::json;

fn explain(error: &ErrorResponse) -> Result<String, serde_json::Error> {
    if error.code != errors::VALIDATION_ERROR.code {
        return Ok(error.detail.clone());
    }
    let failure: ValidationFailure = serde_json::from_value(json!(error.context))?;
    let mistakes = failure.field_errors.iter();
    let mistakes = mistakes.map(|mistake| format!("{} {}", mistake.field, mistake.message));
    Ok(mistakes.collect::<Vec<_>>().join(", "))
}

fn main() -> Result<(), serde_json::Error> {
    let error: ErrorResponse = serde_json::from_str(
        r#"{
            "title": "Unprocessable Content",
            "status": 422,
            "detail": "The request breaks a rule",
            "code": "VALIDATION_ERROR",
            "context": {
                "fieldErrors": [{ "field": "body.size", "code": null, "message": "must be at least 1" }]
            }
        }"#,
    )?;
    assert_eq!(explain(&error)?, "body.size must be at least 1");
    Ok(())
}
```

Reading, writing and the errors of the package itself are the same for all contracts, see
[Use a contract in Rust](../../use-in-rust.md#read-and-write).

## What the service has to do

The contract describes the JSON, and nothing around it. The package does not notice when one of these is wrong:

- The answer is sent with the `Content-Type` that the standard asks for, `application/problem+json`.
- `status` is the HTTP status that the answer really has, and `title` is the name of that status.
- The `context` of a `VALIDATION_ERROR` is a `ValidationFailure`.

## Where it differs from the standard

- **There is no `type`.** In the standard this is a web address that says which error it is. It may be left out,
  and here `code` does its work.
- **A field with a wrong value is refused**, such as a `status` that is a text. The standard asks to ignore such
  a field. What a service writes with the package is not affected.

---

The YAML of it: [ErrorResponse.yaml](../../../contracts/lib/http/types/ErrorResponse.yaml),
[ValidationFailure.yaml](../../../contracts/lib/http/types/ValidationFailure.yaml),
[shared.yaml](../../../contracts/lib/http/types/shared.yaml) and
[errors.yaml](../../../contracts/lib/http/errors.yaml).

Back to [the contract `lib`](README.md)
