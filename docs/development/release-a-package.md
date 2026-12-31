# Release a package

This page is for people who maintain the contracts. A released package is on
[crates.io](https://crates.io), so a service takes it like any other crate. Each contract is released on its
own, and by hand. The TypeScript packages are not released yet.

You need an account on crates.io that owns the package, and `cargo login` once.

## Before

**A released version cannot be changed or deleted.** So look at these first:

- The version in `contract.yaml` is [new](../change-a-contract.md#raise-the-version), and the files are
  [generated again](../write-a-contract.md#check-and-generate).
- Everything is tested, committed and on `main`.
- Every `doc` and the pages of the contract may be read by anyone.
- The contracts that [this one uses](../use-another-contract.md) are released already, in the version that they
  have here.

## Release

```bash
cargo publish --dry-run --package dizge-contracts-lib
```

builds the package from exactly the files that would be uploaded, and uploads nothing. If that works:

```bash
cargo publish --package dizge-contracts-lib
```

## When something was wrong

Correct it and release the next version. `cargo yank --version 0.0.1 dizge-contracts-lib` keeps others from
starting with the wrong one. Whoever has it already can still build.

## Keep a package off crates.io

Write `publish: false` in its `contract.yaml`. The [sample of the tests](how-it-works.md#tests) does that.

---

Back to [all pages](../README.md)
