# Write a contract

A contract describes the JSON of one topic. This page shows which files it has, and how to check it and
generate the packages. The [README](../README.md#use) has the smallest example, with one object.

## The files

```text
contracts/images/
  contract.yaml                 name, version and languages
  types/
    RenameImageRequest.yaml     one object, with the small types that only it uses
    ImageDto.yaml
    shared.yaml                 small types that several files use
  operations.yaml               the calls of the HTTP API
  events.yaml                   what the service announces
  errors.yaml                   the error codes it answers with
```

`Dto` stands for *data transfer object*. By habit it ends the name of what a service answers with:
`ImageDto` is an image as others see it.

Only `contract.yaml` is required. Add the others when you need them. A file with any other name is
refused, so a typing mistake such as `event.yaml` does not go unnoticed.

About `types/`:

- **One object for each file, named after it.** This is a habit, not a rule the program checks. It pays
  off in git: the list of changed files says which objects changed.
- **All files see each other.** `ImageDto.yaml` can use a type from `shared.yaml` without an import.
- **Folders are fine.** `types/commands/RenameImageRequest.yaml` works too. A folder only sorts the
  files, it is not part of a name.

## contract.yaml

```yaml
contract: images
version: "0.0.1"
languages: [rust, typescript]
```

| Key | What to write |
|---|---|
| `contract` | The name, in small letters with hyphens, such as `text-search`. The folder has the same name. |
| `version` | Three numbers, in quotes. Start with `"0.0.1"`. [Change a contract](change-a-contract.md) says when to raise it. |
| `languages` | Who gets a package: `[rust, typescript]`, only one of them, or `[]` for none. The JSON Schema is always written. |
| `doc` | Optional: one sentence about the contract. |
| `use` | Optional: [types that come from another contract](use-another-contract.md). |

## Check and generate

Run both commands in the folder of the repository.

```bash
cargo run -- contracts
```

checks every contract and lists what it holds. It writes nothing:

```text
images 0.0.1
  type RenameImageRequest: object
  type ImageName: string
```

Operations, events and errors are in the list too, once the contract has some.

```bash
cargo run -- contracts .
```

checks them too, then writes the files. The dot is the folder to write into, here the repository. If the
program prints nothing, all went well.

Three things about the files it writes:

- **Commit them together with the YAML.** A test fails when they are older than the contract. Commit
  `Cargo.lock` and `pnpm-lock.yaml` too if they changed.
- **Do not edit them.** The next run overwrites your change. Change the YAML instead. Only a folder
  `tests` inside a package is yours.
- **Delete them yourself** when you delete a contract or take a language away. The program only writes.

After a contract with `typescript` is added, run `pnpm install` once, so that pnpm knows the new package.

## When the program refuses a contract

It names the contract and the place, and usually what to write instead. The common ones:

| The error says | Do this |
|---|---|
| ``there is no type `ImageNme` `` | Correct the name. If the type is in another contract, [name it under `use`](use-another-contract.md). |
| ``unknown field `maxLenght`, expected one of ...`` | A key of the YAML is misspelled. Here it is `maxLength`. |
| `a contract has no file of this name` | Rename the file, or move it into `types/`. |
| ``another file already has a type `ImageName` `` | Keep one of the two. All files of a contract share their names. |
| ``unexpected end of input while parsing minor version number`` | Write the version with three numbers and in quotes: `"0.0.1"`. |
| ``write `fields`, `oneOf` and `schema` in a type with a name`` | [Give the inner object a name](describe-an-object.md#an-object-inside-an-object). |
| `` `imageId` and `image_id` are both `image_id` in Rust `` | Choose names that differ in more than capital letters, `-` and `_`. |
| `` the Rust package has a `Value` of its own `` | Give the type a longer name, such as `ImageValue`. |
| `` `too-large` is missing; without a rule it is `too-large: {}` `` | [Every value needs a row in `when`](rules-between-fields.md). |

---

Next: [Describe an object](describe-an-object.md)
