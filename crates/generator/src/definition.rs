//! The types of a contract, as its YAML files write them.

use std::fmt;

use indexmap::IndexMap;
use serde::de::value::{MapAccessDeserializer, StrDeserializer};
use serde::de::{Error, MapAccess, SeqAccess, Visitor};
use serde::{Deserialize, Deserializer};

use crate::type_ref::TypeRef;

/// The types of one file, in the order it writes them.
pub type Definitions = IndexMap<String, Definition>;

/// For each value of one field, what the other fields hold. `None` is null.
pub type When = IndexMap<String, IndexMap<Values, IndexMap<String, Option<TypeRef>>>>;

/// A type or a field. `color: Color` is short for `color: { type: Color }`.
#[derive(Debug, Default, Deserialize)]
#[serde(
    remote = "Self",
    default,
    deny_unknown_fields,
    rename_all = "camelCase"
)]
pub struct Definition {
    pub doc: Option<String>,

    #[serde(rename = "type")]
    pub type_ref: Option<TypeRef>,
    pub pattern: Option<String>,
    pub valid: Vec<String>,
    pub invalid: Vec<String>,
    pub not_blank: bool,
    pub min: Option<i64>,
    pub max: Option<i64>,
    pub min_length: Option<u32>,
    pub max_length: Option<u32>,
    pub min_items: Option<u32>,
    pub max_items: Option<u32>,

    #[serde(rename = "enum")]
    pub choices: Option<Choices>,

    pub fields: Option<IndexMap<FieldName, Definition>>,
    pub when: When,
    pub at_most_one: Vec<String>,
    pub open: bool,

    pub schema: Option<serde_json::Value>,
}

impl<'de> Deserialize<'de> for Definition {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserializer.deserialize_any(ShortOrLong)
    }
}

struct ShortOrLong;

impl<'de> Visitor<'de> for ShortOrLong {
    type Value = Definition;

    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("the name of a type, or a map such as { type: string }")
    }

    fn visit_str<E: Error>(self, short: &str) -> Result<Definition, E> {
        Ok(Definition {
            type_ref: Some(TypeRef::deserialize(StrDeserializer::new(short))?),
            ..Definition::default()
        })
    }

    fn visit_map<A: MapAccess<'de>>(self, long: A) -> Result<Definition, A::Error> {
        Definition::deserialize(MapAccessDeserializer::new(long))
    }
}

/// The values of an enum, each with its doc.
#[derive(Debug, PartialEq, Eq)]
pub struct Choices(pub IndexMap<String, Option<String>>);

impl<'de> Deserialize<'de> for Choices {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserializer.deserialize_any(ListOrMap)
    }
}

struct ListOrMap;

/// Written `min, max` when one rule holds for several values.
#[derive(Debug, PartialEq, Eq, Hash, Deserialize)]
#[serde(from = "String")]
pub struct Values(pub Vec<String>);

impl From<String> for Values {
    fn from(written: String) -> Self {
        Self(written.split(", ").map(str::to_owned).collect())
    }
}

impl<'de> Visitor<'de> for ListOrMap {
    type Value = Choices;

    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("a list of values, or a map from each value to its doc")
    }

    fn visit_seq<A: SeqAccess<'de>>(self, mut list: A) -> Result<Choices, A::Error> {
        let mut choices = IndexMap::new();
        while let Some(value) = list.next_element::<String>()? {
            if choices.contains_key(&value) {
                return Err(A::Error::custom(format!("`{value}` is written twice")));
            }
            choices.insert(value, None);
        }
        Ok(Choices(choices))
    }

    fn visit_map<A: MapAccess<'de>>(self, map: A) -> Result<Choices, A::Error> {
        IndexMap::deserialize(MapAccessDeserializer::new(map)).map(Choices)
    }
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
