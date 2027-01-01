use std::collections::HashMap;

use thiserror::Error;

use crate::{
    filesystem::{FilesystemError, load_toml_file},
    models::{
        config::{
            internal_config_models::{
                Config, GatewayConfig, GatewayGateLlm, InferenceProvider, Model, ModelPricing,
                RoutingConfig, SessionConfig, ToolConfig, ToolPermissions,
            },
            toml_config_models::{
                TomlConfigFile, TomlGatewayFile, TomlModelsFile, TomlProviderFile, TomlToolsFile,
            },
        },
        state::model_reference::ModelRef,
    },
};

#[derive(Debug, Error, Clone)]
pub enum ConfigError {
    #[error("No API Key found in environment")]
    MissingApiKey,
    #[error("No base url provided for this provider")]
    MissingBaseUrl,
    #[error("Default model not definied in models")]
    UnknownDefaultModel,
    #[error("unknown provider referenced. Please check providers.toml for typos")]
    UnknownProvider { provider: String },
    #[error("no models defined in models.toml")]
    EmptyModelsList,
    #[error("File path not found")]
    UnknownFilePath,
    #[error("unknown identifier")]
    UnknownIdentifier,
    #[error("no home directory could be found")]
    NoHomeDir,
    #[error("no config file name specified")]
    NoConfigFileName,
    #[error("IO error")]
    Io { fs_error: FilesystemError },
    #[error("Invalid configuration")]
    InvalidConfig { file: String },
    #[error("Not yet supported configuration value. Drop by later to use this configuration")]
    NotYetSupportedConfigValue,
    #[error("Missing configuration parameter. See information for more")]
    MissingConfigurationParameter { param: String },
}

pub fn get_api_key(key_identifier: String) -> Result<String, ConfigError> {
    let splitted = key_identifier
        .split_once(":")
        .ok_or(ConfigError::UnknownIdentifier)?;
    let api_key: String;
    match splitted.0 {
        "keyring" => return Err(ConfigError::NotYetSupportedConfigValue),
        "env" => {
            let a = std::env::var(splitted.1);
            match a {
                Ok(key) => api_key = key,
                Err(_) => return Err(ConfigError::MissingApiKey),
            }
        }
        "textfile" => return Err(ConfigError::NotYetSupportedConfigValue),
        _ => return Err(ConfigError::UnknownIdentifier),
    }
    return Ok(api_key);
}

