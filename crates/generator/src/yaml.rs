//! From the text of a YAML file to a Rust type.

use serde::de::DeserializeOwned;

/// Says the file, the line and what is wrong there.
#[derive(Debug, thiserror::Error)]
#[error("{0}")]
pub struct InvalidYaml(String);

/// `file` is only the name an error shows.
pub fn from_yaml<T: DeserializeOwned>(file: &str, yaml: &str) -> Result<T, InvalidYaml> {
    serde_saphyr::from_str(yaml).map_err(|error| {
        let options = serde_saphyr::render_options! { source_name: Some(file) };
        InvalidYaml(error.render_with_options(options))
    })
}
