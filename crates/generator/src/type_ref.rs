use std::fmt;

use serde::Deserialize;

/// Written `T`, `T[]`, `T | null` or `T[] | null`.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(try_from = "String")]
pub struct TypeRef {
    pub name: String,
    pub list: bool,
    pub nullable: bool,
}

#[derive(Debug, thiserror::Error)]
#[error("`{0}` is not a type; write `T`, `T[]`, `T | null` or `T[] | null`")]
pub struct InvalidTypeRef(String);

impl TryFrom<String> for TypeRef {
    type Error = InvalidTypeRef;

    fn try_from(written: String) -> Result<Self, Self::Error> {
        let (rest, nullable) = match written.strip_suffix(" | null") {
            Some(rest) => (rest, true),
            None => (written.as_str(), false),
        };
        let (name, list) = match rest.strip_suffix("[]") {
            Some(name) => (name, true),
            None => (rest, false),
        };
        if name.is_empty() || !name.chars().all(|c| c.is_ascii_alphanumeric()) {
            return Err(InvalidTypeRef(written));
        }
        Ok(Self {
            name: name.to_owned(),
            list,
            nullable,
        })
    }
}

impl TypeRef {
    /// The text of `uuid | null` without the null.
    pub(crate) fn without_null(&self) -> String {
        let written = self.to_string();
        written.trim_end_matches(" | null").to_owned()
    }
}

impl fmt::Display for TypeRef {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let list = if self.list { "[]" } else { "" };
        let null = if self.nullable { " | null" } else { "" };
        write!(f, "{}{list}{null}", self.name)
    }
}
