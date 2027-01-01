use std::{collections::HashMap, fmt, path::PathBuf};

use serde::{Deserialize, Serialize};

use crate::{
    config::ConfigError,
    models::config::toml_config_models::{TomlPermissions, TomlTool},
};

// =======================
// Config
// =======================

#[derive(Debug, Serialize, Deserialize, Clone, PartialOrd, Ord, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Classification {
    Unkown,
    Public,
    Trusted,
    Local,
}

impl Classification {
    fn provider_rank(&self) -> u8 {
        match self {
            Classification::Unkown | Classification::Public => 1,
            Classification::Trusted => 2,
            Classification::Local => 3,
        }
    }

    fn tool_rank(&self) -> u8 {
        match self {
            Classification::Public => 1,
            Classification::Trusted => 2,
            Classification::Local | Classification::Unkown => 3,
        }
    }
}

pub fn tool_visible_for(provider: &Classification, tool: &Classification) -> bool {
    provider.provider_rank() >= tool.tool_rank()
}

pub struct Config {
    pub default_model: Model,
    pub routing: Option<RoutingConfig>,
    pub session: Option<SessionConfig>,
    pub providers: Vec<InferenceProvider>,
    pub models: Vec<Model>,
    pub gateway: GatewayConfig,
}

impl Config {
    pub fn try_new(
        mut default_model: Option<Model>,
        routing: Option<RoutingConfig>,
        mut session: Option<SessionConfig>,
        providers: Vec<InferenceProvider>,
        models: Vec<Model>,
        gateway: GatewayConfig,
    ) -> Result<Self, ConfigError> {
        // models && default_model
        if models.is_empty() {
            return Err(ConfigError::EmptyModelsList);
        } else if default_model.is_none() || !models.contains(&default_model.as_ref().unwrap()) {
            return Err(ConfigError::UnknownDefaultModel);
        } else if default_model.is_none() {
            default_model = Some(models.first().unwrap().clone())
        }

        // provider
        for model in &models {
            let provider = providers.iter().find(|p| p.id == model.provider);
            if provider.is_none() {
                return Err(ConfigError::UnknownProvider {
                    provider: model.provider.clone(),
                });
            }
        }

        // session
        if session.is_none() {
            let session_dir: PathBuf = dirs::home_dir().ok_or(ConfigError::NoHomeDir)?;
            session = Some(SessionConfig {
                persistence: true,
                session_dir: session_dir,
            })
        }
        return Ok(Self {
            default_model: default_model.unwrap(),
            routing: routing,
            session: session,
            providers: providers,
            models: models,
            gateway: gateway,
        });
    }
}

pub struct RoutingConfig {
    pub fallbacks: Option<Vec<Model>>,
    pub cost_caps: Option<RoutingCostCaps>,
}

impl RoutingConfig {
    pub fn new(fallbacks: Option<Vec<Model>>, cost_caps: Option<RoutingCostCaps>) -> Self {
        Self {
            fallbacks: fallbacks,
            cost_caps: cost_caps,
        }
    }
}

pub struct RoutingCostCaps {
    pub session: Option<f64>,
    pub day: Option<f64>,
    pub week: Option<f64>,
    pub month: Option<f64>,
}

pub struct SessionConfig {
    pub persistence: bool,
    pub session_dir: PathBuf,
}

// =======================
// Providers
// =======================

#[derive(Clone)]
pub struct InferenceProvider {
    pub id: String,
    pub display_name: Option<String>,
    pub base_url: String,
    pub api_style: ApiStyle,
    pub classification: Classification,
    pub key: Option<String>,
    pub headers: Option<HashMap<String, String>>,
    pub comment: Option<String>,
    pub enabled: bool,
}

#[derive(Serialize, Deserialize, Clone)]
#[serde(rename_all = "lowercase")]
pub enum ApiStyle {
    Responses,
}

impl InferenceProvider {
    pub fn new(
        id: String,
        display_name: Option<String>,
        base_url: String,
        api_style: ApiStyle,
        classification: Classification,
        key: Option<String>,
        headers: Option<HashMap<String, String>>,
        comment: Option<String>,
        enabled: Option<bool>,
    ) -> Self {
        Self {
            id: id,
            display_name: display_name,
            base_url: base_url,
            api_style: api_style,
            classification: classification,
            key: key,
            headers: headers,
            comment: comment,
            enabled: enabled.unwrap_or(true),
        }
    }
}

// =======================
// Models
// =======================

#[derive(PartialEq, Clone)]
pub struct Model {
    pub id: String,
    pub provider: String,
    pub display_name: Option<String>,
    pub capabilities: Option<Vec<ModelCapabilites>>,
    pub thinking_efforts: Option<Vec<ModelThinkingEffort>>,
    pub default_thinking: Option<ModelThinkingEffort>,
    pub context_window: u64,
    pub max_output_tokens: u64,
    pub compaction_threshold: u64,
    pub temperature: Option<f64>,
    pub top_p: Option<f64>,
    pub pricing: Option<ModelPricing>,
}