/// Loads the config from the specified
/// config files (in ~/.estivation/config/*).
/// The files are:
/// - ~/.estivation/config/config.toml
/// - ~/.estivation/config/providers.toml
/// - ~/.estivation/config/models.toml
/// - ~/.estivation/config/gateway.toml
///
/// It returns a config or a ConfigError
pub fn load_config() -> Result<Config, ConfigError> {
    let home_dir = dirs::home_dir().ok_or(ConfigError::NoHomeDir)?;

    // config.toml
    let config_file_res = load_toml_file::<TomlConfigFile>(
        &home_dir
            .join(".estivation")
            .join("config")
            .join("config.toml"),
    );
    let config_file: TomlConfigFile;
    match config_file_res {
        Ok(config) => {
            if config.is_some() {
                config_file = config.unwrap();
            } else {
                return Err(ConfigError::InvalidConfig {
                    file: "config.toml".to_string(),
                });
            }
        }
        Err(e) => return Err(ConfigError::Io { fs_error: e }),
    }

    // providers.toml
    let provider_file_res = load_toml_file::<TomlProviderFile>(
        &home_dir
            .join(".estivation")
            .join("config")
            .join("providers.toml"),
    );
    let provider_file: TomlProviderFile;
    match provider_file_res {
        Ok(providers) => {
            if providers.is_some() {
                provider_file = providers.unwrap();
            } else {
                return Err(ConfigError::InvalidConfig {
                    file: "providers.toml".to_string(),
                });
            }
        }
        Err(e) => return Err(ConfigError::Io { fs_error: e }),
    }
    let mut provider_list: Vec<InferenceProvider> = vec![];
    for provider in provider_file.providers {
        provider_list.push(InferenceProvider::new(
            provider.id,
            provider.display_name,
            provider.base_url,
            provider.api_style,
            provider.classification,
            provider.key,
            provider.headers,
            provider.comment,
            provider.enabled,
        ));
    }

    // models.toml
    let models_file_res = load_toml_file::<TomlModelsFile>(
        &home_dir
            .join(".estivation")
            .join("config")
            .join("models.toml"),
    );
    let models_file: TomlModelsFile;
    match models_file_res {
        Ok(models) => {
            if models.is_some() {
                models_file = models.unwrap();
            } else {
                return Err(ConfigError::InvalidConfig {
                    file: "models.toml".to_string(),
                });
            }
        }
        Err(e) => return Err(ConfigError::Io { fs_error: e }),
    }
    let mut models_list: Vec<Model> = vec![];
    for model in models_file.models {
        let unwrapped_model_pricing: Option<ModelPricing>;
        if model.pricing.is_some() {
            let model_pricing: ModelPricing = ModelPricing {
                input_price: model.pricing.as_ref().unwrap().input_price,
                output_price: model.pricing.as_ref().unwrap().output_price,
                cached_input_price: model.pricing.as_ref().unwrap().cached_input_price,
            };
            unwrapped_model_pricing = Some(model_pricing);
        } else {
            unwrapped_model_pricing = None;
        }
        models_list.push(Model::new(
            model.id,
            model.provider,
            model.display_name,
            model.capabilities,
            model.thinking_efforts,
            model.default_thinking,
            model.context_window,
            model.max_output_tokens,
            model.compaction_threshold,
            model.temperature,
            model.top_p,
            unwrapped_model_pricing,
        ))
    }

    // tools.toml
    let tools_file_res = load_toml_file::<TomlToolsFile>(
        &home_dir
            .join(".estivation")
            .join("config")
            .join("tools.toml"),
    );
    let tools_file: TomlToolsFile;
    match tools_file_res {
        Ok(tools) => {
            if tools.is_some() {
                tools_file = tools.unwrap();
            } else {
                return Err(ConfigError::InvalidConfig {
                    file: "tools.toml".to_string(),
                });
            }
        }
        Err(e) => return Err(ConfigError::Io { fs_error: e }),
    }
    let mut tools_map: HashMap<String, ToolConfig> = HashMap::new();
    for tool in tools_file.tools {
        tools_map.insert(
            tool.0,
            ToolConfig::new(
                tool.1.classification,
                tool.1.default_permission,
                ToolPermissions::from_toml(tool.1.permissions),
            ),
        );
    }
    // gateway.toml
    let gateway_file_res = load_toml_file::<TomlGatewayFile>(
        &home_dir
            .join(".estivation")
            .join("config")
            .join("gateway.toml"),
    );
    let gateway_file: TomlGatewayFile;
    match gateway_file_res {
        Ok(gateway) => {
            if gateway.is_some() {
                gateway_file = gateway.unwrap();
            } else {
                return Err(ConfigError::InvalidConfig {
                    file: "gateway.toml".to_string(),
                });
            }
        }
        Err(e) => return Err(ConfigError::Io { fs_error: e }),
    }
    let gateway: GatewayConfig;
    if gateway_file.gate.is_some() {
        let gate = gateway_file.gate.unwrap();
        let llm: Option<GatewayGateLlm>;
        if gate.llm.is_some() {
            llm = None; // TODO: update with correct implementation
        // llm = Some(GatewayGateLlm { model: () })
        } else {
            llm = None;
        }
        gateway = GatewayConfig::new(
            gate.mode,
            gate.exclude_from_redaction,
            gate.custom_patterns,
            gate.allowlist,
            gate.redact_paths,
            gate.redact_email,
            gate.redact_phone_number,
            llm,
        );
    } else {
        gateway = GatewayConfig::from_nothing();
    }

    //config
    if models_list.is_empty() {
        return Err(ConfigError::EmptyModelsList);
    }
    let default_model: Model;
    if config_file.default_model.is_none() {
        default_model = models_list.first().unwrap().clone();
    } else {
        let wanted = config_file.default_model.unwrap();
        let model_ref = ModelRef::parse(&wanted).ok_or(ConfigError::UnknownDefaultModel)?;
        default_model = models_list
            .iter()
            .find(|m| m.provider == model_ref.provider && m.id == model_ref.model)
            .ok_or(ConfigError::UnknownDefaultModel)?
            .clone();
    }
    let routing: Option<RoutingConfig>;
    if config_file.routing.is_none() {
        routing = None;
    } else {
        routing = None;
        // TODO: implement routing from config
    }

    let session: Option<SessionConfig>;
    if config_file.session.is_none() {
        session = None;
    } else {
        session = None;
    }
    let config_res = Config::try_new(
        Some(default_model),
        routing,
        session,
        provider_list,
        models_list,
        gateway,
    );
    let config: Config;
    match config_res {
        Ok(c) => config = c,
        Err(e) => return Err(e),
    }
    return Ok(config);
}
