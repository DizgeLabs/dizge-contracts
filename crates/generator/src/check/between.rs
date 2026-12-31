//! The rules between the fields of one object: `when` and `atMostOne`.

use std::collections::HashSet;

use super::Check;
use crate::base::{Base, base_of};
use crate::definition::{Choices, Definition, FieldName, Fields, Held, Values};
use crate::type_ref::TypeRef;

impl Check<'_> {
    pub fn when(&mut self, place: &str, definition: &Definition, fields: &Fields) {
        for (name, rules) in &definition.when {
            let place = format!("{place}.when.{name}");
            let decides = field(fields, name).and_then(|(_, field)| self.values_of(field));
            let Some(known) = decides else {
                self.report(&place, "no field of this name has an `enum` or may be null");
                continue;
            };
            if known.iter().filter(|value| *value == "null").count() > 1 {
                let hint = "give the value of the `enum` another name";
                self.report(
                    &place,
                    &format!("`null` would be the text and null; {hint}"),
                );
                continue;
            }
            let mut seen = HashSet::new();
            for (Values(values), held) in rules {
                for value in values {
                    if !known.contains(value) {
                        self.report(&place, &format!("there is no value `{value}`"));
                    }
                    if !seen.insert(value) {
                        self.report(&place, &format!("`{value}` is written twice"));
                    }
                }
                for (other, held) in held {
                    self.held(&place, fields, other, held);
                }
            }
            for value in known.iter().filter(|value| !seen.contains(value)) {
                self.report(
                    &place,
                    &format!("`{value}` is missing; without a rule it is `{value}: {{}}`"),
                );
            }
        }
    }

    /// What a table has to list: the values of an enum, or `uuid` and `null` for `uuid | null`.
    fn values_of(&self, field: &Definition) -> Option<Vec<String>> {
        let mut choices = field.choices.as_ref();
        if let Some(type_ref) = &field.type_ref {
            let base = base_of(self.contracts, self.contract, type_ref)?;
            choices = base.definition.and_then(|base| base.choices.as_ref());
        }
        let nullable = field.type_ref.as_ref().filter(|type_ref| type_ref.nullable);
        let mut values: Vec<_> = match (choices, nullable) {
            (Some(Choices(choices)), _) => choices.keys().cloned().collect(),
            (None, Some(type_ref)) => vec![type_ref.without_null()],
            (None, None) => return None,
        };
        values.extend(nullable.map(|_| "null".to_owned()));
        Some(values)
    }

    fn held(&mut self, place: &str, fields: &Fields, name: &str, held: &Held) {
        let Some((field_name, field)) = field(fields, name) else {
            self.report(place, &format!("there is no field `{name}`"));
            return;
        };
        let null = match held {
            Held::Null => true,
            Held::Absent => false,
            Held::Type(type_ref) => type_ref.nullable,
        };
        if null && !is_nullable(field) {
            self.report(place, &format!("`{name}` is never null"));
        }
        if *held == Held::Absent && !field_name.optional {
            self.report(place, &format!("`{name}` is always there"));
        }
        if let Held::Type(type_ref) = held {
            self.reference(place, &type_ref.name);
            if !self.fits(type_ref, field) {
                self.report(place, &format!("`{name}` does not hold `{type_ref}`"));
            }
        }
    }

    /// Whether the rule only narrows the field: `SearchName` and `SearchPath` are both strings, and
    /// `Photo` is one of the types of `Media`.
    fn fits(&self, rule: &TypeRef, field: &Definition) -> bool {
        let Some(field) = &field.type_ref else {
            return false;
        };
        let rule = base_of(self.contracts, self.contract, rule);
        let field = base_of(self.contracts, self.contract, field);
        let (Some(rule), Some(field)) = (rule, field) else {
            return true; // reported where the name is written
        };
        let allowed = self.names_of(&field);
        let mut names = self.names_of(&rule).into_iter();
        field.is("any") || (field.lists == rule.lists && names.all(|name| allowed.contains(&name)))
    }

    /// A union has the names of its objects, another type only its own.
    fn names_of<'a>(&'a self, base: &Base<'a>) -> Vec<&'a str> {
        let one_of = base.definition.and_then(|base| base.one_of.as_ref());
        let Some(one_of) = one_of else {
            return vec![base.name];
        };
        let objects = self.contract.objects_of(one_of).into_iter();
        objects.map(|(name, _)| name).collect()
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
