use uuid::Uuid;

use crate::{
    helpers::time_helpers::get_current_time_as_secs,
    models::{
        api::responses_api_models::{
            ResponsesResponseOutputItem, ResponsesResponseOutputItemContent, ResponsesResponseUsage,
        },
        config::internal_config_models::ModelThinkingEffort,
        device_models::Device,
    },
};

pub struct Session {
    pub id: Uuid,
    pub title: Option<String>,
    pub developer_instructions: String,
    pub created_at: u64,
    pub last_edited_at: u64,
    pub turns: Vec<Turn>,
    pub context_window_used: u64,
}

impl Session {
    pub fn new(developer_instructions: String, title: Option<String>) -> Self {
        let now = get_current_time_as_secs();
        Self {
            id: Uuid::new_v4(),
            title: title,
            developer_instructions: developer_instructions,
            created_at: now,
            last_edited_at: now,
            turns: vec![],
            context_window_used: 0,
        }
    }
}

/// A single turn in this session.
/// A turn consists of a user input and the complete model response
/// mapped by multiple requests to the server and responses from the model.
/// A new turn is started with a new user prompt.
///
/// The model is stored as provider:model string
#[derive(Clone)]
pub struct Turn {
    pub id: Uuid,
    // pub checkpoint_marker: Option<String>,
    pub prompt: UserPrompt,
    pub model: String,
    pub reasoning_effort: ModelThinkingEffort,
    pub model_responses: Vec<ModelResponse>,
}

impl Turn {
    pub fn new(prompt: UserPrompt, model: String, reasoning_effort: ModelThinkingEffort) -> Self {
        Self {
            id: Uuid::new_v4(),
            prompt: prompt,
            model: model,
            reasoning_effort: reasoning_effort,
            model_responses: vec![],
        }
    }
}

#[derive(Clone)]
pub struct UserPrompt {
    pub content: String,
    pub sent_at: u64,
    pub device: Device,
}

impl UserPrompt {
    pub fn new(content: String, device: Device) -> Self {
        Self {
            content: content,
            sent_at: get_current_time_as_secs(),
            device: device,
        }
    }
}

#[derive(Clone)]
pub struct ModelResponse {
    pub error: Option<String>,
    pub id: String,
    pub output: Vec<ModelOutput>,
    pub usage: ModelUsage,
}

impl ModelResponse {
    pub fn from_responses_response_output_items(
        id: String,
        responses_items: Vec<ResponsesResponseOutputItem>,
        usage: ResponsesResponseUsage,
    ) -> Self {
        let mut events: Vec<ModelOutput> = vec![];
        for item in responses_items {
            match item {
                ResponsesResponseOutputItem::Message {
                    id,
                    phase,
                    role,
                    status,
                    content,
                } => {
                    let mut local_content: Vec<String> = vec![];
                    for c in content {
                        match c {
                            ResponsesResponseOutputItemContent::OutputRefusal { refusal } => {
                                // currently ignore
                            }
                            ResponsesResponseOutputItemContent::OutputText {
                                text,
                                annotations,
                            } => local_content.push(text),
                        }
                    }
                    events.push(ModelOutput::Text {
                        content: local_content.join("\n\n"),
                    })
                }
                ResponsesResponseOutputItem::Reasoning {
                    content,
                    encrypted_content,
                    id,
                    status,
                    summary,
                } => events.push(ModelOutput::Reasoning {
                    content: content
                        .iter()
                        .map(|c| c.text.clone())
                        .collect::<Vec<_>>()
                        .join(""),
                }),
                ResponsesResponseOutputItem::FunctionCall {
                    arguments,
                    is_async,
                    call_id,
                    caller,
                    id,
                    name,
                    namespace,
                    status,
                } => events.push(ModelOutput::ToolCall {
                    id: call_id,
                    tool_name: name,
                    arguments: Some(arguments),
                    result: None,
                }),
            }
        }
        let u: ModelUsage = ModelUsage::from_responses_usage(usage);
        Self {
            error: None,
            id: id,
            output: events,
            usage: u,
        }
    }
}

#[derive(Clone)]
pub struct ModelUsage {
    pub input_tokens: u64,
    pub input_cache_write_tokens: u64,
    pub input_cached_tokens: u64,
    pub output_tokens: u64,
    pub output_reasoning_tokens: u64,
}

impl ModelUsage {
    pub fn from_responses_usage(usage: ResponsesResponseUsage) -> Self {
        Self {
            input_tokens: usage.input_tokens,
            input_cache_write_tokens: usage.input_tokens_details.cache_write_tokens,
            input_cached_tokens: usage.input_tokens_details.cache_write_tokens,
            output_tokens: usage.output_tokens,
            output_reasoning_tokens: usage.output_tokens_details.reasoning_tokens,
        }
    }
}

#[derive(Clone)]
pub enum ModelOutput {
    Text {
        content: String,
    },
    ToolCall {
        id: String,
        tool_name: String,
        arguments: Option<String>,
        result: Option<ToolCallResult>,
    },
    Reasoning {
        content: String,
    },
}

#[derive(Clone)]
pub struct ToolCallResult {
    pub content: String,
    pub is_error: bool,
}
