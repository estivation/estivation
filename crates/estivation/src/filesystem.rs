use std::path::{Path, PathBuf};

use serde::de::DeserializeOwned;

use thiserror::Error;

use crate::{models::config::toml_config_models::TomlToolsFile};

pub mod db;
pub mod fs_session_handle;

#[derive(Debug, Error, Clone)]
pub enum FilesystemError {
    #[error("The specified file could not be found")]
    FileNotFound,
    #[error("The file should contain valid TOML format, but the file includes format violations")]
    InvalidTomlFormat {
        path: PathBuf,
        source_error: toml::de::Error,
    },
    #[error("The file should contain valid JSON format, but the file includes format violations")]
    InvalidJsonFormat { line: u64 },
    #[error("IO error in filesystem")]
    Io { path: PathBuf, source_error: String },
    #[error("No home directory could be found for the current user")]
    NoHomeDir,
}

/// Loads the TOML file specified by the path passed to the function
/// and returns a serde model of this TOML file, if provided as generics T
pub fn load_toml_file<T: DeserializeOwned>(path: &Path) -> Result<Option<T>, FilesystemError> {
    let content = match std::fs::read_to_string(path) {
        Ok(c) => c,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(e) => {
            return Err(FilesystemError::Io {
                path: path.to_path_buf(),
                source_error: e.to_string(),
            });
        }
    };
    toml::from_str(&content)
        .map(Some)
        .map_err(|e| FilesystemError::InvalidTomlFormat {
            path: path.to_path_buf(),
            source_error: e,
        })
}

pub fn load_tools_toml_file() -> Result<TomlToolsFile, FilesystemError> {
    let home_dir = dirs::home_dir().ok_or(FilesystemError::NoHomeDir)?;
    let tools_file_path = &home_dir
        .join(".estivation")
        .join("config")
        .join("tools.toml");
    let tools_file_res = load_toml_file::<TomlToolsFile>(tools_file_path);
    match tools_file_res {
        Ok(tools) => {
            if tools.is_some() {
                Ok(tools.unwrap())
            } else {
                Err(FilesystemError::FileNotFound)
            }
        }
        Err(e) => Err(e),
    }
}
