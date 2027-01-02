# Operations, events, errors and headers

So far a contract only has types. This page says where they travel: which calls the HTTP API of the
service has, what it announces, with which codes it refuses, and what is written in the headers of a request
or an answer. Each has a file of its own, next to `contract.yaml`. All four are optional.

## Operations

An operation is one call of the HTTP API. `operations.yaml` gives each a name:

```yaml
listImages:
  http: GET /images
  query: ListImagesQuery
  returns: page of ImageDto

createImage:
  http: POST /images
  body: CreateImageRequest
  returns: ImageDto

getImage:
  http: GET /images/{imageId}
  returns: ImageDto
```

| Key | What to write |
|---|---|
| `http` | Required: the method and the path. A part in `{ }` is filled in by the caller. What it looks like, such as a UUID, cannot be said yet. |
| `query` | Optional: a type with `fields`, one for each value after the `?` of the address: `/images?status=queued&page=2` |
| `body` | Optional: the type of the JSON that is sent |
| `returns` | Required: [what the answer holds](#what-an-answer-holds). An empty answer or a file [cannot be described yet](development/how-it-works.md#what-a-contract-cannot-say-yet). |
| `doc` | Optional: an explanation |

Write the name like `listImages`, starting with a small letter. It becomes a name in the code.

### What an answer holds

| You write | The answer holds |
|---|---|
| `ImageDto` | One image |
| `list of ImageDto` | All images |
| `page of ImageDto` | Some of them, as a page with a number |
| `cursor of ImageDto` | Some of them, and a text, the cursor, to ask for the ones that follow |

**The words around `ImageDto` are only a note for people.** The generated code has them in a comment, and the
package checks an `ImageDto`, not the JSON around it, such as where the number of the page is.

For one value and for a page, that JSON is the same in all services. The contract `lib` describes it:
[Requests and answers over HTTP](contracts/lib/http.md). For `list of` and `cursor of`, the two sides agree on it
themselves until it is described too (*planned*).

## Events

An event is a message that says something has happened. Other services listen to it. `events.yaml` names
each one, by habit in three parts: the topic, the thing, and what happened to it.

```yaml
images.image.resized:
  doc: Every size is ready.
  data: ImageResizedData
  subject: imageId
  fields:
    imageId: uuid
    sizes: ImageSize[]
```

| Key | What to write |
|---|---|
| `data` | A name for the type of what the event carries. Each event has its own. |
| `fields` | The fields of that type, written as in [Describe an object](describe-an-object.md). |
| `subject` | The field that says what the event is about, here the id of the image. It holds a text and is always there. |
| `doc` | Optional: an explanation |

- **The type is already in `types/`?** Leave `fields` out, and `data` names that type.
- **No field says what the event is about?** Write `subject: null`. The key itself is required, so nobody
  forgets to think about it.

Only the data is described. The message around it, which carries the name of the event, is not part of a
contract yet (*planned*).

## Errors

When a service refuses a request, it answers with an HTTP status and a code. The status is for machines
in general, the code says exactly what was wrong. `errors.yaml` lists the codes under their status:

```yaml
404:
  IMAGE_NOT_FOUND: No image has this id.
  FOLDER_NOT_FOUND:

409: [IMAGE_NAME_TAKEN]
```

As with [allowed values](describe-an-object.md#allowed-values), a list is enough when no code needs an
explanation.

**This list may be incomplete**, unlike an `enum`. A service may answer with a code that is not in it, so a
caller always needs an answer to "some other error".

The JSON that carries the code is the same for all services, so it is described once:
[An error](contracts/lib/http.md#an-error).

## Headers

A header is a line that travels with an HTTP request or answer, outside of the JSON: a name and a value, such as
`x-images-left: 12`. Most headers belong to HTTP itself, such as `content-type`, and need no contract.
`headers.yaml` lists those that the two sides agree on themselves:

```yaml
idempotency-key:
  doc: The same for every try of one request, so that the service carries it out only once.
  type: uuid

x-images-left:
  type: integer
```

| Key | What to write |
|---|---|
| `type` | Required: what the value is. A text, a number, or `true` and `false`, also as a type with a name, such as an `enum`. |
| `doc` | Optional: an explanation. Say who sends the header, and what it means when it is not there. |

- **Write the name in small letters**, with digits and hyphens. HTTP does not care about capital letters, but some
  libraries do.
- **The package has only the name.** The `type` is a comment in the generated code. Whoever reads the header checks
  the value.

---

Next: [Change a contract](change-a-contract.md)
