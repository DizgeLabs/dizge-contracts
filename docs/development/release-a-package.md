# Release a package

This page is for people who maintain the contracts. A released package is on
[crates.io](https://crates.io), so a service takes it like any other crate. Each contract is released on its
own, with a **git tag** that names the contract and its version, such as `lib-v0.0.2`. The TypeScript packages
are not released yet.

## Before

**A released version cannot be changed or deleted.** So look at these first:

- The version in `contract.yaml` is [new](../change-a-contract.md#raise-the-version), and the files are
  [generated again](../write-a-contract.md#check-and-generate).
- Everything is committed and pushed to `main`.
- Every `doc` and the pages of the contract may be read by anyone.
- The contracts that [this one uses](../use-another-contract.md) are released already, in the version that they
  have here.
- [`dizge-contract-types`](#the-types-that-all-packages-share) is released too, in the version that it has here.
- The [changelog](#the-changelog) says what the people who use the package need to know.

Is it the first version of the package? Then [release it by hand](#the-first-version) before you push its tag.

## Release

Put the tag on the commit and push it:

```bash
git tag lib-v0.0.2
git push origin lib-v0.0.2
```

GitHub then runs every Rust test, releases the package, and shows the version with its changelog under
[Releases](https://github.com/DizgeLabs/dizge-contracts/releases). You can watch it under
[Actions](https://github.com/DizgeLabs/dizge-contracts/actions). It releases nothing when

- a test fails,
- the commit is not on `main`,
- the version in the tag is not the one in `contract.yaml`, or
- the contract has no Rust package, or keeps it [off crates.io](#keep-a-package-off-cratesio).

Then delete the tag with `git push --delete origin lib-v0.0.2` and `git tag --delete lib-v0.0.2`, correct the
mistake, and tag again. Push at most three tags at once, because GitHub ignores more.

## The changelog

Nobody writes it by hand. It is made of the messages of the commits that changed the folder of the contract,
here `contracts/lib`, since the last tag of this contract. To see it before you release:

```bash
.github/changelog.sh lib
```

A commit that begins with `feat:` is under "New", one with `fix:` under "Fixed" and one with `docs:` under
"Documentation". So a commit that changes a contract

- changes only this contract, and not the program or the generated code with it, and
- says what is different for those who use the package.

After the release, you can still correct the text on GitHub.

## The first version

crates.io lets GitHub release a package only when the package is there already. So the first version is
released from your computer. You need an account on crates.io, and `cargo login` once.

1. Try it. This builds the package from exactly the files that would be uploaded, and uploads nothing:

   ```bash
   cargo publish --dry-run --package dizge-contracts-lib
   ```

2. Release it:

   ```bash
   cargo publish --package dizge-contracts-lib
   ```

3. On crates.io, open the settings of the package and add a trusted publisher for GitHub: the owner
   `DizgeLabs`, the repository `dizge-contracts` and the workflow `release.yml`. Leave the environment empty.
   No password is stored anywhere.
4. Push the tag as [above](#release), here `lib-v0.0.1`. GitHub sees that the version is there already, so it
   only runs the tests and adds the changelog.

## The types that all packages share

A package with error codes or operations needs `dizge-contract-types`. This package has no contract. It is
written by hand in `crates/contract-types`, so it has no tag and no changelog either. Release it from your
computer, as in steps 1 and 2 of [the first version](#the-first-version):

```bash
cargo publish --dry-run --package dizge-contract-types
cargo publish --package dizge-contract-types
```

**Change it only when there is no other way.** Cargo treats `0.0.1` and `0.0.2` as two separate packages, so an
`ErrorCode` of one does not fit where the other is expected. A new version therefore means more work:

1. Raise it in `crates/contract-types/Cargo.toml` and in the `Cargo.toml` of the repository.
2. Release it.
3. Raise the version of every contract with error codes or operations, and release their packages.

## When something was wrong

Correct it and release the next version. `cargo yank --version 0.0.1 dizge-contracts-lib` keeps others from
starting with the wrong one. Whoever has it already can still build.

## Keep a package off crates.io

Write `publish: false` in its `contract.yaml`. The [sample of the tests](how-it-works.md#tests) does that.

---

Back to [all pages](../README.md)
