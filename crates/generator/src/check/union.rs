//! The rules of `tag` and `oneOf`. A reader has to see which object it got.

use std::collections::{HashMap, HashSet};

use super::Check;
use crate::definition::{Definition, Fields};

impl Check<'_> {
    pub fn tag(&mut self, place: &str, definition: &Definition, fields: &Fields) {
        if let Some(tag) = &definition.tag
            && fields.keys().any(|field| field.name == tag.field)
        {
            let problem = format!("`{}` is in `tag`, so it is no field too", tag.field);
            self.report(place, &problem);
        }
    }

    pub fn one_of(&mut self, place: &str, names: &[String]) {
        for name in names {
            let definition = self.contract.types.get(name);
            if definition.is_none_or(|it| it.fields.is_none() && it.one_of.is_none()) {
                let problem = format!("`{name}` is no type of this contract with `fields`");
                self.report(place, &problem);
            }
            self.complete(place, name);
        }

        let objects = self.contract.objects_of(names);
        if objects.len() < 2 {
            self.report(place, "`oneOf` needs two or more types");
        }
        let mut seen = HashMap::new();
        for (name, object) in &objects {
            if let Some(other) = seen.insert(&object.tag, name) {
                let problem = format!("`{other}` and `{name}` need a `tag` that tells them apart");
                self.report(place, &problem);
            }
        }
        let tags = objects.iter().filter_map(|(_, object)| object.tag.as_ref());
        let tags: HashSet<_> = tags.map(|tag| &tag.field).collect();
        if tags.len() > 1 {
            self.report(place, "the `tag` of each type needs the same field");
        }
        for (name, object) in &objects {
            let mut fields = object.fields.iter().flatten();
            let like_a_tag = fields.any(|(field, _)| tags.contains(&field.name));
            if object.tag.is_none() && (like_a_tag || object.open) {
                self.report(place, &format!("`{name}` needs a `tag`"));
            }
        }
    }
}
