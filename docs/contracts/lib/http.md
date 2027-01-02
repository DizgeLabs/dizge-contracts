# Requests and answers over HTTP

Every service answers requests over HTTP, one with images and another with search hits. What is around them is
the same everywhere, so a program that talks to many services reads all of them in one way:

| The request | The answer |
|---|---|
| asks for one value | [`DataResponse`](#one-value) |
| asks for a list | [`PagedResponse`](#one-page-of-a-list) |
| is refused, or something breaks | [`ErrorResponse`](#an-error) |

A request has something in common too: a header that says [who is asking](#who-is-asking).

> This part needs version `0.0.2` of the package, or a newer one. The header and the codes for 401, 403 and 503
> need `0.0.4`.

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
| `field` | Which value: [where it is in the request, then its name](#where-the-value-is), such as `body.size` |
| `code` | What is wrong with it, for programs, or `null`. It is [one of these](#the-codes-of-a-value), or one that the service adds. |
| `message` | What is wrong with it, for people |

### Where the value is

`field` begins with one of four places:

| Place | The value is in | For example |
|---|---|---|
| `body` | the JSON that was sent | `body.size` |
| `query` | the address, after the `?` | `query.page` |
| `path` | the address, before the `?` | `path.id` |
| `header` | a header of the request | `header.idempotency-key` |

It is only the place, such as `body`, when the mistake does not belong to one value:

- The body cannot be read at all.
- Two fields have a value, and [only one of them may](../../rules-between-fields.md#at-most-one-of-several-fields).
  Either of them could be the wrong one. In other rules between fields, it is clear which field is wrong, and
  `field` names it.
- The service does not know which value is wrong, for example in an address with two of them. Then it is `path`.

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

These codes can come from any service, whatever it does:

| Status | Code | When |
|---|---|---|
| 401 | `UNAUTHENTICATED` | It is not clear [who is asking](#who-is-asking): the request does not say it, or what it says is not valid. |
| 403 | `FORBIDDEN` | It is clear who is asking, but this person may not do this. |
| 404 | `NOT_FOUND` | There is no such address. |
| 405 | `METHOD_NOT_ALLOWED` | The address is there, but not for this method, such as `DELETE`. |
| 413 | `BODY_TOO_LARGE` | The body of the request is larger than allowed. |
| 415 | `UNSUPPORTED_MEDIA_TYPE` | The body of the request was not sent as JSON. |
| 422 | `VALIDATION_ERROR` | A value breaks a rule, or the body cannot be read. |
| 500 | `INTERNAL_ERROR` | Something unexpected went wrong. |
| 503 | `UNAVAILABLE` | The service cannot do this right now. Trying again a little later may help. |

With 401, 403, 500 and 503, the `context` of these codes is always `null`.

**Each service has more codes**, such as `IMAGE_NOT_FOUND`, in
[its own contract](../../operations-events-and-errors.md#errors). So whoever reads an error needs an answer to a
code that is new to them.

Some cases where more than one code seems to fit:

- **401 or 403?** When logging in again can help, it is 401. When it cannot, it is 403.
- **The login cannot be checked right now.** Some services check the login themselves, and have to ask the system
  that it comes from. When they cannot reach it, the answer is 503 and not 401. A program that gets a 401 logs the
  person out, although nothing is wrong with the login.
- **Nobody should learn that the image exists.** A 403 would give it away. So the service may answer with a 404 and
  its own code, such as `IMAGE_NOT_FOUND`.
- **The service knows the reason better.** It may use a code of its own with the same status, such as 403
  `IMAGE_LOCKED`.

### Where it differs from the standard

- **There is no `type`.** In the standard this is a web address that says which error it is. It may be left out,
  and here `code` does its work.
- **A field with a wrong value is refused**, such as a `status` that is a text. The standard asks to ignore such
  a field. What a service writes with the package is not affected.

## Who is asking

Most services do not check a login themselves. A program in front of them does it, the *gateway*. Every request from
outside goes through it first. When the login is right, the gateway writes the id of the person into a header, and
passes the request on to the service:

```text
x-user-id: 0190b0c8-7a3e-7cc2-9f0b-3a5d1c2e4f60
```

The id is a UUID. In Rust, the name of the header is `headers::X_USER_ID`. The package has only the name, so
[the service checks the value](../../operations-events-and-errors.md#headers).

What a service does with it:

- **It answers with 401 `UNAUTHENTICATED` when it needs the id and cannot use it.** The header is not there, it is
  empty, it is not a UUID, or it is there twice. This is no 422, because the header was written by the gateway and
  not by the one who asks.
- **It sends the header on.** When it asks another service for the same person, that request has the same header with
  the same value.

Anyone can write a header. So the id can be trusted only when both of these are true:

- **The gateway removes every `x-user-id` that comes from outside**, also where no login is needed. Otherwise
  anyone could pretend to be someone else.
- **Only the gateway and the other services can reach the service.** Whoever gets around the gateway can write any
  id.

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
package, all of them have [one type](../../use-in-rust.md#operations-errors-events-and-headers). So you can write one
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

The contract describes the JSON and the name of the header. The package does not notice when one of these is wrong:

- The numbers of a `page` fit together, and `data` has no more values than `size`.
- An error is sent with the `Content-Type` that the standard asks for, `application/problem+json`. The other
  answers are sent as `application/json`.
- The `status` of an error is the HTTP status that the answer really has, and `title` is the name of that
  status.
- The `context` of a `VALIDATION_ERROR` is a `ValidationFailure`.
- The `x-user-id` of a request is there once, and it is a UUID.

---

The YAML of it: [DataResponse.yaml](../../../contracts/lib/http/types/DataResponse.yaml),
[PagedResponse.yaml](../../../contracts/lib/http/types/PagedResponse.yaml),
[ErrorResponse.yaml](../../../contracts/lib/http/types/ErrorResponse.yaml),
[ValidationFailure.yaml](../../../contracts/lib/http/types/ValidationFailure.yaml),
[RuleCode.yaml](../../../contracts/lib/http/types/RuleCode.yaml),
[shared.yaml](../../../contracts/lib/http/types/shared.yaml),
[errors.yaml](../../../contracts/lib/http/errors.yaml) and
[headers.yaml](../../../contracts/lib/http/headers.yaml).

Back to [the contract `lib`](README.md)
