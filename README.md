# dizge-contracts

The shapes dizge services exchange: HTTP bodies, operations, events and error codes. The files are
YAML, the wire is JSON.

**Status:** there is no contract yet, they are added one by one. The generator checks the contracts
and generates JSON Schemas, and types, operations, events and error codes in Rust and TypeScript.
[docs/hard-cases.md](docs/hard-cases.md) lists what the tool has to get right.

## Layout

```
contracts/images/
  contract.yaml              name, version, languages and the types it uses
  operations.yaml            the HTTP API
  events.yaml
  errors.yaml
  types/
    ImageDto.yaml            one object, with the small types only it uses
    ThumbnailDto.yaml
    ...
    shared.yaml              small types that several files use
```

- The folder has the name of its contract.
- Each object has a file of its own name, so a diff names what it changed.
- A file or folder of another name is refused.
- A type is written once. Files of one contract see each other's types without `use`.
- `types/` may have folders of its own, such as `types/commands/`. They only sort the files.

## Types

```yaml
CreateImageRequest:
  fields:
    name: ImageName
    caption?: Caption
    maxWidth?: MaxWidth | null
```

| Written | Meaning |
|---|---|
| `name: T` | Always there, never null |
| `name?: T` | May be absent |
| `name: T \| null` | Always there, may be null |
| `T[]` | A list |
| `string`, `integer`, `number`, `boolean`, `object`, `any` | As in JSON |
| `uuid`, `timestamp` | A UUID with hyphens; an RFC 3339 moment with a time zone |

The name of a type starts with a capital letter and has only letters and digits. A type with a
name is never null: write `| null` where it is used.

A field that is not listed is refused, unless the type says `open: true`.

A field or a type that needs more than its name is a map: `type`, `doc`, `enum`, `pattern`, `min`,
`max`, `minLength`, `maxLength`, `minItems`, `maxItems`, `unique`, `notBlank`. `unique: true` is for
a list that has no value twice. Write `doc` only when it says something the name does not. `enum` is
a list of values, or a map from each value to its doc.

A key that means nothing for its type is refused, such as `min` on a string. An object inside an
object is a type with a name of its own.

A pattern has examples beside it, because a wrong pattern gives wrong code in every language:

```yaml
AlbumName:
  type: string
  pattern: '^[a-z][a-z0-9_]*(\.[a-z][a-z0-9_]*)*$'
  valid: [holidays, holidays.summer]
  invalid: [Holidays.Summer, holidays.]
```

The generator tries the examples. Write `[0-9]` instead of `\d`: languages differ on `\d`, `\w`,
`\s` and `\b`.

### One of several types

```yaml
Photo:
  tag: { type: photo }
  fields:
    width: integer

Media:
  oneOf: [Photo, Drawing]
```

`tag` is a field that always has the same value, here `"type": "photo"`. `oneOf` is one of the types
it names, and the tag says which. They are types of the same contract, with `fields` or with a
`oneOf` of their own. One of them may be without a tag, when it has no field of that name.

### Rules between fields

`when` is a table: for each value of one field, what the others hold.

```yaml
when:
  status:
    queued:    { startedAt: null,      finishedAt: null }
    succeeded: { startedAt: timestamp, finishedAt: timestamp }
```

A rule for several values names them together: `queued, running:`. Every value of the field is in
the table, with `{}` when it has no rule. A rule only narrows what the field holds: to null, to
another type, or to one of the types of a `oneOf`. `absent` leaves the field out.

A field that may be null has a table too:

```yaml
when:
  folder_id:
    uuid: {}
    null: { position: absent, media: Photo }
```

`atMostOne: [cursor, offset]` lets one of the fields have a value, not both. `schema` takes plain
JSON Schema, for the few types this notation cannot say. `$ref: "#/$defs/Name"` in it names a type
of the same contract.

### Types of another contract

`use` in `contract.yaml` names them. They are never copied, and two contracts may not use each
other.

```yaml
use:
  text-search: [SearchRequest]
```

## Operations

```yaml
listImages:
  http: GET /images
  query: PageParams
  returns: page of ImageDto
```

`returns` is a type, or `list of`, `page of` or `cursor of` a type. `body` is the type of the
request. Write the name of an operation like `listImages`, it is a name in the code too.

## Events and errors

`events.yaml` names each event. `data` is the name of the type that `fields` describes, `subject`
the field that says what the event is about. It is a text that is always there. Without `fields`,
`data` is a type of `types/`. Write `subject: null` when the data does not say what the event is
about.

