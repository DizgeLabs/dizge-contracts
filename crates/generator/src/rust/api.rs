//! The parts of `lib.rs` that come from `operations.yaml`, `events.yaml` and `errors.yaml`.

use heck::{ToShoutySnakeCase, ToSnakeCase};

use super::{block, constant, docs, rust_name};
use crate::contract::{Contract, Event};
use crate::definition::Choices;
use crate::operation::Http;

const OPERATION: &str = "#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Operation {
    pub method: &'static str,
    /// It starts at the base URL of the service.
    pub path: &'static str,
}";

const ERROR_CODE: &str = "#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ErrorCode {
    pub code: &'static str,
    /// The HTTP status of the answer.
    pub status: u16,
}";

impl Contract {
    pub(super) fn rust_operations(&self) -> Vec<String> {
        let mut constants = Vec::new();
        for (name, operation) in &self.operations {
            let Http { method, path } = &operation.http;
            let name = name.to_shouty_snake_case();
            let start = format!("pub const {name}: Operation = Operation");
            let fields = [format!("method: \"{method}\","), format!("path: {path:?},")];
            constants.push(String::new());
            constants.extend(docs(Some(&operation.summary())));
            constants.extend(constant(&start, &fields));
        }
        module("operations", OPERATION, constants)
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
        module("errors", ERROR_CODE, constants)
    }
}

/// What the data of an event knows about the event.
pub(super) fn event(name: &str, event: &Event) -> String {
    let data = &event.data;
    let subject = rust_name(event.subject.to_snake_case());
    format!(
        "
impl {data} {{
    /// The `type` of the event.
    pub const TYPE: &'static str = {name:?};

    /// What the event is about.
    pub fn subject(&self) -> &str {{
        &self.{subject}
    }}
}}"
    )
}

/// A module that starts with the type of its constants. Without constants there is no module.
fn module(name: &str, type_of_all: &str, constants: Vec<String>) -> Vec<String> {
    if constants.is_empty() {
        return Vec::new();
    }
    let mut lines: Vec<_> = type_of_all.lines().map(str::to_owned).collect();
    lines.extend(constants);
    let mut code = vec![String::new()];
    code.extend(block(&format!("pub mod {name}"), &lines));
    code
}
