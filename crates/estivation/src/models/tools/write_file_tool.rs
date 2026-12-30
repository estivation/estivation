use async_trait::async_trait;
use serde::Deserialize;

use crate::{
    config::ConfigError,
    models::{
        config::{
            internal_config_models::{Classification, ToolConfig, ToolPermission, ToolPermissions},
            toml_config_models::TomlTool,
        },
        tools::{
            read_file_tool::ReadFileSettings,
            tool::{HarnessTool, HarnessToolSettings, ToolError, ToolOutput},
        },
    },
};

#[derive(Deserialize)]
pub struct WriteFileArgs {
    pub path: String,
    pub old_string: Option<String>,
    pub new_string: String,
}

#[derive(Default)]
pub struct WriteFileSettings {}

impl HarnessToolSettings for WriteFileSettings {
    fn from_toml(raw: Option<toml::Value>) -> Result<Option<Self>, ConfigError>
    where
        Self: Sized,
    {
        Ok(Some(WriteFileSettings {}))
    }
}

pub struct WriteFileTool {
    pub config: ToolConfig,
    pub settings: WriteFileSettings,
}

#[async_trait]
impl HarnessTool for WriteFileTool {
    fn name(&self) -> &str {
        Self::NAME
    }

    fn description(&self) -> &str {
        "writes a new file to the system, or edits one by replacing the old_string in the file with new_string."
    }

    fn input_schema(&self) -> serde_json::Value {
        serde_json::json!({
            "type": "object",
            "properties": {
                "path": {
                    "type": "string",
                    "description": "path to the file to be written. Complete path including filename and file extension (file type)."
                },
                "old_string": {
                    "type": "string",
                    "description": "the old string to replace in the file. Leave empty if you write a new file, only fill if you edit a file."
                },
                "new_string": {
                    "type": "string",
                    "description": "the new content to write to the file"
                }
            },
            "required": ["path", "new_string"],
            "additionalProperties": false
        })
    }

    async fn execute(&self, arguments: serde_json::Value) -> Result<ToolOutput, ToolError> {
        let args_res: Result<WriteFileArgs, serde_json::Error> = serde_json::from_value(arguments);
        let args: WriteFileArgs;
        match args_res {
            Ok(a) => args = a,
            Err(_) => return Ok(ToolOutput::Error(String::from("Invalid arguments"))),
        }
        let path: &str = args.path.as_str();
        return Err(ToolError::Unexpected(String::from(
            "write file not yet implemented",
        )));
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
        let mut settings: WriteFileSettings = WriteFileSettings::default();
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
                let settings_res = WriteFileSettings::from_toml(Some(raw.clone()))?;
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

impl WriteFileTool {
    pub const NAME: &'static str = "write_file";
}
