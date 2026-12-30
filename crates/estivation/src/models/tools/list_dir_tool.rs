use std::io::ErrorKind;

use async_trait::async_trait;
use serde::Deserialize;

use crate::{
    config::ConfigError,
    models::{
        config::{
            internal_config_models::{Classification, ToolConfig, ToolPermission, ToolPermissions},
            toml_config_models::TomlTool,
        },
        tools::tool::{HarnessTool, HarnessToolSettings, ToolError, ToolOutput},
    },
};

#[derive(Deserialize)]
pub struct ListDirArgs {
    pub path: Option<String>,
    pub show_hidden: Option<bool>,
    pub limit: Option<u64>,
}

#[derive(Debug, Deserialize, Default)]
#[serde(default)]
#[serde(deny_unknown_fields)]
pub struct ListDirSettings {
    pub always_allowed: Vec<String>,
    pub never_allowed: Vec<String>,
    pub denied_patterns: Vec<String>,
}

impl HarnessToolSettings for ListDirSettings {
    fn from_toml(raw: Option<toml::Value>) -> Result<Option<Self>, ConfigError> {
        if raw.is_some() {
            let mapped = raw.unwrap().try_into::<ListDirSettings>().map_err(|e| {
                ConfigError::InvalidConfig {
                    file: format!("tools.toml, list_directory: {e}"),
                }
            });
            if mapped.is_err() {
                return Err(mapped.err().unwrap());
            } else {
                return Ok(Some(mapped.unwrap()));
            }
        } else {
            return Ok(None);
        }
    }
}

pub struct ListDirTool {
    pub config: ToolConfig,
    pub settings: ListDirSettings,
}

#[async_trait]
impl HarnessTool for ListDirTool {
    fn name(&self) -> &str {
        Self::NAME
    }

    fn description(&self) -> &str {
        "lists the specified directory.
        Per default the current directory is listed."
    }

    fn input_schema(&self) -> serde_json::Value {
        serde_json::json!({
            "type": "object",
            "properties": {
                "path": {
                    "type": "string",
                    "description": "Directory path to list. Defaults to the current working directory. Use absolute paths or paths relative to the working directory."
                },
                "show_hidden": {
                    "type": "boolean",
                    "description": "Include hidden files and directories (dotfiles). Defaults to false."
                },
                "limit": {
                    "type": "integer",
                    "minimum": 1,
                    "maximum": 500,
                    "description": "Maximum number of entries to return. Defaults to 100."
                }
            },
            "required": [],
            "additionalProperties": false
        })
    }

    async fn execute(&self, arguments: serde_json::Value) -> Result<ToolOutput, ToolError> {
        let args_res: Result<ListDirArgs, serde_json::Error> = serde_json::from_value(arguments);
        let args: ListDirArgs;
        match args_res {
            Ok(a) => args = a,
            Err(e) => {
                return Ok(ToolOutput::Error(format!("Invalid arguments: {e}")));
            }
        }
        let path: &str = args.path.as_deref().unwrap_or(".");
        let show_hidden = args.show_hidden.unwrap_or(false);
        let limit = args.limit.unwrap_or(100).clamp(1, 500);

        let entries_res = tokio::fs::read_dir(path).await;
        let mut output: String = String::new();
        match entries_res {
            Ok(mut entries) => {
                let mut taken: u64 = 0;
                let mut truncated = false;
                loop {
                    match entries.next_entry().await {
                        Ok(Some(entry)) => {
                            let name = entry.file_name();
                            if !show_hidden && name.to_string_lossy().starts_with('.') {
                                continue;
                            }
                            if taken >= limit {
                                truncated = true;
                                break;
                            }
                            let display = entry.path().display().to_string();
                            let display = display.strip_prefix("./").unwrap_or(display.as_str());
                            output.push_str(display);
                            output.push('\n');
                            taken += 1;
                        }
                        Ok(None) => break,
                        Err(e) => return Err(ToolError::Io(e)),
                    }
                }
                if truncated {
                    output.push_str(&format!(
                        "\n[listing truncated at limit {limit}; raise \"limit\" to see more]\n"
                    ));
                }
                Ok(ToolOutput::Text(output))
            }
            Err(e) => match e.kind() {
                ErrorKind::NotFound => Ok(ToolOutput::Error(format!(
                    "directory not found at path: {}",
                    path
                ))),
                ErrorKind::NotADirectory => Ok(ToolOutput::Error(format!(
                    "path is not a directory. path: {}",
                    path
                ))),
                ErrorKind::DirectoryNotEmpty => Err(ToolError::Unexpected(String::from(
                    "Directory is not empty. This however should not be a problem is the directory should only be listed",
                ))),
                ErrorKind::Interrupted => Ok(ToolOutput::Error(format!(
                    "directory listing for path {} was interrupted, you can try again",
                    path
                ))),
                ErrorKind::InvalidData => Err(ToolError::InvalidData),
                ErrorKind::NotSeekable => Ok(ToolOutput::Error(format!(
                    "directory at path {} is not seekable",
                    path
                ))),
                ErrorKind::ResourceBusy => Ok(ToolOutput::Error(format!(
                    "ressouce busy while reading directory at path {}. Try again later",
                    path,
                ))),
                ErrorKind::TimedOut => Ok(ToolOutput::Error(format!(
                    "listing directory at path {} timed out. You can try again",
                    path
                ))),
                ErrorKind::Unsupported => Ok(ToolOutput::Error(format!(
                    "listing a directory is not supported on this system. Try another way."
                ))),
                _ => Err(ToolError::Io(e)),
            },
        }
    }

    fn default_config() -> ToolConfig {
        ToolConfig::new(
            Some(Classification::Public),
            Some(ToolPermission::Ask),
            None,
        )
    }

    fn config(&self) -> &ToolConfig {
        &self.config
    }

    fn from_entry(entry: Option<&TomlTool>) -> Result<Self, ConfigError> {
        let mut config = Self::default_config();
        let mut settings = ListDirSettings::default();
        if let Some(e) = entry {
            if let Some(c) = &e.classification {
                config.classification = c.clone();
            }
            if let Some(p) = &e.default_permission {
                config.default_permission = p.clone();
            }
            if let Some(p) = &e.permissions {
                config.permissions = ToolPermissions::from_toml(Some(p.clone()));
            }
            if let Some(raw) = &e.config {
                let settings_res = ListDirSettings::from_toml(Some(raw.clone()))?;
                if settings_res.is_none() {
                    return Err(ConfigError::MissingConfigurationParameter {
                        param: String::from("list directory settings"),
                    });
                }
                settings = settings_res.unwrap();
            }
        }
        Ok(Self { config, settings })
    }
}

impl ListDirTool {
    pub const NAME: &'static str = "list_directory";
}
