//! Reads the folder of a contract.

use std::ffi::OsStr;
use std::path::{Path, PathBuf};
use std::{fs, io};

use serde::de::DeserializeOwned;

use crate::contract::Contract;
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
}

pub fn read_contract(folder: &Path) -> Result<Contract, InvalidFolder> {
    let mut contract: Contract = read_file(&folder.join("contract.yaml"))?;
    for path in paths_in(folder)? {
        match path.file_name().and_then(OsStr::to_str) {
            Some("contract.yaml") => {}
            Some("operations.yaml") => contract.operations = read_file(&path)?,
            Some("events.yaml") => contract.events = read_file(&path)?,
            Some("errors.yaml") => contract.errors = read_file(&path)?,
            Some("types") => contract.types = read_types(&path)?,
            _ => return Err(InvalidFolder::UnknownFile(path)),
        }
    }
    Ok(contract)
}

fn read_types(folder: &Path) -> Result<Definitions, InvalidFolder> {
    let mut types = Definitions::new();
    for path in paths_in(folder)? {
        for (name, definition) in read_file::<Definitions>(&path)? {
            if types.contains_key(&name) {
                return Err(InvalidFolder::TypeTwice { path, name });
            }
            types.insert(name, definition);
        }
    }
    Ok(types)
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
