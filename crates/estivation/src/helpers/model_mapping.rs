use std::collections::HashMap;

use crate::models::{
    config::internal_config_models::{InferenceProvider, Model},
    state::model_reference::{ProviderModelCatalog, ProviderModelIndex},
};

pub fn build_catalog(
    models: &Vec<Model>,
    providers: &Vec<InferenceProvider>,
) -> ProviderModelCatalog {
    let mut by_provider: HashMap<String, Vec<String>> = HashMap::new();
    for model in models {
        by_provider
            .entry(model.provider.clone())
            .or_default()
            .push(model.id.clone());
    }

    let mut by_model: HashMap<String, Vec<String>> = HashMap::new();
    for model in models {
        by_model
            .entry(model.id.clone())
            .or_default()
            .push(model.provider.clone());
    }

    let index: ProviderModelIndex = ProviderModelIndex {
        by_provider: by_provider,
        provider_of: by_model,
    };
    ProviderModelCatalog {
        providers: providers.clone(),
        models: models.clone(),
        index: index,
    }
}
