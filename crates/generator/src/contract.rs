//! One contract, as the files of its folder write it.

use std::collections::{BTreeSet, HashSet};
use std::fmt;

use indexmap::IndexMap;
use semver::Version;
use serde::Deserialize;

use crate::definition::{Choices, Definition, Definitions, Fields};
use crate::operation::Operations;
use crate::type_ref::TypeRef;

/// Every contract, by its name.
pub type Contracts = IndexMap<String, Contract>;

/// `contract.yaml` writes the fields above `types`, the other files write the rest.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Contract {
    #[serde(rename = "contract")]
    pub name: String,
    pub version: Version,
    pub doc: Option<String>,

    /// Each of them gets a package.
    pub languages: BTreeSet<Language>,

    /// Whether the Rust package may go to crates.io.
    #[serde(default = "yes")]
    pub publish: bool,

    /// The types it takes from each other contract.
    #[serde(default, rename = "use")]
    pub uses: IndexMap<String, Vec<String>>,

    #[serde(skip)]
    pub types: Definitions,
    #[serde(skip)]
    pub operations: Operations,
    #[serde(skip)]
    pub events: Events,
    #[serde(skip)]
    pub errors: Errors,
    #[serde(skip)]
    pub headers: Headers,
}

fn yes() -> bool {
    true
}

impl Contract {
    /// The contract that `use` takes the type `name` from.
    pub(crate) fn owner_of(&self, name: &str) -> Option<&str> {
        let mut uses = self.uses.iter();
        let (owner, _) = uses.find(|(_, names)| names.iter().any(|used| used == name))?;
        Some(owner)
    }

    /// Whether `name` is the letter of an `of`, such as `T`.
    pub(crate) fn is_parameter(&self, name: &str) -> bool {
        let mut types = self.types.values();
        types.any(|definition| definition.of.as_deref() == Some(name))
    }

    /// What code writes after the name of the type: `<T>`, or nothing without an `of`.
    pub(crate) fn parameter(&self, name: &str) -> String {
        let of = self.types.get(name).and_then(|it| it.of.as_ref());
        of.map_or_else(String::new, |of| format!("<{of}>"))
    }

    /// The objects that `oneOf` leads to. A union in it stands for its own objects.
    pub(crate) fn objects_of<'a>(&'a self, one_of: &'a [String]) -> Vec<(&'a str, &'a Definition)> {
        let mut objects = Vec::new();
        let mut seen = HashSet::new();
        let mut next: Vec<_> = one_of.iter().rev().collect();
        while let Some(name) = next.pop() {
            let Some(definition) = self.types.get(name) else {
                continue;
            };
            if definition.fields.is_some() {
                objects.push((name.as_str(), definition));
            } else if let Some(one_of) = &definition.one_of
                && seen.insert(name)
            {
                next.extend(one_of.iter().rev());
            }
        }
        objects
    }
}

/// A language that the generator writes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Language {
    Rust,
    TypeScript,
}

impl fmt::Display for Language {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::Rust => "rust",
            Self::TypeScript => "typescript",
        })
    }
}

/// The events of one contract, by the `type` of the event.
pub type Events = IndexMap<String, Event>;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Event {
    /// The name of the type that `fields` describes. Without `fields` it is one of `types`.
    pub data: String,
    /// The field whose value is the subject of the event. Null when the data does not have it.
    #[serde(deserialize_with = "Option::deserialize")]
    pub subject: Option<String>,
    pub doc: Option<String>,
    pub fields: Option<Fields>,
}

/// The error codes of one contract, by HTTP status.
pub type Errors = IndexMap<u16, Choices>;

/// The HTTP headers of one contract, by their name.
pub type Headers = IndexMap<String, Header>;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Header {
    /// Only a comment in the code. A package has the name of a header, and does not read its value.
    #[serde(rename = "type")]
    pub type_ref: TypeRef,
    pub doc: Option<String>,
}

impl Header {
    /// The `doc`, then what the header holds.
    pub(crate) fn summary(&self) -> String {
        let held = format!("`type: {}`", self.type_ref);
        match &self.doc {
            Some(doc) => format!("{}\n\n{held}", doc.trim_end()),
            None => held,
        }
    }
}
