# A part that the code chooses

A search answers with the best hit, the other hits, and how many there are. A search for images finds images,
and one for folders finds folders, but everything around the hits is the same. This page describes such a type
once, and leaves open what a hit is.

```yaml
SearchAnswer:
  doc: What a search found.
  of: T
  fields:
    best: T | null
    others: { type: "T[]", maxItems: 50 }
    total: { type: integer, min: 0 }
```

- **`of: T`** says that `T` stands for a type that the contract does not name. It is a single capital letter,
  so nobody takes it for a real type.
- **`T` under `fields`** is written like any other type: `T`, `T[]` for a list, `T | null` when it may be null.

The code that uses the package says what `T` is. For a search that finds images it writes
`SearchAnswer<ImageDto>`, in Rust as well as in TypeScript.

## Who checks the part

The contract checks everything around the `T`. What is in it, only the code knows. Here the code expects texts:

| JSON | What happens |
|---|---|
| `{ "best": "beach", "others": ["sea"], "total": 2 }` | Accepted |
| `{ "best": null, "others": [], "total": 0 }` | Accepted |
| `{ "others": [], "total": 0 }` | Refused, `best` is missing |
| `{ "best": "beach", "others": [], "total": -1 }` | Refused, `total` is below 0 |
| `{ "best": 5, "others": [], "total": 1 }` | The contract accepts it, because it does not know that `best` is a text here |

The last one is up to the language:

- **Rust** refuses it, because the code reads a `SearchAnswer<String>`, and `5` is no `String`. See
  [Use a contract in Rust](use-in-rust.md#a-type-with-a-t).
- **TypeScript** accepts it, and says that it does not know what `best` is. The code has to check that part
  itself. See [Use a contract in TypeScript](use-in-typescript.md#a-type-with-a-t).

## What to know

- **Only code can use such a type.** No other type, operation or event of a contract can hold a
  `SearchAnswer`, because nothing would say what its `T` is. Does a contract need one for images? Then describe
  a type of its own, with `ImageDto` in place of `T`.
- **A limit on the `T` itself is refused**, such as `min`, because it may not be a number. A limit on the list
  is fine, such as `maxItems` above.
- **At least one field holds the `T`.** Otherwise there is nothing to choose.
- **It cannot have a `tag`**, so it is never [one of several types](one-of-several-types.md).

---

Back to [all pages](README.md)
