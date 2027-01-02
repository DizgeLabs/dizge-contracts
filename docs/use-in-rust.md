# Use a contract in Rust

Each contract with Rust in its languages is a package of its own, named after the contract: `images`
becomes `dizge-contracts-images`. This page shows what a service does with it. You do not need to know
how the contract is written.

## Add the package

The packages are on [crates.io](https://crates.io/search?q=dizge-contracts), so a service takes them like any
other crate:

```toml
[dependencies]
dizge-contracts-images = "0.0.1"
serde_json = "1"
```

To move to a new version of the contract, change `version` in this line. Until then nothing changes for you.
[Releases](https://github.com/DizgeLabs/dizge-contracts/releases) says what changed in each version, and
[Change a contract](change-a-contract.md) says which service has to move first.

To try a contract that is only on your computer, use
`{ path = "../dizge-contracts/crates/contracts/images" }`.

> `images` is an example, the [README](../README.md#contracts) lists the contracts that exist. To follow this
> page with `images`, [make it on your computer](../README.md#use) and add it from there.

## See what is in it

This opens a page with every type, operation, event and error code of the package:

```bash
cargo doc --open --no-deps --package dizge-contracts-images
```

## Read and write

Read with `serde_json`, as you would with any type. The checks happen on the way, there is nothing else
to call:

```rust
use dizge_contracts_images::RenameImageRequest;

fn main() -> Result<(), serde_json::Error> {
    let request: RenameImageRequest = serde_json::from_str(r#"{ "name": "beach-2026" }"#)?;
    assert_eq!(request.name, "beach-2026");

    let refused = serde_json::from_str::<RenameImageRequest>(r#"{ "name": "My Beach" }"#);
    let error = refused.unwrap_err().to_string();
    assert_eq!(error, "/name: WRONG_FORM: has the wrong form: small letters, digits and hyphens");
    Ok(())
}
```

It works the same wherever serde reads for you, such as `Json<RenameImageRequest>` in axum, or a query
like `page=2` with `serde_urlencoded`.

To write, fill the struct and call `serde_json::to_string`. **What you write is not checked.** Rust makes
sure that every field is filled, but not that a name fits its pattern, or that a job which is done has an
end. The one who reads it gets the error. When nobody reads it, because the value never becomes JSON, it can be
[checked in Rust](#check-a-value-without-json).

## Absent and null

A field that may be absent is an `Option`. If it may also be null, it is an `Option` in an `Option`,
because the two mean different things:

```rust
use dizge_contracts_images::RenameImageRequest;

fn what_to_do(request: &RenameImageRequest) -> &str {
    match &request.note {
        None => "the note is absent: leave it as it is",
        Some(None) => "the note is null: remove it",
        Some(Some(note)) => note,
    }
}

fn main() -> Result<(), serde_json::Error> {
    let request = serde_json::from_str(r#"{ "name": "beach", "note": null }"#)?;
    assert_eq!(what_to_do(&request), "the note is null: remove it");
    Ok(())
}
```

A field that is always there but may be null is a single `Option`. There, `None` means null.

## One of several types

When the JSON can be one of several types, you get an `enum` and a `match` tells them apart:

```rust
use dizge_contracts_images::{ImageSource, UploadedFile};

fn describe(source: &ImageSource) -> String {
    match source {
        ImageSource::UploadedFile(file) => format!("the file {}", file.file_name),
        ImageSource::WebAddress(address) => format!("the address {}", address.url),
    }
}

fn main() -> Result<(), serde_json::Error> {
    let source = serde_json::from_str(r#"{ "type": "file", "fileName": "beach.png" }"#)?;
    assert_eq!(describe(&source), "the file beach.png");

    let file = UploadedFile { file_name: "beach.png".into() };
    let json = serde_json::to_string(&ImageSource::UploadedFile(file))?;
    assert_eq!(json, r#"{"type":"file","fileName":"beach.png"}"#);
    Ok(())
}
```

The field that tells them apart in the JSON, here `type`, is not in the struct. It is added when you
write and checked when you read, so you cannot get it wrong. When the contract gets a third type, this
`match` does not compile until you handle it.

## A type with a `<T>`

Some types leave a part open, and you say what it is. What a search found can be anything, here the names of
images:

```rust
use dizge_contracts_images::SearchAnswer;

fn main() -> Result<(), serde_json::Error> {
    let json = r#"{ "best": "beach", "others": ["sea"], "total": 2 }"#;
    let answer: SearchAnswer<String> = serde_json::from_str(json)?;
    assert_eq!(answer.others, ["sea"]);

    let numbers = serde_json::from_str::<SearchAnswer<i64>>(json);
    assert!(numbers.is_err());
    Ok(())
}
```

Your type reads its own part and refuses what does not fit. The contract checks the rest, such as that `total`
is not below 0. To write such a type, yours only needs `Serialize`. To read it, it needs `Deserialize` too.

`SearchAnswer` has a rule for what is around the `T`: at most 50 `others`. Types with such a rule are read in
two steps, and that has three effects:

- The `T` needs texts of its own, a `String` and not a `&str`.
- Its whole numbers have to fit in an `i64` or a `u64`.
- A field that is in the JSON twice is not refused, neither in the `T` nor around it. The last one counts.

## Operations, errors, events and headers

The rest of the contract is there as constants, so no path and no code is typed by hand:

```rust
use dizge_contracts_images::{ImageResizedData, errors, headers, operations};

fn main() {
    assert_eq!(operations::GET_IMAGE.method, "GET");
    assert_eq!(operations::GET_IMAGE.path, "/images/{imageId}");

    assert_eq!(errors::IMAGE_NOT_FOUND.code, "IMAGE_NOT_FOUND");
    assert_eq!(errors::IMAGE_NOT_FOUND.status, 404);

    assert_eq!(headers::X_IMAGES_LEFT, "x-images-left");

    let image_id = "0190b0c8-7a3e-7cc2-9f0b-3a5d1c2e4f60".to_owned();
    let data = ImageResizedData { image_id, sizes: vec![] };
    assert_eq!(ImageResizedData::TYPE, "images.image.resized");
    assert_eq!(data.subject(), "0190b0c8-7a3e-7cc2-9f0b-3a5d1c2e4f60");
}
```

`TYPE` is the name of the event, `subject` what it is about. The package does not send anything, it only
gives you the names. The same is true for a header: its comment says what the value is, and your service
[checks it](operations-events-and-errors.md#headers).

A service may answer with an error code that is not in this list, so have an answer for one you do not
know:

```rust
use dizge_contracts_images::errors;

fn explain(code: &str) -> &str {
    if code == errors::IMAGE_NOT_FOUND.code {
        "This image does not exist any more."
    } else {
        "Something went wrong."
    }
}

fn main() {
    assert_eq!(explain("TOO_MANY_IMAGES"), "Something went wrong.");
}
```

The error codes of all packages have one type, `ErrorCode`. So one function takes the codes of every contract,
and also one that your service writes itself:

```rust
use dizge_contracts_images::errors::{ErrorCode, IMAGE_NOT_FOUND};
use dizge_contracts_lib::errors::NOT_FOUND;

const IMAGE_TOO_OLD: ErrorCode = ErrorCode { code: "IMAGE_TOO_OLD", status: 410 };

fn status_line(error: ErrorCode) -> String {
    format!("{} {}", error.status, error.code)
}

fn main() {
    assert_eq!(status_line(IMAGE_NOT_FOUND), "404 IMAGE_NOT_FOUND");
    assert_eq!(status_line(NOT_FOUND), "404 NOT_FOUND");
    assert_eq!(status_line(IMAGE_TOO_OLD), "410 IMAGE_TOO_OLD");
}
```

The operations have one type too, `Operation`. Both types are in the package `dizge-contract-types`. You rarely
add it yourself, because each package has the type next to its constants, here `errors::ErrorCode`. Add it in
code that works with every contract and has the package of none.

The comment of an operation says what it answers. For `page of ImageDto`,
[the JSON around the images](operations-events-and-errors.md#what-an-answer-holds) is not in this package.

## What the types look like

| In the contract | In Rust |
|---|---|
| A field `folderId` | `folder_id`. In the JSON it stays `folderId`. |
| An id or a moment, `uuid` or `timestamp` | `String`, because converting could lose digits of the moment. Convert it where you calculate with it. |
| `integer`, `number` | `i64`, `f64` |
| A list | `Vec` |
| A type in a field of its own type | A `Box`: `Option<Box<ImageVersion>>` |
| A list of allowed values | An `enum`. Without a name in the contract it is named after its type and field: `ResizeJobStatus`. `as_str()` gives the text that is in the JSON. |
| A type for unknown fields too, marked `open` | A field `rest` holds them. They are written again with the others. Writing fails when `rest` has a field that the contract names. |
| Any JSON | `serde_json::Value` |
| A name that Rust keeps for itself, such as `type` | `type_` |
| A name that begins with a digit, such as `2x` | `_2x` |

## When JSON is refused

There are two kinds of errors. The first comes from serde, the library that reads the JSON. It is about the
shape: a field is missing or unknown, or has another type. It stops at the first mistake.

| The error says | It means |
|---|---|
| ``unknown field `nmae`, expected `name` or `note` at line 1 column 8`` | The contract has no such field. Most often the two sides use [different versions](change-a-contract.md). |
| ``missing field `name` at line 1 column 2`` | The field is missing. |
| ``unknown variant `lost`, expected one of `too-large`, ...`` | The contract has no such value. Again, often a different version. |
| `invalid type: null, expected a string at line 1 column 12` | The field is there, but may not be null. |

The second kind comes from the rules of the contract. It names every mistake of an object, each on a line of its
own. A line has three parts, with `: ` between them:

```text
/name: WRONG_FORM: has the wrong form: small letters, digits and hyphens
/caption: TOO_SHORT: needs at least 3 characters
```

1. **The place.** `/name` is the field `name`, and `/tags/1` the second entry of `tags`. Nothing stands there when
   it is about the object itself.
2. **A code for programs.** It stays the same when the sentence gets better. All of them are in
   [the contract `lib`](contracts/lib/http.md#the-codes-of-a-value), as the type `RuleCode`.
3. **A sentence for people.** When it ends with ``because of `status` ``, the value is fine on its own, but not
   together with [what the field `status` says](rules-between-fields.md).

Good to know:

- **Only the errors of serde repeat the value**, as `lost` in the table. It may be long or a password, so think
  before you show such an error or write it to a log.
- In an object that is [one of several types](one-of-several-types.md), a missing or unknown field is an error of
  the second kind too: `/fileName: MISSING: is required`.
- In an object inside another one, the place begins at the inner object. A wrong `width` of a size is
  `/width`, not `/sizes/0/width`.
- `3.0` is refused where the contract says `integer`, although JavaScript accepts it.

To take the lines apart, look at how the text begins. Only the second kind begins with `/` or `:`. `serde_json`
may add a position after the last line, such as ` at line 1 column 51`, and that is no part of the sentence:

```rust
use dizge_contracts_images::UpdateImageRequest;

/// The place, the code and the sentence of each mistake.
fn mistakes(error: &str) -> Vec<(&str, &str, &str)> {
    if !error.starts_with(['/', ':']) {
        return vec![];
    }
    let error = error.rsplit_once(" at line ").map_or(error, |(lines, _)| lines);
    let parts = error.lines().filter_map(|line| {
        let (place, rest) = line.split_once(": ")?;
        let (code, sentence) = rest.split_once(": ")?;
        Some((place, code, sentence))
    });
    parts.collect()
}

fn main() {
    let refused = serde_json::from_str::<UpdateImageRequest>(r#"{ "caption": "ab" }"#);
    let error = refused.unwrap_err().to_string();
    assert_eq!(mistakes(&error), [("/caption", "TOO_SHORT", "needs at least 3 characters")]);
}
```

**One gap to know:** the check belongs to objects. A type that is only a text, such as `ImageName`, is a
plain `String` in Rust. Read on its own, outside of an object, it is not checked.

## Check a value without JSON

**If you write a service, you do not need this.** Reading JSON checks everything already. This is for a library that
connects services.

Two services can run in one program, and call each other with the types of a contract directly. No JSON is written or
read on the way, so nothing looks at the rules. The library that passes the call on can do it, in one place for all
services. Every `struct` and `enum` of a contract has the trait `Checked` for that:

```rust
use dizge_contracts_images::{Checked, ImageResizedData, ImageSize, ImageSizeFormat, RenameImageRequest};

/// Passes a request on to another service in the same program.
fn ask<T: Checked>(request: T) -> Result<T, String> {
    request.check()?;
    Ok(request)
}

fn main() {
    let request = RenameImageRequest { name: "My Beach".into(), note: None };
    let error = ask(request).unwrap_err();
    assert_eq!(error, "/name: WRONG_FORM: has the wrong form: small letters, digits and hyphens");

    let size = ImageSize {
        width: 0,
        height: 480,
        scale: 1.0,
        format: ImageSizeFormat::Png,
        public: true,
        colors: None,
    };
    let data = ImageResizedData { image_id: "9".into(), sizes: vec![size] };
    let error = ask(data).unwrap_err();
    assert_eq!(
        error,
        "/imageId: WRONG_FORM: is not a uuid\n/sizes/0/width: TOO_SMALL: may not be less than 1"
    );
}
```

The trait is the same in every package, so this function takes the types of every contract. A library that has the
package of none finds it in `dizge-contract-types`.

The lines are those of [JSON that is refused](#when-json-is-refused), with one difference: **the place begins at the
value that you check**, also for a mistake in an object inside of it. And all of these mistakes are named at once.
Reading stops at the first inner object that is wrong, and its place begins there, here with `/width`.

- **[A type with a `<T>`](#a-type-with-a-t)** is checked together with what you put into it, so your type needs
  `Checked` too. The types of a contract have it, and so has a list or an `Option` of them. For a type of your own,
  write the trait yourself. When it has no rules, `check` returns `Ok(())`.
- **A text or a number alone cannot be checked**, and the code does not compile. A type such as `ImageName` is a
  plain `String` in Rust, which does not know its rules. In an object, it is checked.
- **A value that cannot become JSON is refused**, such as an open type with a known field in `rest`:
  ``: NOT_VALID: `camera` is in `rest`, but the contract names it``.

## The JSON Schemas

`schemas()` returns the JSON Schema of the contract as text, by file name, together with those of the
contracts it uses. Give all of them to a validator, because one file refers to types in another.

---

Back to [all pages](README.md)
