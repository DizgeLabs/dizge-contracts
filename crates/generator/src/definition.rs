//! The types of a contract, as its YAML files write them.

use std::fmt;

use indexmap::IndexMap;
use serde::de::value::{MapAccessDeserializer, StrDeserializer};
use serde::de::{Error, MapAccess, SeqAccess, Visitor};
use serde::{Deserialize, Deserializer};

use crate::type_ref::{InvalidTypeRef, TypeRef};

/// The types of one file, in the order it writes them.
pub type Definitions = IndexMap<String, Definition>;

/// The fields of an object.
pub type Fields = IndexMap<FieldName, Definition>;

/// For each value of one field, what the other fields hold.
pub type When = IndexMap<String, IndexMap<Values, IndexMap<String, Held>>>;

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
    /// What the pattern asks for, in words.
    pub form: Option<String>,
    pub valid: Vec<String>,
    pub invalid: Vec<String>,
    pub not_blank: bool,
    pub min: Option<i64>,
    pub max: Option<i64>,
    pub min_length: Option<u32>,
    pub max_length: Option<u32>,
    pub min_items: Option<u32>,
    pub max_items: Option<u32>,
    pub unique: bool,

    #[serde(rename = "enum")]
    pub choices: Option<Choices>,

    /// The names of the types that a union is one of.
    pub one_of: Option<Vec<String>>,

    pub tag: Option<Tag>,
    /// The letter that stands for a type that the code chooses, such as `T`.
    pub of: Option<String>,
    pub fields: Option<Fields>,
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

/// Written `min, max` when one rule holds for several values. A null is the text `null`.
#[derive(Debug, PartialEq, Eq, Hash, Deserialize)]
#[serde(from = "Option<String>")]
pub struct Values(pub Vec<String>);

impl From<Option<String>> for Values {
    fn from(written: Option<String>) -> Self {
        let written = written.unwrap_or_else(|| "null".to_owned());
        Self(written.split(", ").map(str::to_owned).collect())
    }
}

/// What a rule of `when` lets a field hold: `null`, `absent` or a type.
#[derive(Debug, PartialEq, Eq, Deserialize)]
#[serde(try_from = "Option<String>")]
pub enum Held {
    Null,
    Absent,
    Type(TypeRef),
}

impl TryFrom<Option<String>> for Held {
    type Error = InvalidTypeRef;

    fn try_from(written: Option<String>) -> Result<Self, Self::Error> {
        match written {
            None => Ok(Self::Null),
            Some(written) if written == "absent" => Ok(Self::Absent),
            Some(written) => TypeRef::try_from(written).map(Self::Type),
        }
    }
}

/// The field that says which object this is. Written `{ type: photo }`.
#[derive(Debug, PartialEq, Eq, Hash, Deserialize)]
#[serde(try_from = "IndexMap<String, String>")]
pub struct Tag {
    pub field: String,
    pub value: String,
}

#[derive(Debug, thiserror::Error)]
#[error("`tag` is one field and its value, such as `{{ type: photo }}`")]
pub struct InvalidTag;

impl TryFrom<IndexMap<String, String>> for Tag {
    type Error = InvalidTag;

    fn try_from(written: IndexMap<String, String>) -> Result<Self, Self::Error> {
        let mut fields = written.into_iter();
        match (fields.next(), fields.next()) {
            (Some((field, value)), None) => Ok(Self { field, value }),
            _ => Err(InvalidTag),
        }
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
