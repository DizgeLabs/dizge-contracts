//! Where the name of a type leads: `Color` is a `string` in the end.

use std::collections::HashSet;

use crate::contract::{Contract, Contracts};
use crate::definition::Definition;
use crate::type_ref::TypeRef;

pub const BUILT_IN: [&str; 8] = [
    "string",
    "integer",
    "number",
    "boolean",
    "object",
    "any",
    "uuid",
    "timestamp",
];

/// What a type is once every name is followed.
#[derive(Debug)]
pub struct Base<'a> {
    pub name: &'a str,
    /// 0 for `string`, 1 for `string[]`.
    pub lists: usize,
    /// `None` for a list, and for a type of the notation, such as `string`.
    pub definition: Option<&'a Definition>,
}

impl Base<'_> {
    pub fn is(&self, name: &str) -> bool {
        self.lists == 0 && self.name == name
    }
}

/// Follows names until a type says itself what it is. `None` when they lead nowhere.
pub fn base_of<'a>(
    contracts: &'a Contracts,
    contract: &'a Contract,
    written: &'a TypeRef,
) -> Option<Base<'a>> {
    let mut contract = contract;
    let mut type_ref = written;
    let mut lists = 0;
    let mut seen = HashSet::new();
    loop {
        let name = type_ref.name.as_str();
        lists += usize::from(type_ref.list);
        if BUILT_IN.contains(&name) {
            return Some(Base {
                name,
                lists,
                definition: None,
            });
        }
        let (owner, definition) = find(contracts, contract, name)?;
        let Some(next) = &definition.type_ref else {
            return Some(Base {
                name,
                lists,
                definition: (lists == 0).then_some(definition),
            });
        };
        if !seen.insert((&owner.name, name)) {
            return None;
        }
        contract = owner;
        type_ref = next;
    }
}

/// The type of this name that `contract` sees, and the contract that writes it.
pub fn find<'a>(
    contracts: &'a Contracts,
    contract: &'a Contract,
    name: &str,
) -> Option<(&'a Contract, &'a Definition)> {
    if let Some(definition) = contract.types.get(name) {
        return Some((contract, definition));
    }
    let mut uses = contract.uses.iter();
    let (owner, _) = uses.find(|(_, names)| names.iter().any(|used| used == name))?;
    let owner = contracts.get(owner)?;
    Some((owner, owner.types.get(name)?))
}
