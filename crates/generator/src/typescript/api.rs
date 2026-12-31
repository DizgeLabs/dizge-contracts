//! The objects that come from `operations.yaml`, `events.yaml` and `errors.yaml`.

use super::{docs, key};
use crate::contract::Contract;
use crate::definition::Choices;
use crate::operation::Http;
use crate::rust::constant;

/// A name in an object, with its `doc` and what it holds.
type Entry<'a> = (&'a str, Option<String>, String);

impl Contract {
    /// `index.d.ts` needs the types of what `index.js` holds.
    pub(super) fn typescript_api(&self, types: bool) -> Vec<String> {
        let mut operations = Vec::new();
        for (name, operation) in &self.operations {
            let Http { method, path } = &operation.http;
            let held = format!("{{ method: \"{method}\", path: {path:?} }}");
            operations.push((name.as_str(), Some(operation.summary()), held));
        }
        let mut events = Vec::new();
        for (name, event) in &self.events {
            let data = &event.data;
            let held = if types {
                format!("(data: unknown) => {data}")
            } else {
                format!("read{data}")
            };
            events.push((name.as_str(), event.doc.clone(), held));
        }
        let mut errors = Vec::new();
        for (status, Choices(codes)) in &self.errors {
            for (code, doc) in codes {
                errors.push((code.as_str(), doc.clone(), status.to_string()));
            }
        }

        let start = "The HTTP API. A `path` starts at the base URL of the service.";
        let mut code = object("operations", start, &operations, types);
        let read = "Reads the `data` of an event, by the `type` of the event.";
        code.extend(object("events", read, &events, types));
        let status = "The HTTP status of each error code.";
        code.extend(object("errors", status, &errors, types));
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
