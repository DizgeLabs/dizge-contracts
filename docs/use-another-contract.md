# Use the types of another contract

The image service lets callers search for images, and the contract `text-search` already describes what a
search looks like. This page uses that type instead of writing it a second time.

Name the contract and its types under `use` in `contract.yaml`:

```yaml
use:
  text-search: [SearchRequest, SearchText]
```

From then on they work like types of your own contract, except in a [`oneOf`](one-of-several-types.md):

```yaml
SearchImagesRequest:
  fields:
    search: SearchRequest
    without?: SearchText[]
```

List only the types that you write yourself. What a `SearchRequest` consists of comes along.

What to know:

- **Nothing is copied.** The package of `images` depends on the package of `text-search`, so a
  `SearchRequest` is the same type in both.
- **The other contract needs the same `languages`**, or more. A Rust package cannot depend on one that
  does not exist.
- **Two contracts cannot use each other**, also not through a third one. Move the types they share into a
  contract of their own.
- **Names have to differ.** You cannot use a type `SearchRequest` and describe one with that name, or take
  two types of one name from two contracts.
- **A new version of `text-search` means a new version of `images`.**
  [Change a contract](change-a-contract.md#raise-the-version) says why.

---

Back to [all pages](README.md)
