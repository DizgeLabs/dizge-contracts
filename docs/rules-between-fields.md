# Rules between fields

Sometimes one field decides what the others hold: a job that is done has an end, a job that waits has
none. This page writes such rules down. It builds on [Describe an object](describe-an-object.md).

```yaml
ResizeJob:
  fields:
    status: { enum: [queued, done, failed] }
    finishedAt: timestamp | null
    error: string | null
  when:
    status:
      queued: { finishedAt: null, error: null }
      done: { finishedAt: timestamp, error: null }
      failed: { finishedAt: timestamp, error: string }
```

Read `when` as a table, one row for each value: *when `status` is `queued`, `finishedAt` is null and
`error` is null.*

| JSON | Read as `ResizeJob` |
|---|---|
| `{ "status": "queued", "finishedAt": null, "error": null }` | Accepted |
| `{ "status": "done", "finishedAt": null, "error": null }` | Refused, `finishedAt` has to be a timestamp |

- **Every value has a row.** Write `queued: {}` for a value without a rule. When somebody adds a value to
  the `enum` later, the program asks for its row, so nobody forgets it.
- **Values with the same rule share a row:** `queued, paused: { finishedAt: null }`.
- **A field that a row does not name** stays as `fields` describes it.

## What a rule can say

A rule only makes a field narrower. `finishedAt` has to be `timestamp | null` under `fields` before a
rule can choose one of the two.

| You write | The field | Under `fields` it is, for example |
|---|---|---|
| `finishedAt: null` | Is there, and is null | `finishedAt: timestamp \| null` |
| `finishedAt: timestamp` | Is there, and is not null | `finishedAt: timestamp \| null` |
| `error: ImageError` | The same, with a type that you named | `error: ImageError \| null` |
| `media: Photo` | Is this one of [several types](one-of-several-types.md) | `media: Media` |
| `position: integer` | Is there | `position?: integer` |
| `position: absent` | Is not there at all | `position?: integer` |

So a field with a `?` is no longer optional once a row names it: it is there, or it is `absent`.
[Absent and null](describe-an-object.md#absent-and-null) says how the two differ.

## When the deciding field can be null

Then `null` gets a row too. An `enum` has a row for each value and one for `null`. Any other field has two
rows, one for its type and one for `null`. Here an image in a folder always has a position, and an image
without a folder never has one:

```yaml
ImagePlace:
  fields:
    folderId: uuid | null
    position?: integer
  when:
    folderId:
      uuid: { position: integer }
      null: { position: absent }
```

## At most one of several fields

A list can be continued after a cursor, from a page, or before a moment, but not all at once:

```yaml
ListImagesQuery:
  fields:
    status?: ImageStatus
    cursor?: string
    page?: { type: integer, min: 1 }
    before?: timestamp | null
  atMostOne: [cursor, page, before]
```

`{ "cursor": "abc", "page": 2 }` is refused. `{ "cursor": "abc", "before": null }` is accepted, because a
null is no value. So is `{}`: at most one also means none.

In Rust, the error names both fields: ``only one of `cursor` and `page` may have a value``. In TypeScript it is not
easy to read yet: `/: must NOT be valid`.

## The rules are not in the generated types

Rust and TypeScript only know that `finishedAt` can be null. That a job which is done has an end is
checked when the JSON is read. Someone who writes such a job without an end notices nothing, the one who
reads it gets the error.

---

Next: [Operations, events, errors and headers](operations-events-and-errors.md)
