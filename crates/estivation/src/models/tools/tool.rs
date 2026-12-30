use async_trait::async_trait;
use thiserror::Error;

use crate::{
    config::ConfigError,
    models::config::{internal_config_models::ToolConfig, toml_config_models::TomlTool},
};

#[async_trait]
pub trait HarnessTool: Send + Sync {
    fn name(&self) -> &str;
    fn description(&self) -> &str;
    fn input_schema(&self) -> serde_json::Value;
    async fn execute(&self, arguments: serde_json::Value) -> Result<ToolOutput, ToolError>;
    fn default_config() -> ToolConfig
    where
        Self: Sized;
    fn config(&self) -> &ToolConfig;
    fn from_entry(entry: Option<&TomlTool>) -> Result<Self, ConfigError>
    where
        Self: Sized;
}

pub trait HarnessToolSettings {
    fn from_toml(raw: Option<toml::Value>) -> Result<Option<Self>, ConfigError>
    where
        Self: Sized;
}

pub enum ToolOutput {
    Text(String),
    Json(serde_json::Value),
    Error(String),
}

#[derive(Debug, Error)]
pub enum ToolError {
    #[error("unsufficient permissions for this operation")]
    PermissionDenied,
    #[error("Invalid data has been returned from the tool")]
    InvalidData,
    #[error("I/O error appeared. Please take a look at the original error")]
    Io(#[from] std::io::Error),
    #[error(
        "Unexpected error. This error should not arise in this context. Please see the error attachement for more information."
    )]
    Unexpected(String),
    #[error(
        "unknown error arose. This error is only returned when no information about the error could be found. Please raise an issue and include logs"
    )]
    Unknown,
}
