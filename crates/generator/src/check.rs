//! Finds what is spelled well and still wrong, such as a type that does not exist.

mod between;
mod endless;
mod names;
mod of;
mod rules;
mod union;

use std::collections::HashSet;

use crate::base::{BUILT_IN, base_of};
use crate::contract::{Contract, Contracts};
use crate::definition::{Choices, Definition, Fields};
use crate::type_ref::TypeRef;

struct Check<'a> {
    contracts: &'a Contracts,
    contract: &'a Contract,
    /// The `of` of the type that is looked at.
    parameter: Option<&'a str>,
    problems: Vec<String>,
}

impl Check<'_> {
    fn report(&mut self, place: &str, problem: &str) {
        let contract = &self.contract.name;
        self.problems
            .push(format!("error: {contract}: {place}: {problem}"));
    }

    /// The name is part of the name of a package.
    fn name(&mut self) {
        let name = &self.contract.name;
        let allowed = |c: char| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-';
        if !name.chars().all(allowed) {
            self.report("contract", "write the name like `text-search`");
        }
    }

    fn uses(&mut self) {
        let mut seen = HashSet::new();
        for (other, names) in &self.contract.uses {
            let Some(used) = self.contracts.get(other) else {
                self.report("use", &format!("there is no contract `{other}`"));
                continue;
            };
            for language in self.contract.languages.difference(&used.languages) {
                let problem = format!("`{other}` needs `{language}` in its `languages` too");
                self.report("use", &problem);
            }
            for name in names {
                if !used.types.contains_key(name) {
                    self.report("use", &format!("`{other}` has no type `{name}`"));
                }
                if self.contract.types.contains_key(name) {
                    self.report("use", &format!("this contract has a type `{name}` too"));
                }
                if !seen.insert(name) {
                    self.report("use", &format!("`{name}` is there already"));
                }
            }
        }
    }

    /// Follows `use` from contract to contract, looking for a way back to this one.
    fn circle(&mut self) {
        let mut seen = HashSet::new();
        let mut next: Vec<_> = self.contract.uses.keys().collect();
        while let Some(name) = next.pop() {
            if *name == self.contract.name {
                self.report("use", "the contracts use each other in a circle");
                return;
            }
            if seen.insert(name)
                && let Some(other) = self.contracts.get(name)
            {
                next.extend(other.uses.keys());
            }
        }
    }

    fn types(&mut self) {
        for (name, definition) in &self.contract.types {
            self.type_name(name, name);
            self.named(name, definition);
            self.parameter = definition.of.as_deref();
            self.definition(name, definition);
            self.parameter = None;
        }
    }

    fn operations(&mut self) {
        let mut seen = HashSet::new();
        for (name, operation) in &self.contract.operations {
            let small = name.starts_with(|c: char| c.is_ascii_lowercase());
            if !small || !name.chars().all(|c| c.is_ascii_alphanumeric()) {
                self.report(name, "write the name like `listImages`");
            }
            for type_ref in operation.query.iter().chain(&operation.body) {
                self.reference(name, &type_ref.name);
            }
            self.reference(name, &operation.returns.name);
            if let Some(query) = &operation.query {
                self.query(name, query);
            }
            if !seen.insert(operation.http.to_string()) {
                let problem = format!("another operation is `{}` too", operation.http);
                self.report(name, &problem);
            }
        }
    }

    /// The parts of a query have names, so its type has fields.
    fn query(&mut self, name: &str, query: &TypeRef) {
        if let Some(base) = base_of(self.contracts, self.contract, query)
            && base.definition.is_none_or(|query| query.fields.is_none())
        {
            self.report(name, "`query` needs a type with `fields`");
        }
    }

    fn events(&mut self) {
        let mut seen = HashSet::new();
        for (name, event) in &self.contract.events {
            let data = &event.data;
            self.complete(name, data);
            if !seen.insert(data) {
                self.report(name, &format!("another event has `{data}` too"));
            }
            if let Some(fields) = &event.fields {
                self.type_name(name, data);
                if self.is_type(data) {
                    self.report(name, &format!("there is another type `{data}`"));
                }
                self.fields(name, fields);
            }
            let in_types = || self.contract.types.get(data)?.fields.as_ref();
            let Some(fields) = event.fields.as_ref().or_else(in_types) else {
                let problem = format!("`{data}` has no `fields`, here or in `types`");
                self.report(name, &problem);
                continue;
            };
            if let Some(subject) = &event.subject
                && !self.is_subject(subject, fields)
            {
                self.report(
                    name,
                    "`subject` needs a field with text that is always there",
                );
            }
        }
    }

    fn is_subject(&self, name: &str, fields: &Fields) -> bool {
        let mut fields = fields.iter();
        let subject = fields.find(|(field, _)| field.name == name && !field.optional);
        subject.is_some_and(|(_, definition)| self.is_text(definition))
    }

    fn errors(&mut self) {
        let mut seen = HashSet::new();
        for (status, Choices(codes)) in &self.contract.errors {
            for code in codes.keys() {
                let allowed = |c: char| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_';
                let capital = code.starts_with(|c: char| c.is_ascii_uppercase());
                if !capital || !code.chars().all(allowed) {
                    let problem = format!("write `{code}` like `IMAGE_NOT_FOUND`");
                    self.report(&status.to_string(), &problem);
                }
                if !seen.insert(code) {
                    let problem = format!("`{code}` is under another status too");
                    self.report(&status.to_string(), &problem);
                }
            }
        }
    }

    /// HTTP does not care about capital letters. The crate `http` of Rust does, when a name is a constant.
    fn headers(&mut self) {
        for (name, header) in &self.contract.headers {
            let allowed = |c: char| c.is_ascii_lowercase() || c.is_ascii_digit();
            let word = |word: &str| !word.is_empty() && word.chars().all(allowed);
            let small = name.starts_with(|c: char| c.is_ascii_lowercase());
            if !small || !name.split('-').all(word) {
                self.report(name, "write the name like `x-user-id`");
            }
            self.reference(name, &header.type_ref.name);
            if !self.is_plain(&header.type_ref) {
                let problem = "a header holds a text, a number, or `true` and `false`";
                self.report(name, problem);
            }
        }
    }

    fn definition(&mut self, place: &str, definition: &Definition) {
        if let Some(type_ref) = &definition.type_ref {
            self.reference(place, &type_ref.name);
        }
        self.rules(place, definition);
        if let Some(fields) = &definition.fields {
            self.fields(place, fields);
        }
    }

    fn fields(&mut self, place: &str, fields: &Fields) {
        let mut seen = HashSet::new();
        for (field, definition) in fields {
            let place = format!("{place}.{}", field.name);
            if !seen.insert(&field.name) {
                self.report(&place, "the field is written twice");
            }
            if definition.fields.is_some()
                || definition.one_of.is_some()
                || definition.schema.is_some()
            {
                self.report(
                    &place,
                    "write `fields`, `oneOf` and `schema` in a type with a name",
                );
            }
            self.definition(&place, definition);
        }
    }

    fn reference(&mut self, place: &str, name: &str) {
        if !self.is_type(name) {
            self.report(place, &format!("there is no type `{name}`"));
        }
        self.complete(place, name);
    }

    fn type_name(&mut self, place: &str, name: &str) {
        let capital = name.starts_with(|c: char| c.is_ascii_uppercase());
        if !capital || !name.chars().all(|c| c.is_ascii_alphanumeric()) {
            self.report(place, &format!("write `{name}` like `ImageDto`"));
        }
    }

    /// A type that leads nowhere is a problem of its own.
    fn is_text(&self, definition: &Definition) -> bool {
        let Some(type_ref) = &definition.type_ref else {
            return false;
        };
        let text = ["string", "uuid", "timestamp"];
        let base = base_of(self.contracts, self.contract, type_ref);
        !type_ref.nullable && base.is_none_or(|base| base.lists == 0 && text.contains(&base.name))
    }

    /// Whether a value is text in the end, without a list or an object around it.
    fn is_plain(&self, type_ref: &TypeRef) -> bool {
        let base = base_of(self.contracts, self.contract, type_ref);
        let plain = base.is_none_or(|base| match base.definition {
            Some(definition) => definition.choices.is_some(),
            None => base.lists == 0 && !["object", "any"].contains(&base.name),
        });
        plain && !type_ref.nullable
    }

    fn is_type(&self, name: &str) -> bool {
        let mut used = self.contract.uses.values().flatten();
        BUILT_IN.contains(&name)
            || self.parameter == Some(name)
            || self.contract.types.contains_key(name)
            || used.any(|used| used == name)
    }
}

/// One line for each problem. Empty when the contracts have none.
#[must_use]
pub fn problems_of(contracts: &Contracts) -> Vec<String> {
    let mut problems = Vec::new();
    for contract in contracts.values() {
        let mut check = Check {
            contracts,
            contract,
            parameter: None,
            problems: Vec::new(),
        };
        check.name();
        check.uses();
        check.circle();
        check.types();
        check.operations();
        check.events();
        check.errors();
        check.headers();
        check.names();
        // A type that is written wrong can look endless too.
        if check.problems.is_empty() {
            check.endless();
        }
        problems.extend(check.problems);
    }
    problems
}
