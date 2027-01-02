//! The objects that come from the files next to `types`, such as `operations.yaml`.

use super::{docs, key};
use crate::contract::Contract;
use crate::definition::Choices;
use crate::operation::Http;
use crate::rust::{constant, constant_name};

/// A name in an object, with its `doc` and what it holds.
type Entry = (String, Option<String>, String);

impl Contract {
    /// `index.d.ts` needs the types of what `index.js` holds.
    pub(super) fn typescript_api(&self, types: bool) -> Vec<String> {
        let mut operations = Vec::new();
        for (name, operation) in &self.operations {
            let Http { method, path } = &operation.http;
            let held = format!("{{ method: \"{method}\", path: {path:?} }}");
            operations.push((name.clone(), Some(operation.summary()), held));
        }
        let mut events = Vec::new();
        for (name, event) in &self.events {
            let data = &event.data;
            let held = if types {
                format!("(data: unknown) => {data}")
            } else {
                format!("read{data}")
            };
            events.push((name.clone(), event.doc.clone(), held));
        }
        let mut errors = Vec::new();
        for (status, Choices(codes)) in &self.errors {
            for (code, doc) in codes {
                errors.push((code.clone(), doc.clone(), status.to_string()));
            }
        }
        let headers = self.headers.iter().map(|(name, header)| {
            let held = format!("{name:?}");
            (constant_name(name), Some(header.summary()), held)
        });
        let headers: Vec<_> = headers.collect();

        let start = "The HTTP API. A `path` starts at the base URL of the service.";
        let mut code = object("operations", start, &operations, types);
        let read = "Reads the `data` of an event, by the `type` of the event.";
        code.extend(object("events", read, &events, types));
        let status = "The HTTP status of each error code.";
        code.extend(object("errors", status, &errors, types));
        let names = "The name of each HTTP header.";
        code.extend(object("headers", names, &headers, types));
        code
    }
}

/// Without entries there is no object.
fn object(name: &str, doc: &str, entries: &[Entry], types: bool) -> Vec<String> {
    if entries.is_empty() {
        return Vec::new();
    }
    let mut code = vec![String::new()];
    let mut lines = Vec::new();
    if types {
        code.extend(docs(Some(doc)));
    }
    for (name, doc, held) in entries {
        if types {
            lines.extend(docs(doc.as_deref()));
        }
        lines.push(format!("{}: {held},", key(name)));
    }
    let equals = if types { ":" } else { " =" };
    code.extend(constant(&format!("export const {name}{equals}"), &lines));
    code
}
