//! The parts of `lib.rs` that come from the files next to `types`, such as `operations.yaml`.

use super::{block, constant, constant_name, docs, field_name};
use crate::contract::{Contract, Event};
use crate::definition::Choices;
use crate::operation::Http;

impl Contract {
    pub(super) fn rust_operations(&self) -> Vec<String> {
        let mut constants = Vec::new();
        for (name, operation) in &self.operations {
            let Http { method, path } = &operation.http;
            let name = constant_name(name);
            let start = format!("pub const {name}: Operation = Operation");
            let fields = [format!("method: \"{method}\","), format!("path: {path:?},")];
            constants.push(String::new());
            constants.extend(docs(Some(&operation.summary())));
            constants.extend(constant(&start, &fields));
        }
        module("operations", Some("Operation"), constants)
    }

    pub(super) fn rust_errors(&self) -> Vec<String> {
        let mut constants = Vec::new();
        for (status, Choices(codes)) in &self.errors {
            for (code, doc) in codes {
                let start = format!("pub const {code}: ErrorCode = ErrorCode");
                let fields = [format!("code: {code:?},"), format!("status: {status},")];
                constants.push(String::new());
                constants.extend(docs(doc.as_deref()));
                constants.extend(constant(&start, &fields));
            }
        }
        module("errors", Some("ErrorCode"), constants)
    }

    pub(super) fn rust_headers(&self) -> Vec<String> {
        let mut constants = Vec::new();
        for (name, header) in &self.headers {
            constants.push(String::new());
            constants.extend(docs(Some(&header.summary())));
            let constant = constant_name(name);
            constants.push(format!("pub const {constant}: &str = {name:?};"));
        }
        module("headers", None, constants)
    }
}

/// What the data of an event knows about the event.
pub(super) fn event(name: &str, event: &Event) -> Vec<String> {
    let mut lines = vec![
        "/// The `type` of the event.".to_owned(),
        format!("pub const TYPE: &'static str = {name:?};"),
    ];
    if let Some(subject) = &event.subject {
        let subject = field_name(subject);
        lines.extend([
            String::new(),
            "/// What the event is about.".to_owned(),
            "pub fn subject(&self) -> &str {".to_owned(),
            format!("    &self.{subject}"),
            "}".to_owned(),
        ]);
    }
    let mut code = vec![String::new()];
    code.extend(block(&format!("impl {}", event.data), &lines));
    code
}

/// A module that starts with the type of its constants, unless Rust has it. All packages take the type
/// from one crate, so that it is the same in each. Without constants there is no module.
fn module(name: &str, type_of_all: Option<&str>, constants: Vec<String>) -> Vec<String> {
    if constants.is_empty() {
        return Vec::new();
    }
    let own = type_of_all.map(|own| format!("pub use dizge_contract_types::{own};"));
    // Each constant starts with an empty line.
    let skipped = usize::from(own.is_none());
    let lines: Vec<_> = own
        .into_iter()
        .chain(constants.into_iter().skip(skipped))
        .collect();
    let mut code = vec![String::new()];
    code.extend(block(&format!("pub mod {name}"), &lines));
    code
}
