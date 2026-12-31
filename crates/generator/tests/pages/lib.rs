//! The Rust examples of the pages, as doc tests.

#[cfg(doctest)]
mod pages {
    #[doc = include_str!("../../../../README.md")]
    struct Readme;
    #[doc = include_str!("../../../../docs/use-in-rust.md")]
    struct UseInRust;
}