impl Model {
    pub fn new(
        id: String,
        provider: String,
        display_name: Option<String>,
        capabilities: Option<Vec<ModelCapabilites>>,
        thinking_efforts: Option<Vec<ModelThinkingEffort>>,
        default_thinking: Option<ModelThinkingEffort>,
        context_window: Option<u64>,
        max_output_tokens: Option<u64>,
        compaction_threshold: Option<u64>,
        temperature: Option<f64>,
        top_p: Option<f64>,
        pricing: Option<ModelPricing>,
    ) -> Self {
        let unwrapped_context_window = context_window.unwrap_or(32000);
        Self {
            id: id,
            provider: provider,
            display_name: display_name,
            capabilities: capabilities,
            thinking_efforts: thinking_efforts,
            default_thinking: default_thinking,
            context_window: unwrapped_context_window,
            max_output_tokens: max_output_tokens.unwrap_or(4096),
            compaction_threshold: compaction_threshold
                .unwrap_or((unwrapped_context_window as f64 * 0.8) as u64),
            temperature: temperature,
            top_p: top_p,
            pricing: pricing,
        }
    }
}

impl fmt::Display for Model {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}:{}", self.provider, self.id)
    }
}

#[derive(PartialEq, Clone)]
pub struct ModelPricing {
    pub input_price: Option<f64>,
    pub output_price: Option<f64>,
    pub cached_input_price: Option<f64>,
}

#[derive(PartialEq, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ModelCapabilites {
    Text,
    Vision,
    ToolCalling,
    StructuredOutput,
    Reasoning,
}

#[derive(PartialEq, Clone, Serialize, Deserialize, Debug)]
#[serde(rename_all = "lowercase")]
pub enum ModelThinkingEffort {
    Off,
    Low,
    Medium,
    High,
    XHigh,
    Max,
    Ultra,
}

// https://stackoverflow.com/questions/32710187/how-do-i-get-an-enum-as-a-string
//https://stackoverflow.com/a/32712140
impl fmt::Display for ModelThinkingEffort {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{:?}", self)
    }
}

// =======================
// Tools
// =======================

pub struct ToolConfig {
    pub classification: Classification,
    pub default_permission: ToolPermission,
    pub permissions: Option<ToolPermissions>,
}

impl ToolConfig {
    pub fn new(
        classification: Option<Classification>,
        default_permission: Option<ToolPermission>,
        permissions: Option<ToolPermissions>,
    ) -> Self {
        Self {
            classification: classification.unwrap_or(Classification::Unkown),
            default_permission: default_permission.unwrap_or(ToolPermission::Ask),
            permissions: permissions,
        }
    }

    pub fn from_toml(toml: Option<TomlTool>) -> Option<Self> {
        return if toml.is_none() {
            None
        } else {
            let t = toml.unwrap();
            Some(Self {
                classification: t.classification.unwrap_or(Classification::Unkown),
                default_permission: t.default_permission.unwrap_or(ToolPermission::Ask),
                permissions: None,
            })
        };
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum ToolPermission {
    Never,
    Ask,
    Always,
}

pub struct ToolPermissions {
    pub public: Option<ToolPermission>,
    pub trusted: Option<ToolPermission>,
    pub local: Option<ToolPermission>,
}

impl ToolPermissions {
    pub fn new(
        public: Option<ToolPermission>,
        trusted: Option<ToolPermission>,
        local: Option<ToolPermission>,
    ) -> Self {
        Self {
            public: public,
            trusted: trusted,
            local: local,
        }
    }

    pub fn from_toml(toml: Option<TomlPermissions>) -> Option<Self> {
        return if toml.is_none() {
            None
        } else {
            let t = toml.unwrap();
            Some(Self {
                public: t.public,
                trusted: t.trusted,
                local: t.local,
            })
        };
    }
}

// =======================
// Gateway
// =======================

#[derive(Clone)]
pub struct GatewayConfig {
    pub mode: GatewayMode,
    pub exclude_from_redaction: Option<Vec<String>>,
    pub custom_patterns: Option<Vec<GatewayCustomPattern>>,
    pub allowlist: Option<Vec<String>>,
    pub redact_paths: bool,
    pub redact_email: bool,
    pub redact_phone_number: bool,
    pub llm: Option<GatewayGateLlm>,
}

impl GatewayConfig {
    pub fn new(
        mode: Option<GatewayMode>,
        exclude_from_redaction: Option<Vec<String>>,
        custom_patterns: Option<Vec<GatewayCustomPattern>>,
        allowlist: Option<Vec<String>>,
        redact_paths: Option<bool>,
        redact_email: Option<bool>,
        redact_phone_number: Option<bool>,
        llm: Option<GatewayGateLlm>,
    ) -> Self {
        Self {
            mode: mode.unwrap_or(GatewayMode::Regex),
            exclude_from_redaction: exclude_from_redaction,
            custom_patterns: custom_patterns,
            allowlist: allowlist,
            redact_paths: redact_paths.unwrap_or(true),
            redact_email: redact_email.unwrap_or(true),
            redact_phone_number: redact_phone_number.unwrap_or(true),
            llm: llm,
        }
    }

    pub fn from_nothing() -> Self {
        Self::new(None, None, None, None, None, None, None, None)
    }
}

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(rename_all = "lowercase")]
pub enum GatewayMode {
    Off,
    Regex,
    Llm,
}

//https://stackoverflow.com/questions/32710187/how-do-i-get-an-enum-as-a-string
//https://stackoverflow.com/a/32712140
impl fmt::Display for GatewayMode {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{:?}", self)
    }
}
#[derive(Serialize, Deserialize, Clone)]
#[serde(deny_unknown_fields)]
pub struct GatewayCustomPattern {
    pub pattern: String,
    pub replacement: String,
}

#[derive(Clone)]
pub struct GatewayGateLlm {
    pub model: Option<Model>,
}
