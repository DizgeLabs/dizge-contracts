# Documentation

New here? The [README of the repository](../README.md) says what a contract is and makes a first one in
three steps. Then take the path that fits.

## You write a contract

Read these in order. Each builds on the one before, and all use the same example, an image service.

1. [Write a contract](write-a-contract.md): the files, and how to check and generate
2. [Describe an object](describe-an-object.md): fields, limits, lists and allowed values
3. [One of several types](one-of-several-types.md): JSON that is this or that
4. [Rules between fields](rules-between-fields.md): what one field says about the others
5. [Operations, events, errors and headers](operations-events-and-errors.md): what travels over HTTP and what
   is announced
6. [Change a contract](change-a-contract.md): the version, and which service goes first

Two more, for when you need them:

- [Use the types of another contract](use-another-contract.md)
- [A part that the code chooses](a-part-that-the-code-chooses.md): one type around many others

## You use a contract

You do not need to know the YAML. One page says how to use any contract in your language. It begins with how
to add the package and how to see what is in it:

- [Use a contract in Rust](use-in-rust.md)
- [Use a contract in TypeScript](use-in-typescript.md)

Each contract also has pages of its own. They say what it is for and show its JSON:

- [`lib`](contracts/lib/README.md): what all services have in common, such as the report of their health and the
  JSON around their answers

## You change the program

- [How it works](development/how-it-works.md)
- [Release a package](development/release-a-package.md)

## Look something up

| In a YAML file | It means | More |
|---|---|---|
| `fields` | The fields of an object | [Describe an object](describe-an-object.md) |
| `type` | The type of a field that also has limits | [Limits](describe-an-object.md#limits) |
| `note?:` | The field may be left out | [Absent and null](describe-an-object.md#absent-and-null) |
| `string \| null` | The value may be null | [Absent and null](describe-an-object.md#absent-and-null) |
| `ImageSize[]` | A list | [What a field can hold](describe-an-object.md#what-a-field-can-hold) |
| `integer`, `number`, `object`, `any` | A whole number; one with a fraction; any object; any JSON | [What a field can hold](describe-an-object.md#what-a-field-can-hold) |
| `uuid`, `timestamp` | An id; a moment in time | [What a field can hold](describe-an-object.md#what-a-field-can-hold) |
| `min`, `maxLength`, `unique`, `notBlank`, ... | A limit | [Limits](describe-an-object.md#limits) |
| `enum` | The allowed values | [Allowed values](describe-an-object.md#allowed-values) |
| `pattern`, `form`, `valid`, `invalid` | The form of a text, the same in words, and examples | [The form of a text](describe-an-object.md#the-form-of-a-text) |
| `doc` | A comment that ends up in the generated code | [Explain with `doc`](describe-an-object.md#explain-with-doc) |
| `open: true` | Unknown fields are welcome | [Objects with unknown fields](describe-an-object.md#objects-with-unknown-fields) |
| `schema` | A piece of plain JSON Schema | [When the YAML is not enough](describe-an-object.md#when-the-yaml-is-not-enough) |
| `oneOf`, `tag` | One of several types; the field that says which | [One of several types](one-of-several-types.md) |
| `of: T` | A type that only the code names | [A part that the code chooses](a-part-that-the-code-chooses.md) |
| `when`, `absent` | What the other fields hold, for each value of one field | [Rules between fields](rules-between-fields.md) |
| `atMostOne` | Only one of these fields may have a value | [At most one of several fields](rules-between-fields.md#at-most-one-of-several-fields) |
| `http`, `query`, `body`, `returns` | One call of the HTTP API | [Operations](operations-events-and-errors.md#operations) |
| `list of`, `page of`, `cursor of` | The answer holds several | [What an answer holds](operations-events-and-errors.md#what-an-answer-holds) |
| `data`, `subject` | What an event carries; what it is about | [Events](operations-events-and-errors.md#events) |
| `404:` in `errors.yaml` | The error codes with this HTTP status | [Errors](operations-events-and-errors.md#errors) |
| `x-images-left:` in `headers.yaml` | An HTTP header | [Headers](operations-events-and-errors.md#headers) |
| `version`, `languages`, `publish` | The version of the contract; who gets a package; whether it may be released | [contract.yaml](write-a-contract.md#contractyaml) |
| `use` | Types that come from another contract | [Use the types of another contract](use-another-contract.md) |

Is it an error message of the program? The common ones are in
[When the program refuses a contract](write-a-contract.md#when-the-program-refuses-a-contract).
