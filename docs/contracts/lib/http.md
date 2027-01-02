# What a service answers

Every service answers requests over HTTP, one with images and another with search hits. What is around them is
the same everywhere, so a program that talks to many services reads all of them in one way:

| The request | The answer |
|---|---|
| asks for one value | [`DataResponse`](#one-value) |
| asks for a list | [`PagedResponse`](#one-page-of-a-list) |
| is refused, or something breaks | [`ErrorResponse`](#an-error) |

> This part needs version `0.0.2` of the package, or a newer one.

## One value

The value is in `data`, the only field:

```json
{ "data": { "id": "9", "name": "beach" } }
```

What is in `data` is different for each request, and it may be `null`. But `data` is never left out.

In Rust this is `DataResponse<T>`. The service [says what the `T` is](../../use-in-rust.md#a-type-with-a-t),
such as `DataResponse<Image>`.

## One page of a list

A list can be too long for one answer. So a service answers with one page of it, and says which one:

```json
{
  "data": [{ "id": "9" }, { "id": "10" }],
  "page": { "number": 2, "size": 2, "total": 5, "totalPages": 3 }
}
```

In Rust this is `PagedResponse<T>`, and `page` is a `PageInfo`:

| Field | What it holds |
|---|---|
| `number` | Which page this is. The first one is 1. |
| `size` | How many values a page has at most. The last page may have fewer. |
| `total` | How many values the whole list has |
| `totalPages` | How many pages there are |

Two answers that look wrong and are not:

- **The list is empty.** `data` is empty, `number` is 1, and `total` and `totalPages` are 0.
- **The request asks for a page after the last one.** `data` is empty, and `number` is above `totalPages`.

## An error

A service cannot always do what a request asks. The image is not there, a value is wrong, or something in the
service is broken. It then answers with an error.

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

In Rust this is `ErrorResponse`:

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

### Values that are refused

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
      { "field": "body.size", "code": "TOO_SMALL", "message": "may not be less than 1" },
      { "field": "query.page", "code": "WRONG_TYPE", "message": "has to be a whole number" }
    ]
  }
}
```

In Rust this `context` is a `ValidationFailure`, and each mistake in `fieldErrors` is a `FieldError`:

| Field | What it holds |
|---|---|
| `field` | Which value: where it is in the request, then its name, such as `body.size` or `query.page`. It is only `body` when the body cannot be read at all. |
| `code` | What is wrong with it, for programs, or `null`. It is [one of these](#the-codes-of-a-value), or one that the service adds. |
| `message` | What is wrong with it, for people |

### The codes of a value

A website can use these codes to show a mistake in the language of its reader. They are the type `RuleCode`:

| Code | The value | In the contract |
|---|---|---|
| `MISSING` | is not there | a field without `?` |
| `UNKNOWN_FIELD` | is in a field that the contract does not have | |
| `WRONG_TYPE` | is something else, such as a text where a number belongs | `type` |
| `UNKNOWN_VALUE` | is not in the list of allowed values | `enum`, `tag` |
| `NOT_BLANK` | is empty or has only white space | `notBlank` |
| `TOO_SHORT`, `TOO_LONG` | has too few or too many characters | `minLength`, `maxLength` |
| `WRONG_FORM` | is written in another way, such as a date without a time zone | `pattern`, `uuid`, `timestamp` |
| `TOO_SMALL`, `TOO_LARGE` | is below or above its limit | `min`, `max` |
| `TOO_FEW`, `TOO_MANY` | is a list with too few or too many entries | `minItems`, `maxItems` |
| `NOT_UNIQUE` | is a list that has an entry twice | `unique` |
| `DOES_NOT_FIT` | does not go together with another field | `when`, `atMostOne` |
| `NOT_VALID` | breaks a rule that has no code of its own | `schema` |

Since version `0.0.3`, the Rust packages of all contracts write these codes
[when they refuse JSON](../../use-in-rust.md#when-json-is-refused). So a service does not have to find out what is
wrong with a value. It takes the code and the sentence from the error of the package.

For a mistake that the service finds itself, `as_str()` gives the text of a code:

```rust
use dizge_contracts_lib::{FieldError, RuleCode};

fn main() {
    let mistake = FieldError {
        field: "query.page".into(),
        code: Some(RuleCode::TooLarge.as_str().into()),
        message: "there are only 3 pages".into(),
    };
    assert_eq!(mistake.code.as_deref(), Some("TOO_LARGE"));
}
```

### The codes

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

### Where it differs from the standard

- **There is no `type`.** In the standard this is a web address that says which error it is. It may be left out,
  and here `code` does its work.
- **A field with a wrong value is refused**, such as a `status` that is a text. The standard asks to ignore such
  a field. What a service writes with the package is not affected.

## In Rust

A service fills the frame with its own type. The package does not count the pages, so the service does:

```rust
use dizge_contracts_lib::{PageInfo, PagedResponse};
use serde::Serialize;
use serde_json::json;

#[derive(Serialize)]
struct Image {
    id: String,
}

fn page_of<T>(data: Vec<T>, number: i64, size: i64, total: i64) -> PagedResponse<T> {
    let total_pages = (total + size - 1) / size;
    let page = PageInfo { number, size, total, total_pages };
    PagedResponse { data, page }
}

fn main() {
    let images = vec![Image { id: "9".into() }, Image { id: "10".into() }];
    let answer = page_of(images, 2, 2, 5);
    assert_eq!(json!(answer)["page"]["totalPages"], 3);
}
```

For an error it fills an `ErrorResponse`. The code and the status come from the package of a contract, here from
that of the images:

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

A service answers with its own codes and with [those of `lib`](#the-codes). Since version `0.0.3` of this
package, all of them have [one type](../../use-in-rust.md#operations-errors-and-events). So you can write one
function that takes an `ErrorCode` and fills the answer.

Whoever reads an error looks at its code first, and then knows what the `context` is:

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
                "fieldErrors": [{ "field": "body.size", "code": "TOO_SMALL", "message": "may not be less than 1" }]
            }
        }"#,
    )?;
    assert_eq!(explain(&error)?, "body.size may not be less than 1");
    Ok(())
}
```

Reading, writing and the errors of the package itself are the same for all contracts, see
[Use a contract in Rust](../../use-in-rust.md#read-and-write).

## What the service has to do

The contract describes the JSON, and nothing around it. The package does not notice when one of these is wrong:

- The numbers of a `page` fit together, and `data` has no more values than `size`.
- An error is sent with the `Content-Type` that the standard asks for, `application/problem+json`. The other
  answers are sent as `application/json`.
- The `status` of an error is the HTTP status that the answer really has, and `title` is the name of that
  status.
- The `context` of a `VALIDATION_ERROR` is a `ValidationFailure`.

---

The YAML of it: [DataResponse.yaml](../../../contracts/lib/http/types/DataResponse.yaml),
[PagedResponse.yaml](../../../contracts/lib/http/types/PagedResponse.yaml),
[ErrorResponse.yaml](../../../contracts/lib/http/types/ErrorResponse.yaml),
[ValidationFailure.yaml](../../../contracts/lib/http/types/ValidationFailure.yaml),
[RuleCode.yaml](../../../contracts/lib/http/types/RuleCode.yaml),
[shared.yaml](../../../contracts/lib/http/types/shared.yaml) and
[errors.yaml](../../../contracts/lib/http/errors.yaml).

Back to [the contract `lib`](README.md)
