# Use a contract in TypeScript

Each contract with TypeScript in its languages is a package of its own, named after the contract:
`images` becomes `dizge-contracts-images`. This page shows what a client does with it. You do not need
to know how the contract is written.

## Add the package

The packages are not on npm yet (*planned*). Until then, pnpm can take one from git:

```bash
pnpm add "github:DizgeLabs/dizge-contracts#path:/packages/images"
```

This does not work for a contract that [uses another one](use-another-contract.md). To try a contract that
is only on your computer, run `pnpm add ../dizge-contracts/packages/images`.

To move to the newest version of the contract, run `pnpm update dizge-contracts-images`. Until then nothing
changes for you. [Change a contract](change-a-contract.md) says who has to move first.

> `images` is an example, the [README](../README.md#contracts) lists the contracts that exist. To follow this
> page with `images`, [make it on your computer](../README.md#use) and add it from there.

**It does not work where `eval` is forbidden**, such as a VS Code webview or a page with a strict
content security policy. The library that checks the JSON, [ajv](https://ajv.js.org), makes code while
it runs, so there already the `import` fails. There is no way around it yet.

## See what is in it

Open `index.d.ts` of the package. It has every type, operation, event and error code, with comments, and
your editor shows the same while you type.

## Read

`JSON.parse` checks nothing. So the package has a function `read...` for each type. It returns the value
with its type, or throws an error:

```ts
import { readRenameImageRequest } from "dizge-contracts-images";

const request = readRenameImageRequest(JSON.parse('{ "name": "beach-2026" }'));
console.log(request.name);

readRenameImageRequest(JSON.parse('{ "name": "My Beach", "note": 3 }'));
```

```text
beach-2026
Error: /name: must match pattern "^[a-z0-9]+(-[a-z0-9]+)*$"
/note: must be string
```

Do not write `JSON.parse(text) as RenameImageRequest`. TypeScript believes it, and nothing is checked.

There is no function for writing. TypeScript checks the fields while you write the code, but **not
whether a name fits its pattern, or whether a job which is done has an end**. The one who reads it gets
the error. Call `read...` on your own value if you want to know before you send it.

Values from an address are always texts. Turn `"2"` into `2` before you read a query with a number.

## Absent and null

`note?` may be absent, `| null` may be null, and the two mean different things:

```ts
import type { RenameImageRequest } from "dizge-contracts-images";

const leaveTheNote: RenameImageRequest = { name: "beach" };
const removeTheNote: RenameImageRequest = { name: "beach", note: null };
```

## One of several types

When the JSON can be one of several types, one field tells them apart. TypeScript follows it:

```ts
import type { ImageSource } from "dizge-contracts-images";

function describe(source: ImageSource): string {
  switch (source.type) {
    case "file":
      return `the file ${source.fileName}`;
    case "web":
      return `the address ${source.url}`;
  }
}
```

When the contract gets a third type, this function does not compile until you handle it. That needs
`strict` in your `tsconfig.json`.

Some choices have one type without that field. Look for the field itself then:
`if ("type" in media)`.

## A type with a `<T>`

Some types leave a part open, and you say what it is. What a search found can be anything. `readSearchAnswer`
checks what is around it and returns the part as `unknown`, so read that yourself:

```ts
import { readSearchAnswer, readUploadedFile } from "dizge-contracts-images";
import type { SearchAnswer, UploadedFile } from "dizge-contracts-images";

const json = '{ "best": null, "others": [{ "type": "file", "fileName": "beach.png" }], "total": 1 }';
const answer = readSearchAnswer(JSON.parse(json));
const files = answer.others.map((other) => readUploadedFile(other));
console.log(files);

const nothing: SearchAnswer<UploadedFile> = { best: null, others: [], total: 0 };
console.log(nothing.total);
```

```text
[ { type: 'file', fileName: 'beach.png' } ]
0
```

When you write such a value, as in the last lines, you name the type and TypeScript checks all of it.

## Operations, errors, events and headers

The rest of the contract is there as constants, so no path and no code is typed by hand:

```ts
import { errors, events, headers, operations } from "dizge-contracts-images";

console.log(operations.getImage.method, operations.getImage.path);
console.log(errors.IMAGE_NOT_FOUND);
console.log(headers.X_IMAGES_LEFT);

const data = events["images.image.resized"]({
  imageId: "0190b0c8-7a3e-7cc2-9f0b-3a5d1c2e4f60",
  sizes: [],
});
console.log(data.imageId);
```

```text
GET /images/{imageId}
404
x-images-left
0190b0c8-7a3e-7cc2-9f0b-3a5d1c2e4f60
```

`errors` has the HTTP status of each code. `events` has a function for each event, by its name, that
reads and checks the data of the event. `headers` has only the name of each header. Its comment says what the value
is, and your code [checks it](operations-events-and-errors.md#headers).

A service may answer with an error code that is not in this list, so have an answer for one you do not
know:

```ts
import { errors } from "dizge-contracts-images";

function isKnown(code: string): code is keyof typeof errors {
  return Object.hasOwn(errors, code);
}

const code: string = "TOO_MANY_IMAGES";
console.log(isKnown(code) ? errors[code] : "some other error");
```

```text
some other error
```

The comment of an operation says what it answers. For `page of ImageDto`,
[the JSON around the images](operations-events-and-errors.md#what-an-answer-holds) is not in this package.

## What the types look like

| In the contract | In TypeScript |
|---|---|
| An id or a moment, `uuid` or `timestamp` | `string`. `new Date()` drops the digits after the milliseconds, so keep the text if you send it back. |
| `integer`, `number` | `number` |
| A list of allowed values | A union such as `"queued" \| "done" \| "failed"`. Without a name in the contract it is named after its type and field: `ResizeJobStatus`. |
| A type for unknown fields too, marked `open` | The unknown fields are there, as `unknown` |
| Any JSON | `unknown` |

## When JSON is refused

The error names every mistake, one on each line. The part before the colon is the place: `/name` is the
field `name`, `/sizes/1/width` the width of the second size, and `/` the whole value.

In Rust, each mistake also has [a code for programs](use-in-rust.md#when-json-is-refused). In TypeScript there is
none yet.

| The error says | It means |
|---|---|
| `/: must NOT have additional properties: nmae` | The contract has no such field. Most often the two sides use [different versions](change-a-contract.md). |
| `/: must have required property 'name'` | The field is missing. If it is optional, [another field](rules-between-fields.md) requires it here. |
| `/note: must be string` | The value has the wrong type. |
| `/status: must be equal to one of the allowed values: queued, done, failed` | The contract has no such value. |
| `/position: must be absent` | Leave `position` out. It does not go together with what [another field](rules-between-fields.md) says. |
| `/finishedAt: must be string` | The same error as for a wrong type. If the field may be null, look at what [another field](rules-between-fields.md) says. |
| `/: must NOT be valid` | Two fields have a value, and [only one of them may](rules-between-fields.md#at-most-one-of-several-fields). |

## The JSON Schemas

`schemas` holds the JSON Schema of the contract, by file name, together with those of the contracts it
uses. Give all of them to a validator, because one file refers to types in another.

---

Back to [all pages](README.md)
