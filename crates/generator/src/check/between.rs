//! The rules between the fields of one object: `when` and `atMostOne`.

use std::collections::HashSet;

use indexmap::IndexMap;

use super::Check;
use crate::base::base_of;
use crate::definition::{Choices, Definition, FieldName, Values};
use crate::type_ref::TypeRef;

type Fields = IndexMap<FieldName, Definition>;

impl Check<'_> {
    pub fn when(&mut self, place: &str, definition: &Definition, fields: &Fields) {
        for (name, rules) in &definition.when {
            let place = format!("{place}.when.{name}");
            let choices = field(fields, name).and_then(|(_, field)| match &field.type_ref {
                Some(type_ref) => {
                    let base = base_of(self.contracts, self.contract, type_ref)?;
                    base.definition?.choices.as_ref()
                }
                None => field.choices.as_ref(),
            });
            let Some(Choices(choices)) = choices else {
                self.report(&place, "no field of this name has an `enum`");
                continue;
            };
            let mut seen = HashSet::new();
            for (Values(values), held) in rules {
                for value in values {
                    if !choices.contains_key(value) {
                        self.report(&place, &format!("there is no value `{value}`"));
                    }
                    if !seen.insert(value) {
                        self.report(&place, &format!("`{value}` is written twice"));
                    }
                }
                for (other, type_ref) in held {
                    self.held(&place, fields, other, type_ref.as_ref());
                }
            }
            for value in choices.keys().filter(|value| !seen.contains(value)) {
                self.report(
                    &place,
                    &format!("`{value}` is missing; without a rule it is `{value}: {{}}`"),
                );
            }
        }
    }

    /// `None` is null.
    fn held(&mut self, place: &str, fields: &Fields, name: &str, type_ref: Option<&TypeRef>) {
        let Some((_, field)) = field(fields, name) else {
            self.report(place, &format!("there is no field `{name}`"));
            return;
        };
        if type_ref.is_none_or(|type_ref| type_ref.nullable) && !is_nullable(field) {
            self.report(place, &format!("`{name}` is never null"));
        }
        if let Some(type_ref) = type_ref {
            self.reference(place, &type_ref.name);
            if !self.fits(type_ref, field) {
                self.report(place, &format!("`{name}` does not hold `{type_ref}`"));
            }
        }
    }

    /// Whether the rule only narrows the field: `SearchName` and `SearchPath` are both strings.
    fn fits(&self, rule: &TypeRef, field: &Definition) -> bool {
        let Some(field) = &field.type_ref else {
            return false;
        };
        let rule = base_of(self.contracts, self.contract, rule);
        let field = base_of(self.contracts, self.contract, field);
        let (Some(rule), Some(field)) = (rule, field) else {
            return true; // reported where the name is written
        };
        field.is("any") || (field.lists == rule.lists && field.name == rule.name)
    }

    pub fn at_most_one(&mut self, place: &str, definition: &Definition, fields: &Fields) {
        let place = format!("{place}.atMostOne");
        let names = &definition.at_most_one;
        for name in names {
            let Some((field, definition)) = field(fields, name) else {
                self.report(&place, &format!("there is no field `{name}`"));
                continue;
            };
            if !field.optional && !is_nullable(definition) {
                self.report(&place, &format!("`{name}` always has a value"));
            }
        }
        let different: HashSet<_> = names.iter().collect();
        if !names.is_empty() && different.len() < names.len().max(2) {
            self.report(&place, "name two or more different fields");
        }
    }
}

fn field<'a>(fields: &'a Fields, name: &str) -> Option<(&'a FieldName, &'a Definition)> {
    fields.iter().find(|(field, _)| field.name == name)
}

fn is_nullable(field: &Definition) -> bool {
    let type_ref = field.type_ref.as_ref();
    type_ref.is_some_and(|type_ref| type_ref.nullable)
}
