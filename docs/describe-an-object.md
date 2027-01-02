# Describe an object

An object is a type with `fields`. This page covers everything a single field can say. The examples go
into a file under `types/`, as shown in [Write a contract](write-a-contract.md#the-files).

```yaml
RenameImageRequest:
  fields:
    name: ImageName
    note?: string | null
```

The name of a type starts with a capital letter and has only letters and digits. The name of a field is
exactly the key in the JSON. The `?` is not part of it.

| JSON | Read as `RenameImageRequest` |
|---|---|
| `{ "name": "beach", "note": "Summer" }` | Accepted |
| `{ "name": "beach" }` | Accepted |
| `{ "note": "Summer" }` | Refused, `name` is missing |
| `{ "name": "beach", "color": "red" }` | Refused, there is no field `color` |

## Absent and null

A field that is not there and a field that is null are two different things. In a request to change an
image, for example, an absent `note` can mean "leave the note as it is" and a null "remove the note". So
you say for each field which of the two it allows:

| You write | `{ "note": "Summer" }` | `{ "note": null }` | `{}` |
|---|---|---|---|
| `note: string` | Accepted | Refused | Refused |
| `note?: string` | Accepted | Refused | Accepted |
| `note: string \| null` | Accepted | Accepted | Refused |
| `note?: string \| null` | Accepted | Accepted | Accepted |

If it is not obvious what an absent field means, say it in a [`doc`](#explain-with-doc). There are no
default values: an absent field stays absent for the one who reads it.

## What a field can hold

| You write | The JSON has |
|---|---|
| `string` | A text |
| `boolean` | `true` or `false` |
| `integer` | A whole number. For a number above 9007199254740991 use `string`, because JavaScript would round it. |
| `number` | A number that may have a fraction. Do not use it to count: Rust writes 3 back as `3.0`. |
| `uuid` | A text such as `"0190b0c8-7a3e-7cc2-9f0b-3a5d1c2e4f60"` |
| `timestamp` | A text with date, time and time zone: `"2026-12-31T10:00:00Z"` |
| `object` | Any JSON object |
| `any` | Any JSON, also null |
| `ImageName` | A type that you described, in any file of the contract |
| `ImageSize[]` | A list. Any type of this table can stand before the `[]`. |

`| null` goes at the end of any of them: `string | null`, `ImageSize[] | null`, `ImageName | null`.

## Limits

A field that needs more than a type becomes a map, with the type under `type`:

```yaml
ImageSize:
  fields:
    width: Pixels
    height: Pixels
    scale: { type: number, min: 0, max: 4 }
    format: { enum: [png, webp] }
    public: boolean
    colors?: { type: "string[]", minItems: 1, maxItems: 2, unique: true }
```

| Key | For | It says |
|---|---|---|
| `min`, `max` | Numbers | The smallest and the largest value, both allowed |
| `minLength`, `maxLength` | Texts | How many characters. A character outside of the alphabet, such as 😀, counts as one too. |
| `notBlank: true` | Texts | Not empty, and not only spaces |
| `minItems`, `maxItems` | Lists | How many entries |
| `unique: true` | Lists | No entry twice |

A key that makes no sense for the type is refused, such as `min` for a text. `enum` stands without a `type`,
[Allowed values](#allowed-values) explains it.

- A field with limits may be null as well: `{ type: string | null, maxLength: 9 }`.
- YAML needs quotes around a type that ends with `[]` inside `{ }`. That is why it says `"string[]"`
  here.

### Give the type a name

`Pixels` above is such a map too, with a name of its own. Do this when several fields share it:

```yaml
Pixels: { type: integer, min: 1, max: 9000 }
```

A type with a name is never null by itself. Write `| null` where you use it: `width: Pixels | null`.

## Allowed values

`enum` lists the values a text may have. Any other value is refused:

```yaml
ImageError: { enum: [too-large, unreadable, timeout] }
```

When a value needs an explanation, write a map instead of a list. A value without one ends with a colon:

```yaml
ImageStatus:
  enum:
    queued: Waits for its turn.
    paused: Waits until somebody continues it.
    resizing:
    done:
    failed: The `error` says why.
```

For a field that may also be null, give the list a name, as with `ImageError` here, and write
`error: ImageError | null`.

## The form of a text

`pattern` is a regular expression. `valid` and `invalid` are examples, and both are required: the program
tries them, and refuses the contract when the pattern does not do what they say.

```yaml
ImageName:
  type: string
  pattern: "^[a-z0-9]+(-[a-z0-9]+)*$"
  form: small letters, digits and hyphens
  maxLength: 20
  valid: [beach, beach-2026]
  invalid: [Beach, beach-, my beach]
```

- **Say it in words with `form`.** Few people can read a pattern. When a Rust service refuses a name, the error
  ends with this line: `has the wrong form: small letters, digits and hyphens`. You may leave it out, and then
  the error only says that the form is wrong.
- Begin with `^` and end with `$`. Without them it is enough if the pattern fits somewhere in the text.
- Write `[0-9]` instead of `\d`, and spell out `\w`, `\s` and `\b` as well. Rust and JavaScript do not
  agree on what they mean, so the program refuses them.

## An object inside an object

Give the inner object a name and use the name. `fields` inside of `fields` is refused.

An object may also contain itself. A folder has a list of folders, and an image can be made from another
image, which was made from another one:

```yaml
Folder:
  doc: Has folders of its own.
  fields:
    name: string
    folders: Folder[]
    imageIds: uuid[] | null
```

```yaml
ImageVersion:
  doc: An image, and the one it was made from.
  fields:
    imageId: uuid
    madeFrom: ImageVersion | null
```

Outside of a list, such a field needs `| null` or a `?`. Otherwise there is no last image, and the JSON
would never end. The program refuses that.

## Objects with unknown fields

An unknown field is refused. Where you cannot know every field, say so with `open: true`:

```yaml
Metadata:
  doc: What the camera wrote. Every camera has fields of its own.
  open: true
  fields:
    camera: string
    lens?: object
    raw: any
```

`{ "camera": "X100", "raw": null, "iso": 200 }` is accepted now. Whoever reads it also gets the unknown
field `iso`, so nothing is lost when a service passes the object on.

## Explain with `doc`

`doc` works on a type, on a field, and on most other things in a contract. It becomes a comment in the
generated code. Write it only when it says something the name does not:

```yaml
    position?: { type: integer, min: 0, doc: The place in its folder. }
```

## When the YAML is not enough

For the rare type that this notation cannot describe, `schema` takes plain
[JSON Schema](https://json-schema.org/understanding-json-schema). To name a type of the same contract in
it, write `$ref: "#/$defs/FilterByTag"`:

```yaml
ImageFilter:
  doc: A tag, or a list of filters.
  schema:
    anyOf:
      - $ref: "#/$defs/FilterByTag"
      - type: array
        items: { $ref: "#/$defs/ImageFilter" }
```

The JSON is checked as always, but the generated type is only "any JSON". So look for another way first,
most often [one of several types](one-of-several-types.md).

The program refuses a schema that is not valid, such as `type: strng`. It also refuses `$dynamicRef` and
`$recursiveRef`: Rust and TypeScript do not always agree on them, and `$ref` does the same. But it does not
notice a misspelled key. JSON Schema ignores keys that it does not know, so `minLenght` checks nothing.

---

Next: [One of several types](one-of-several-types.md)
