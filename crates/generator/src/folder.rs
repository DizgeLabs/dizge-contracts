//! Reads the folder of a contract.

use std::ffi::OsStr;
use std::path::{Path, PathBuf};
use std::{fs, io};

use indexmap::IndexMap;
use serde::de::DeserializeOwned;

use crate::contract::{Contract, Contracts, Errors};
use crate::definition::Choices;
use crate::yaml::{InvalidYaml, from_yaml};

#[derive(Debug, thiserror::Error)]
pub enum InvalidFolder {
    #[error("error: {}: {error}", path.display())]
    Unreadable { path: PathBuf, error: io::Error },

    #[error("{0}")]
    Yaml(#[from] InvalidYaml),

    #[error("error: {}: a contract has no file of this name", .0.display())]
    UnknownFile(PathBuf),

    #[error("error: {}: another file already has {kind} `{name}`", path.display())]
    Twice {
        path: PathBuf,
        kind: &'static str,
        name: String,
    },

    #[error("error: {}: the contract in it is named `{name}`", path.display())]
    OtherName { path: PathBuf, name: String },
}

/// `folder` has a folder for each contract, of the same name.
pub fn read_contracts(folder: &Path) -> Result<Contracts, InvalidFolder> {
    let mut contracts = Contracts::new();
    for path in paths_in(folder)? {
        // It keeps the folder in git while there is no contract.
        if path.ends_with(".gitkeep") {
            continue;
        }
        let contract = read_contract(&path)?;
        let name = contract.name.clone();
        if path.file_name() != Some(OsStr::new(&name)) {
            return Err(InvalidFolder::OtherName { path, name });
        }
        contracts.insert(name, contract);
    }
    Ok(contracts)
}

/// The files are in the folder of the contract, or in a folder for each part of it. A part has no name in
/// the code, so all parts share their names.
fn read_contract(folder: &Path) -> Result<Contract, InvalidFolder> {
    let mut contract: Contract = read_file(&folder.join("contract.yaml"))?;
    for path in paths_in(folder)? {
        if path.ends_with("contract.yaml") {
            continue;
        }
        if path.is_dir() && !path.ends_with("types") {
            for path in paths_in(&path)? {
                read_into(&mut contract, path)?;
            }
        } else {
            read_into(&mut contract, path)?;
        }
    }
    Ok(contract)
}

fn read_into(contract: &mut Contract, path: PathBuf) -> Result<(), InvalidFolder> {
    match path.file_name().and_then(OsStr::to_str) {
        Some("operations.yaml") => add(&mut contract.operations, "an operation", &path),
        Some("events.yaml") => add(&mut contract.events, "an event", &path),
        Some("errors.yaml") => add_errors(&mut contract.errors, &path),
        Some("headers.yaml") => add(&mut contract.headers, "a header", &path),
        Some("types") => add_types(contract, &path),
        _ => Err(InvalidFolder::UnknownFile(path)),
    }
}

/// A folder in it only sorts the files.
fn add_types(contract: &mut Contract, folder: &Path) -> Result<(), InvalidFolder> {
    for path in paths_in(folder)? {
        if path.is_dir() {
            add_types(contract, &path)?;
        } else {
            add(&mut contract.types, "a type", &path)?;
        }
    }
    Ok(())
}

fn add<T: DeserializeOwned>(
    all: &mut IndexMap<String, T>,
    kind: &'static str,
    path: &Path,
) -> Result<(), InvalidFolder> {
    insert(all, read_file(path)?, kind, path)
}

/// Several files may have codes for the same status.
fn add_errors(all: &mut Errors, path: &Path) -> Result<(), InvalidFolder> {
    for (status, Choices(codes)) in read_file::<Errors>(path)? {
        let Choices(known) = all
            .entry(status)
            .or_insert_with(|| Choices(IndexMap::new()));
        insert(known, codes, "an error code", path)?;
    }
    Ok(())
}

fn insert<T>(
    all: &mut IndexMap<String, T>,
    more: IndexMap<String, T>,
    kind: &'static str,
    path: &Path,
) -> Result<(), InvalidFolder> {
    for (name, value) in more {
        if all.contains_key(&name) {
            let path = path.to_owned();
            return Err(InvalidFolder::Twice { path, kind, name });
        }
        all.insert(name, value);
    }
    Ok(())
}

fn read_file<T: DeserializeOwned>(path: &Path) -> Result<T, InvalidFolder> {
    let yaml = fs::read_to_string(path).map_err(|error| unreadable(path, error))?;
    Ok(from_yaml(&path.display().to_string(), &yaml)?)
}

/// Sorted, because the system gives them in any order.
fn paths_in(folder: &Path) -> Result<Vec<PathBuf>, InvalidFolder> {
    let mut paths = Vec::new();
    for entry in fs::read_dir(folder).map_err(|error| unreadable(folder, error))? {
        paths.push(entry.map_err(|error| unreadable(folder, error))?.path());
    }
    paths.sort();
    Ok(paths)
}

fn unreadable(path: &Path, error: io::Error) -> InvalidFolder {
    InvalidFolder::Unreadable {
        path: path.to_owned(),
        error,
    }
}
