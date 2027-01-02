# Write a contract

A contract describes the JSON of one service or library. This page shows which files it has, and how to
check it and generate the packages. The [README](../README.md#use) has the smallest example, with one
object.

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
  headers.yaml                  the HTTP headers that the two sides agree on
```

`Dto` stands for *data transfer object*. By habit it ends the name of what a service answers with:
`ImageDto` is an image as others see it.

Only `contract.yaml` is required. Add the others when you need them. A file with any other name is
refused, so a typing mistake such as `event.yaml` does not go unnoticed.

The contract belongs to the one who decides what the JSON looks like, most often the service that answers.
Whoever calls the service uses the same contract and does not write one.

About `types/`:

- **One object for each file, named after it.** This is a habit, not a rule the program checks. It pays
  off in git: the list of changed files says which objects changed.
- **All files see each other.** `ImageDto.yaml` can use a type from `shared.yaml` without an import.
- **Folders are fine.** `types/commands/RenameImageRequest.yaml` works too. A folder only sorts the
  files, it is not part of a name.

## Parts

When a contract grows, give each topic a folder of its own. Such a part has the same files as the contract,
except `contract.yaml`:

```text
contracts/images/
  contract.yaml
  types/
    ImageDto.yaml
  operations.yaml
  folders/                      a part: everything about the folders of images
    types/
      Folder.yaml
    operations.yaml
    errors.yaml
```

A part only sorts the files. All parts are in one package with one version, and they share their names. So
there is only one type `Folder` in the whole contract, and every part can use it.

## contract.yaml

```yaml
contract: images
version: "0.0.1"
languages: [rust, typescript]
```

| Key | What to write |
|---|---|
| `contract` | The name of the service or library, in small letters with hyphens, such as `text-search`. The folder has the same name. |
| `version` | Three numbers, in quotes. Start with `"0.0.1"`. [Change a contract](change-a-contract.md) says when to raise it. |
| `languages` | Who gets a package: `[rust, typescript]`, only one of them, or `[]` for none. The JSON Schema is always written. |
| `doc` | Optional: one sentence about the contract. It is also what crates.io shows about the package. |
| `publish` | Optional: `false` keeps the Rust package off crates.io. Without it, the package [may be released](development/release-a-package.md). |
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

Operations, events, errors and headers are in the list too, once the contract has some.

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

## Write its pages

The YAML says what each field is. It does not say what the JSON is for, or how two fields belong together.
So each contract has pages for those who use it, in `docs/contracts/<name>/`:

- `README.md` says what the contract is for, who uses it, and which [parts](#parts) it has. The table in the
  [README of the repository](../README.md#contracts) and the list of [all pages](README.md) link to it.
- Each part has a page named after it, such as `folders.md`, and `README.md` links to it. The page shows the
  JSON of a real case, and explains what a reader could get wrong.

[The pages of `lib`](contracts/lib/README.md) show what this looks like. When you change a contract, look at
its pages too. A test fails when a page or a link to it is missing, but it cannot tell whether the text is
still true.

## When the program refuses a contract

It names the contract and the place, and usually what to write instead. The common ones:

| The error says | Do this |
|---|---|
| ``there is no type `ImageNme` `` | Correct the name. If the type is in another contract, [name it under `use`](use-another-contract.md). |
| ``unknown field `maxLenght`, expected one of ...`` | A key of the YAML is misspelled. Here it is `maxLength`. |
| `a contract has no file of this name` | Rename the file, or move it into `types/`. |
| `` `SearchAnswer` has an `of`, so only code can use it `` | [Describe a type of its own](a-part-that-the-code-chooses.md#what-to-know), with the real type in place of `T`. |
| ``another file already has a type `ImageName` `` | Keep one of the two. All files of a contract share their names. |
| ``unexpected end of input while parsing minor version number`` | Write the version with three numbers and in quotes: `"0.0.1"`. |
| ``write `fields`, `oneOf` and `schema` in a type with a name`` | [Give the inner object a name](describe-an-object.md#an-object-inside-an-object). |
| `` `imageId` and `image_id` are both `image_id` in Rust `` | Choose names that differ in more than capital letters, `-` and `_`. |
| `` the Rust package has a `Value` of its own `` | Give the type a longer name, such as `ImageValue`. |
| `` `too-large` is missing; without a rule it is `too-large: {}` `` | [Every value needs a row in `when`](rules-between-fields.md). |

---

Next: [Describe an object](describe-an-object.md)
