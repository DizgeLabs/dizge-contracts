//! The HTTP operations of a contract, as `operations.yaml` writes them.

use std::fmt;

use indexmap::IndexMap;
use serde::Deserialize;

use crate::type_ref::TypeRef;

/// The operations of one contract, in the order the file writes them.
pub type Operations = IndexMap<String, Operation>;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Operation {
    pub http: Http,
    pub query: Option<TypeRef>,
    pub body: Option<TypeRef>,
    pub returns: Returns,
    pub doc: Option<String>,
}

impl Operation {
    /// The `doc`, then the types that a caller sends and gets.
    pub(crate) fn summary(&self) -> String {
        let query = self.query.iter().map(|query| format!("`query: {query}`, "));
        let body = self.body.iter().map(|body| format!("`body: {body}`, "));
        let sent: String = query.chain(body).collect();
        let types = format!("{sent}`returns: {}`", self.returns);
        match &self.doc {
            Some(doc) => format!("{}\n\n{types}", doc.trim_end()),
            None => types,
        }
    }
}

/// Written `GET /images/{imageId}`.
#[derive(Debug, PartialEq, Eq, Deserialize)]
#[serde(try_from = "String")]
pub struct Http {
    pub method: Method,
    pub path: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Method {
    Get,
    Post,
    Put,
    Patch,
    Delete,
}

/// Written `T`, `list of T`, `page of T` or `cursor of T`.
#[derive(Debug, PartialEq, Eq, Deserialize)]
#[serde(try_from = "String")]
pub struct Returns {
    pub envelope: Envelope,
    pub name: String,
}

/// What the answer wraps around the type.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Envelope {
    Data,
    List,
    Page,
    Cursor,
}

#[derive(Debug, thiserror::Error)]
#[error("`{0}` is not a method and a path, such as `GET /images/{{imageId}}`")]
pub struct InvalidHttp(String);

#[derive(Debug, thiserror::Error)]
#[error("`{0}` is not an answer; write `T`, `list of T`, `page of T` or `cursor of T`")]
pub struct InvalidReturns(String);

impl TryFrom<String> for Http {
    type Error = InvalidHttp;

    fn try_from(written: String) -> Result<Self, Self::Error> {
        let (method, path) = match written.split_once(' ') {
            Some(("GET", path)) => (Method::Get, path),
            Some(("POST", path)) => (Method::Post, path),
            Some(("PUT", path)) => (Method::Put, path),
            Some(("PATCH", path)) => (Method::Patch, path),
            Some(("DELETE", path)) => (Method::Delete, path),
            _ => return Err(InvalidHttp(written)),
        };
        if !path.starts_with('/') || path.contains(' ') {
            return Err(InvalidHttp(written));
        }
        Ok(Self {
            method,
            path: path.to_owned(),
        })
    }
}

impl fmt::Display for Method {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Get => "GET",
            Self::Post => "POST",
            Self::Put => "PUT",
            Self::Patch => "PATCH",
            Self::Delete => "DELETE",
        })
    }
}

impl fmt::Display for Http {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} {}", self.method, self.path)
    }
}

impl TryFrom<String> for Returns {
    type Error = InvalidReturns;

    fn try_from(written: String) -> Result<Self, Self::Error> {
        let (envelope, name) = match written.split_once(" of ") {
            None => (Envelope::Data, written.as_str()),
            Some(("list", name)) => (Envelope::List, name),
            Some(("page", name)) => (Envelope::Page, name),
            Some(("cursor", name)) => (Envelope::Cursor, name),
            Some(_) => return Err(InvalidReturns(written)),
        };
        match TypeRef::try_from(name.to_owned()) {
            Ok(TypeRef {
                name,
                list: false,
                nullable: false,
            }) => Ok(Self { envelope, name }),
            _ => Err(InvalidReturns(written)),
        }
    }
}

impl fmt::Display for Returns {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let envelope = match self.envelope {
            Envelope::Data => "",
            Envelope::List => "list of ",
            Envelope::Page => "page of ",
            Envelope::Cursor => "cursor of ",
        };
        write!(f, "{envelope}{}", self.name)
    }
}
