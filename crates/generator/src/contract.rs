//! One contract, as the files of its folder write it.

use std::collections::BTreeSet;
use std::fmt;

use indexmap::IndexMap;
use semver::Version;
use serde::Deserialize;

use crate::definition::{Choices, Definition, Definitions, FieldName};
use crate::operation::Operations;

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
}

impl Contract {
    /// The contract that `use` takes the type `name` from.
    pub(crate) fn owner_of(&self, name: &str) -> Option<&str> {
        let mut uses = self.uses.iter();
        let (owner, _) = uses.find(|(_, names)| names.iter().any(|used| used == name))?;
        Some(owner)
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
    /// The name of the type that `fields` describes.
    pub data: String,
    /// The field whose value is the subject of the event.
    pub subject: String,
    pub doc: Option<String>,
    pub fields: IndexMap<FieldName, Definition>,
}

/// The error codes of one contract, by HTTP status.
pub type Errors = IndexMap<u16, Choices>;
