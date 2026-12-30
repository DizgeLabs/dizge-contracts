//! The types of a contract, as its YAML files write them.

use std::fmt;

use indexmap::IndexMap;
use serde::Deserialize;

/// The types of one file, in the order it writes them.
pub type Definitions = IndexMap<String, Definition>;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Definition {
    pub doc: Option<String>,
    pub fields: IndexMap<FieldName, Field>,
}

/// Written `size`, or `size?` for a field that may be absent.
#[derive(Debug, PartialEq, Eq, Hash, Deserialize)]
#[serde(from = "String")]
pub struct FieldName {
    pub name: String,
    pub optional: bool,
}

impl From<String> for FieldName {
    fn from(written: String) -> Self {
        match written.strip_suffix('?') {
            Some(name) => Self {
                name: name.to_owned(),
                optional: true,
            },
            None => Self {
                name: written,
                optional: false,
            },
        }
    }
}

impl fmt::Display for FieldName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mark = if self.optional { "?" } else { "" };
        write!(f, "{}{mark}", self.name)
    }
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Field {
    #[serde(rename = "type")]
    pub type_name: String,
    pub doc: Option<String>,
    pub min: Option<i64>,
    pub max: Option<i64>,
}

/// Says the file, the line and what is wrong there.
#[derive(Debug, thiserror::Error)]
#[error("{0}")]
pub struct InvalidYaml(String);

/// `file` is only the name an error shows.
pub fn definitions_of(file: &str, yaml: &str) -> Result<Definitions, InvalidYaml> {
    serde_saphyr::from_str(yaml).map_err(|error| {
        let options = serde_saphyr::render_options! { source_name: Some(file) };
        InvalidYaml(error.render_with_options(options))
    })
}
