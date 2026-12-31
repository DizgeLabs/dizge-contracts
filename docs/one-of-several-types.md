# One of several types

An image can come from an uploaded file or from a web address, and the two need different fields. This
page describes such a choice. It builds on [Describe an object](describe-an-object.md).

```yaml
ImageSource:
  oneOf: [UploadedFile, WebAddress]

UploadedFile:
  tag: { type: file }
  fields:
    fileName: string

WebAddress:
  tag: { type: web }
  fields:
    url: string
```

- **`oneOf`** lists the types to choose from.
- **`tag`** is a field that always has the same value. The one who reads the JSON looks at it to know
  which type it is. `tag: { type: file }` means that the JSON has `"type": "file"`.

| JSON | Read as `ImageSource` |
|---|---|
| `{ "type": "file", "fileName": "beach.png" }` | Accepted, an `UploadedFile` |
| `{ "type": "web", "url": "https://example.com/beach.png" }` | Accepted, a `WebAddress` |
| `{ "type": "ftp", "url": "x" }` | Refused, `type` is neither `file` nor `web` |
| `{ "type": "file", "url": "x" }` | Refused, an `UploadedFile` has a `fileName` and no `url` |
| `{ "url": "x" }` | Refused, `type` is missing |

Things to know about the tag:

- **It is in the JSON, but not under `fields`.** `tag` already describes it.
- **You choose its name.** `tag: { kind: file }` works as well. All types of one `oneOf` use the same
  name, each with its own value.
- **It belongs to the type.** An `UploadedFile` has its tag everywhere, also where it is used on its own.

The types in a `oneOf` are types of the same contract. A list or a plain text cannot be one of them.

## A choice inside a choice

A type in `oneOf` may be a `oneOf` itself. `Media` is a photo, a sketch, a painting or a link:

```yaml
Media:
  doc: Whatever becomes an image.
  oneOf: [Photo, Drawing, Link]
```

```yaml
Drawing:
  oneOf: [Sketch, Painting]
```

In the JSON there is no trace of `Drawing`, only the tag of the sketch or the painting. In code it is a
group: you can treat all drawings alike without listing them.

## One type without a tag

One of the types may be without a `tag`, for JSON whose form you cannot choose. In `Media` that is
`Link`. JSON without the tag field is then read as that type. The type cannot be `open`, or a forgotten
tag would go unnoticed.

---

Next: [Rules between fields](rules-between-fields.md)
