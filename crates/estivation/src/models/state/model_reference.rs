use std::{collections::HashMap, fmt};

use crate::models::config::internal_config_models::{InferenceProvider, Model};

/// Maps a model id to a provider id
pub struct ModelRef {
    pub provider: String,
    pub model: String,
}

impl ModelRef {
    pub fn parse(s: &str) -> Option<Self> {
        let (provider, model) = s.split_once(':')?;
        if provider.is_empty() || model.is_empty() {
            return None;
        }
        Some(Self {
            provider: provider.to_string(),
            model: model.to_string(),
        })
    }
}

impl fmt::Display for ModelRef {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}:{}", self.provider, self.model)
    }
}

pub struct ProviderModelCatalog {
    pub providers: Vec<InferenceProvider>,
    pub models: Vec<Model>,
    pub index: ProviderModelIndex,
}

pub struct ProviderModelIndex {
    pub by_provider: HashMap<String, Vec<String>>,
    pub provider_of: HashMap<String, Vec<String>>,
}
