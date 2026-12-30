use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
};

use crate::{
    config::{ConfigError, load_config},
    filesystem::load_tools_toml_file,
    helpers::model_mapping::build_catalog,
    models::{
        config::internal_config_models::{Config, ModelThinkingEffort},
        gateway_models::Gateway,
        session::Session,
        state::model_reference::ProviderModelCatalog,
        tools::{get_all_tools, tool::HarnessTool},
    },
    prompts,
};

pub struct AppState {
    pub catalog: Arc<ProviderModelCatalog>,
    pub active_session: Option<Arc<Mutex<Session>>>,
    pub active_model_id: String,
    pub active_reasoning: Option<ModelThinkingEffort>,
    pub gateway: Mutex<Gateway>,
    pub config: Config,
    pub tools: HashMap<String, Box<dyn HarnessTool>>,
    pub developer_instuctions: String,
}

impl AppState {
    pub fn try_new() -> Result<Self, ConfigError> {
        let config_result = load_config();
        let tools_file = load_tools_toml_file();
        match tools_file {
            Ok(f) => {
                let tools = get_all_tools(&f.tools);
                match tools {
                    Ok(t) => match config_result {
                        Ok(config) => {
                            let catalog = build_catalog(&config.models, &config.providers);
                            Ok(Self {
                                catalog: Arc::new(catalog),
                                active_session: None,
                                active_model_id: config.default_model.id.clone(),
                                active_reasoning: config.default_model.default_thinking.clone(),
                                gateway: Mutex::new(Gateway::new(config.gateway.clone())),
                                config: config,
                                tools: t,
                                developer_instuctions: prompts::DEFAULT_SYSTEM_PROMPT.to_string(),
                            })
                        }
                        Err(e) => Err(e),
                    },
                    Err(e) => Err(e),
                }
            }
            Err(e) => return Err(ConfigError::Io { fs_error: e }),
        }
    }
}
