//! Reads the folder of a contract.

use std::ffi::OsStr;
use std::path::{Path, PathBuf};
use std::{fs, io};

use serde::de::DeserializeOwned;

use crate::contract::{Contract, Contracts};
use crate::definition::Definitions;
use crate::yaml::{InvalidYaml, from_yaml};

#[derive(Debug, thiserror::Error)]
pub enum InvalidFolder {
    #[error("error: {}: {error}", path.display())]
    Unreadable { path: PathBuf, error: io::Error },

    #[error("{0}")]
    Yaml(#[from] InvalidYaml),

    #[error("error: {}: a contract has no file of this name", .0.display())]
    UnknownFile(PathBuf),

    #[error("error: {}: another file already has a type `{name}`", path.display())]
    TypeTwice { path: PathBuf, name: String },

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

fn read_contract(folder: &Path) -> Result<Contract, InvalidFolder> {
    let mut contract: Contract = read_file(&folder.join("contract.yaml"))?;
    for path in paths_in(folder)? {
        match path.file_name().and_then(OsStr::to_str) {
            Some("contract.yaml") => {}
            Some("operations.yaml") => contract.operations = read_file(&path)?,
            Some("events.yaml") => contract.events = read_file(&path)?,
            Some("errors.yaml") => contract.errors = read_file(&path)?,
            Some("types") => read_types(&path, &mut contract.types)?,
            _ => return Err(InvalidFolder::UnknownFile(path)),
        }
    }
    Ok(contract)
}

/// A folder in it only sorts the files.
fn read_types(folder: &Path, types: &mut Definitions) -> Result<(), InvalidFolder> {
    for path in paths_in(folder)? {
        if path.is_dir() {
            read_types(&path, types)?;
            continue;
        }
        for (name, definition) in read_file::<Definitions>(&path)? {
            if types.contains_key(&name) {
                return Err(InvalidFolder::TypeTwice { path, name });
            }
            types.insert(name, definition);
        }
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