`errors.yaml` lists the error codes under their HTTP status, written like the values of an `enum`.
The list is open: a service may answer a code that is not in it.

## Languages

`contract.yaml` names the languages that get a package of the contract. A contract that it uses needs
the same ones. With `languages: []` it has only its JSON Schema.

```yaml
languages: [rust, typescript]
```

## JSON Schema

`schemas/` has a JSON Schema for each contract, and each package has a copy of its own. It checks
what a type of Rust or TypeScript cannot: patterns, limits and the rules between fields. The files
are generated, so change the YAML instead.

Each type is under `$defs`. A type of another contract stays in the file of that contract, as in
`text-search.json#/$defs/SearchRequest`, so give a validator every file.

## Rust

`crates/contracts` has a package for each contract with `rust` in its `languages`, such as
`dizge-contracts-images`. A service takes only the packages it needs:
`use dizge_contracts_images::ImageDto;`. The packages are generated too, except their `tests/`.

A package has the `version` of its `contract.yaml`. While dizge is in development that is `0.0.*`,
and each change raises the last number.

- An object is checked with its JSON Schema when it is read, also inside another one:
  `serde_json::from_str::<ImageDto>(text)` refuses `color: sky`. Nothing else has to be called.
- What a service writes is not checked, and neither is a type without fields that is read on its
  own, such as `Color`.
- `schemas()` of each package gives the JSON Schemas as text.
- `uuid` and `timestamp` are a `String`, so no digit of a timestamp is lost.
- `note?: string` is an `Option`. `note?: string | null` is an `Option<Option<String>>`: `None` is
  absent, `Some(None)` is null.
- An `enum` written in a field is named after both, such as `ImageDtoFormat`.
- A `oneOf` is an enum with a variant for each type it names, so a `match` tells them apart:
  `Media::Photo(photo)`. A `oneOf` in it keeps its own enum:
  `Media::Drawing(Drawing::Sketch(sketch))`.
- The struct of a type has no field for its `tag`. The tag is written with the other fields, and a
  record with another one is refused.
- A word that Rust keeps for itself ends with `_`: `type` is `type_`. A name that starts with a digit
  gets a `_` in front: the value `2` is `_2`.
- `operations::GET_IMAGE` has the `method` and the `path` of an operation, `errors::IMAGE_NOT_FOUND`
  the `code` and the `status` of an error.
- `ImageResizedData::TYPE` is the `type` of the event with this data, and `subject()` its subject.
  It is not the `tag` of the data.

## TypeScript

`packages` has a package for each contract with `typescript` in its `languages`, named and versioned
like the Rust ones. They are published as they are in git, so there is nothing to build. They are
generated too, except their `tests/`.

- `JSON.parse` checks nothing, so each type has a function for that:
  `readImageDto(JSON.parse(text))` returns an `ImageDto`, or throws an error that names every
  problem.
- `uuid` and `timestamp` are a `string`. `new Date()` would drop digits of a timestamp.
- An `enum` is a union of its values. One in a field is named after both, such as `ImageDtoFormat`.
- A `oneOf` is a union of the types it names. The `tag` is a field with one value, so
  `media.type === "photo"` tells TypeScript which type it has. A type without a tag is found with
  `"type" in result`.
- The readers use `ajv`, which makes code while it runs. They do not work in a page that forbids
  `eval`.
- `operations.getImage` has the `method` and the `path` of an operation, and
  `errors.IMAGE_NOT_FOUND` is its status.
- `events["images.image.resized"](data)` reads the data of an event.
- `schemas` has the JSON Schemas, by file name.

## Development

```bash
cargo run -- contracts     # check the contracts and list what they hold
cargo run -- contracts .   # check them and generate every file again
task check                 # before a push
task test                  # every test
task typescript            # check and test the TypeScript packages
pnpm install               # after a contract is added, or uses another one
```

The generator is in `crates/generator`. Its `templates` folder has the code that is the same in every
package, `src` writes the rest.

Everything about tests is in a `tests` folder. `crates/generator/tests/sample` has made-up contracts
with every part of the notation, and the packages generated from them. The tests in these packages
use them like a service does. After a change in the generator or in the sample, generate them again:

```bash
cargo run -- crates/generator/tests/sample/contracts crates/generator/tests/sample
```

Cargo reads every `Cargo.toml` before it runs, so a broken one in `crates/contracts` or in the sample
stops the generator too. `git restore` with that folder brings it back.
