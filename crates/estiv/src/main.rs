pub mod ui;

use std::process::exit;
use std::sync::{Arc, Mutex};

use crossterm::style::Stylize;
use estivation::config::ConfigError;
use estivation::gateway::GatewayError;
use estivation::models::config::internal_config_models::ModelThinkingEffort;
use estivation::models::device_models::Device;
use estivation::models::session::{
    ModelOutput, ModelResponse, Session, ToolCallResult, Turn, UserPrompt,
};

use estivation::models::state::app_state::AppState;
use estivation::models::tools::tool::{ToolError, ToolOutput};

use crate::ui::input::{self, InputBlock, InputResult};
use crate::ui::tool_permission_renderer::{PermissionDecision, ask_permission};

#[tokio::main]
async fn main() {
    let state_result: Result<AppState, ConfigError> = AppState::try_new();
    let mut app_state: AppState;
    match state_result {
        Ok(state) => app_state = state,
        Err(e) => {
            eprintln!("Error while loading config, {}", e.to_string());
            exit(1);
        }
    }
    let mut block: InputBlock;
    loop {
        block = InputBlock::new(input::PromptState {
            model: app_state.active_model_id.clone(),
            reasoning: app_state
                .active_reasoning
                .clone()
                .unwrap_or(ModelThinkingEffort::Off)
                .to_string(),
            gateway_status: app_state.config.gateway.mode.to_string(),
        });
        match block.read() {
            InputResult::Exit => break,
            InputResult::Command(_) => {
                println!("Commands are currently not supported");
                break;
            } // TODO(jd): Update command handling
            InputResult::Prompt(prompt) => {
                let session = app_state
                    .active_session
                    .get_or_insert_with(|| {
                        Arc::new(Mutex::new(Session::new(
                            "".to_string(),
                            Some("".to_string()),
                        )))
                    })
                    .clone();
                let (model, reasoning_effort) = {
                    let session_data = session.lock().unwrap();
                    let index = session_data.turns.len();
                    if index == 0 {
                        (
                            app_state.config.default_model.to_string(),
                            app_state
                                .config
                                .default_model
                                .default_thinking
                                .clone()
                                .unwrap_or(ModelThinkingEffort::Off),
                        )
                    } else {
                        let previous_turn = &session_data.turns[index - 1];
                        (
                            previous_turn.model.clone(),
                            previous_turn.reasoning_effort.clone(),
                        )
                    }
                };
                let mut current_turn: Turn = Turn::new(
                    UserPrompt::new(prompt, Device::new(Some(String::from("mac")))),
                    model,
                    reasoning_effort,
                );
                loop {
                    let response_res: Result<ModelResponse, GatewayError> = app_state
                        .gateway
                        .lock()
                        .unwrap()
                        .send_prompt(&current_turn, &app_state)
                        .await;
                    if response_res.is_err() {
                        eprintln!(
                            "error arose while communicating with api: {}",
                            response_res.clone().err().clone().unwrap()
                        );
                        break;
                    }
                    let response = response_res.unwrap();
                    current_turn.model_responses.push(response.clone());
                    let stored = current_turn.model_responses.last_mut().unwrap();
                    for item in &mut stored.output {
                        match item {
                            ModelOutput::Reasoning { content } => {
                                println!("{}", content.clone().dim().italic())
                            }
                            ModelOutput::Text { content } => println!("{}", content),
                            ModelOutput::ToolCall {
                                id,
                                tool_name,
                                arguments,
                                result,
                            } => {
                                if result.is_some() {
                                    eprintln!(
                                        "This canot happen. A tool call cannot come back with a result already filled in"
                                    );
                                    break;
                                }
                                let permission = ask_permission(tool_name, arguments.as_deref());
                                let args: serde_json::Value;
                                if arguments.is_none() {
                                    args = serde_json::Value::Null;
                                } else {
                                    args = serde_json::from_str(arguments.as_deref().unwrap())
                                        .unwrap_or(serde_json::Value::Null);
                                }
                                match permission {
                                    PermissionDecision::Deny => {
                                        *result = Some(ToolCallResult {
                                            content: String::from(
                                                "The user denied this tool call. Do not retry it.",
                                            ),
                                            is_error: true,
                                        });
                                    }
                                    PermissionDecision::AllowOnce
                                    | PermissionDecision::AllowAlways => {
                                        let tool_find_res = app_state.tools.get(tool_name);
                                        let tool_result: Result<ToolOutput, ToolError>;
                                        match tool_find_res {
                                            Some(tool) => tool_result = tool.execute(args).await,
                                            None => {
                                                eprintln!("tool could not be found");
                                                break;
                                            }
                                        };
                                        match tool_result {
                                            Ok(res) => match res {
                                                ToolOutput::Error(e) => {
                                                    eprintln!(
                                                        "{}",
                                                        format!("error executing tool, model will retry: {e}").dim().red()
                                                    );
                                                    *result = Some(ToolCallResult {
                                                        content: e,
                                                        is_error: true,
                                                    });
                                                }
                                                ToolOutput::Json(j) => {
                                                    *result = Some(ToolCallResult {
                                                        content: j.to_string(),
                                                        is_error: false,
                                                    })
                                                }
                                                ToolOutput::Text(t) => {
                                                    println!("{}", t.clone().dim());
                                                    *result = Some(ToolCallResult {
                                                        content: t,
                                                        is_error: false,
                                                    })
                                                }
                                            },
                                            Err(e) => {
                                                eprintln!("error while executing tool: {}", e)
                                            }
                                        }
                                    } // PermissionDecision::AllowAlways => {} // Currently handled as allow once
                                }
                            }
                        }
                    }
                    // Decide on the updated turn, not on the clone from before
                    // tool execution. Only continue if the last response had
                    // tool calls AND every call in the turn was answered.
                    // Unanswered calls (harness errors) abort the turn instead
                    // of sending an unanswered function_call back to the API.
                    let last_has_call = current_turn
                        .model_responses
                        .last()
                        .unwrap()
                        .output
                        .iter()
                        .any(|o| matches!(o, ModelOutput::ToolCall { .. }));
                    let all_answered = current_turn.model_responses.iter().all(|r| {
                        r.output
                            .iter()
                            .all(|o| !matches!(o, ModelOutput::ToolCall { result: None, .. }))
                    });
                    if !last_has_call || !all_answered {
                        session.lock().unwrap().turns.push(current_turn);
                        break;
                    }
                }
            }
        }
    }
}
