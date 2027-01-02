//! Reads the contracts of dizge.

mod base;
mod check;
mod contract;
mod definition;
mod folder;
mod operation;
mod rust;
mod schema;
mod type_ref;
mod typescript;
mod yaml;

pub use check::problems_of;
pub use contract::{Contract, Contracts, Errors, Event, Events, Header, Headers, Language};
pub use definition::{
    Choices, Definition, Definitions, FieldName, Fields, Held, InvalidTag, Tag, Values, When,
};
pub use folder::{InvalidFolder, read_contracts};
pub use operation::{
    Envelope, Http, InvalidHttp, InvalidReturns, Method, Operation, Operations, Returns,
};
pub use type_ref::{InvalidTypeRef, TypeRef};
pub use yaml::{InvalidYaml, from_yaml};
