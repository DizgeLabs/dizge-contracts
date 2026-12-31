//! Generated from contracts/sample-text-search. Do not edit.

#![allow(clippy::all, clippy::pedantic, rustdoc::all)]

mod read;

pub use read::schemas;

#[derive(Debug, Clone, PartialEq, serde::Serialize)]
pub struct SearchRequest {
    pub text: SearchText,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub order: Option<SearchOrder>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum SearchOrder {
    #[serde(rename = "newest")]
    Newest,
    #[serde(rename = "oldest")]
    Oldest,
}

pub type SearchText = String;
