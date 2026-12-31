<!-- Generated from contracts/lib. Do not edit. -->

# dizge-contracts-lib

The JSON that all services of dizge have in common, such as the report of their health.

The package has the Rust types of this JSON. They are generated from
[dizge-contracts](https://github.com/DizgeLabs/dizge-contracts), where the JSON is described once, in YAML.
JSON that does not follow it is refused the moment it is read, and the error says where and why.

- [What is in it](https://github.com/DizgeLabs/dizge-contracts/blob/main/docs/contracts/lib/README.md),
  with examples of the JSON
- [How to use it](https://github.com/DizgeLabs/dizge-contracts/blob/main/docs/use-in-rust.md): read, write, and
  what the errors mean
- [What changed](https://github.com/DizgeLabs/dizge-contracts/releases?q=dizge-contracts-lib) in each version

dizge is in development. Every new version may change the types, so Cargo does not move you to the next one by
itself.
