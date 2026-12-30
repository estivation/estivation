use std::io::ErrorKind;

use async_trait::async_trait;
use serde::Deserialize;
use tokio::io::{AsyncBufReadExt, BufReader};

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

const MAX_BYTES: u64 = 100000;

#[derive(Deserialize)]
pub struct ReadFileArgs {
    pub path: String,
    pub limit: Option<u64>,
    pub offset: Option<u64>,
}

#[derive(Debug, Deserialize, Default)]
#[serde(default)]
#[serde(deny_unknown_fields)]
pub struct ReadFileSettings {
    pub always_allowed: Vec<String>,
    pub never_allowed: Vec<String>,
    pub denied_patterns: Vec<String>,
}

impl HarnessToolSettings for ReadFileSettings {
    fn from_toml(raw: Option<toml::Value>) -> Result<Option<Self>, ConfigError> {
        return if raw.is_some() {
            let mapped = raw.unwrap().try_into::<ReadFileSettings>().map_err(|e| {
                ConfigError::InvalidConfig {
                    file: format!("tools.toml, list_directory: {e}"),
                }
            });
            if mapped.is_err() {
                Err(mapped.unwrap_err())
            } else {
                Ok(Some(mapped.unwrap()))
            }
        } else {
            Ok(None)
        };
    }
}

pub struct ReadFileTool {
    pub config: ToolConfig,
    pub settings: ReadFileSettings,
}

#[async_trait]
impl HarnessTool for ReadFileTool {
    fn name(&self) -> &str {
        Self::NAME
    }

    fn description(&self) -> &str {
        "reads the specified file from the system. A limit defaults to 2000 lines, overwrite it within the limits. Use offset and multiple calls for more than 5000 lines.
        offset defaults to 0."
    }

    fn input_schema(&self) -> serde_json::Value {
        serde_json::json!({
            "type": "object",
            "properties": {
                "path": {
                    "type": "string",
                    "description": "path to the file to read. Path must include filename and extension"
                },
                "limit": {
                    "type": "integer",
                    "minimum": 1,
                    "maximum": 5000,
                    "description": "the max. number of lines to read."
                },
                "offset": {
                    "type": "integer",
                    "minimum": 0,
                    "description": "the offset to start reading lines at."
                }
            },
            "required": ["path"],
            "additionalProperties": false
        })
    }

    async fn execute(&self, arguments: serde_json::Value) -> Result<ToolOutput, ToolError> {
        let args_res: Result<ReadFileArgs, serde_json::Error> = serde_json::from_value(arguments);
        let args: ReadFileArgs;
        match args_res {
            Ok(a) => args = a,
            Err(e) => {
                return Ok(ToolOutput::Error(format!("Invalid arguments: {e}")));
            }
        }
        let path: &str = args.path.as_str();
        let file = match tokio::fs::File::open(path).await {
            Ok(f) => f,
            Err(_) => {
                return Ok(ToolOutput::Error(format!(
                    "file at path {} not found",
                    path
                )));
            }
        };

        let reader = BufReader::new(file);
        let mut lines = reader.lines();
        let offset = args.offset.unwrap_or(0);
        let limit = args.limit.unwrap_or(2000).clamp(1, 5000);
        let mut output = String::new();
        let mut current_line: u64 = 0;
        let mut taken: u64 = 0;
        while taken < limit && output.len() < MAX_BYTES as usize {
            match lines.next_line().await {
                Ok(Some(line)) => {
                    if current_line >= offset {
                        output.push_str(&line);
                        output.push('\n');
                        taken += 1;
                    }
                    current_line += 1;
                }
                Ok(None) => break,
                Err(e) => {
                    return match e.kind() {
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
                    };
                }
            }
        }
        let mut hint: Option<String> = None;
        if taken < limit {
            // byte limit is the problem
            hint = Some(format!(
                "file truncated due to byte limit. Continue reading with offset {current_line} to read more."
            ));
        } else {
            match lines.next_line().await {
                Ok(Some(_)) => {
                    hint = Some(format!(
                        "file truncated due to line limit. Continue reading with offset {current_line} to read more."
                    ));
                }
                Ok(None) => {}
                Err(e) => return Err(ToolError::Io(e)),
            }
        }
        if hint.is_some() {
            output.push_str(&format!("\n{}", hint.unwrap()));
        }
        Ok(ToolOutput::Text(output))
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
        let mut settings = ReadFileSettings::default();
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
                let settings_res = ReadFileSettings::from_toml(Some(raw.clone()))?;
                if settings_res.is_none() {
                    return Err(ConfigError::MissingConfigurationParameter {
                        param: String::from("read file settings"),
                    });
                }
                settings = settings_res.unwrap();
            }
        }
        Ok(Self { config, settings })
    }
}

impl ReadFileTool {
    pub const NAME: &'static str = "read_file";
}
