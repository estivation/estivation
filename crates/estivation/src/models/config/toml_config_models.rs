use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use crate::models::config::internal_config_models::{
    ApiStyle, Classification, GatewayCustomPattern, GatewayMode, ModelCapabilites,
    ModelThinkingEffort, ToolPermission,
};

// =======================
// config.toml
// =======================

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TomlConfigFile {
    pub default_model: Option<String>,
    pub routing: Option<TomlConfigRouting>,
    pub session: Option<TomlConfigSession>,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TomlConfigRouting {
    pub fallbacks: Option<Vec<String>>,
    pub cost_caps: Option<TomlConfigRoutingCostCaps>,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TomlConfigRoutingCostCaps {
    pub session: Option<f64>,
    pub day: Option<f64>,
    pub week: Option<f64>,
    pub month: Option<f64>,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TomlConfigSession {
    pub persistence: Option<bool>,
    pub session_dir: Option<String>,
}

// =======================
// providers.toml
// =======================

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TomlProviderFile {
    pub providers: Vec<TomlProvider>,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TomlProvider {
    pub id: String,
    pub display_name: Option<String>,
    pub base_url: String,
    pub api_style: ApiStyle,
    pub classification: Classification,
    pub key: Option<String>,
    pub headers: Option<HashMap<String, String>>,
    pub comment: Option<String>,
    pub enabled: Option<bool>,
}

// =======================
// models.toml
// =======================

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TomlModelsFile {
    pub models: Vec<TomlModel>,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TomlModel {
    pub id: String,
    pub provider: String,
    pub display_name: Option<String>,
    pub capabilities: Option<Vec<ModelCapabilites>>,
    pub thinking_efforts: Option<Vec<ModelThinkingEffort>>,
    pub default_thinking: Option<ModelThinkingEffort>,
    pub context_window: Option<u64>,
    pub max_output_tokens: Option<u64>,
    pub compaction_threshold: Option<u64>,
    pub temperature: Option<f64>,
    pub top_p: Option<f64>,
    pub pricing: Option<TomlModelPricing>,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TomlModelPricing {
    pub input_price: Option<f64>,
    pub output_price: Option<f64>,
    pub cached_input_price: Option<f64>,
}

// =======================
// tools.toml
// =======================

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TomlToolsFile {
    pub tools: HashMap<String, TomlTool>,
}

#[derive(Serialize, Deserialize, Clone)]
#[serde(deny_unknown_fields)]
pub struct TomlTool {
    pub classification: Option<Classification>,
    pub default_permission: Option<ToolPermission>,
    pub permissions: Option<TomlPermissions>,
    pub config: Option<toml::Value>,
}

#[derive(Serialize, Deserialize, Clone)]
#[serde(deny_unknown_fields)]
pub struct TomlPermissions {
    pub public: Option<ToolPermission>,
    pub trusted: Option<ToolPermission>,
    pub local: Option<ToolPermission>,
}

// =======================
// gateway.toml
// =======================

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TomlGatewayFile {
    pub gate: Option<TomlGatewayGate>,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TomlGatewayGate {
    pub mode: Option<GatewayMode>,
    pub exclude_from_redaction: Option<Vec<String>>,
    pub custom_patterns: Option<Vec<GatewayCustomPattern>>,
    pub allowlist: Option<Vec<String>>,
    pub redact_paths: Option<bool>,
    pub redact_email: Option<bool>,
    pub redact_phone_number: Option<bool>,
    pub llm: Option<TomlGatewayGateLlm>,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TomlGatewayGateLlm {
    pub model: Option<String>,
}
