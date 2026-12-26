pub mod ui;

use std::process::exit;
use std::sync::{Arc, Mutex};

use crossterm::style::Stylize;
use estivation::config::ConfigError;
use estivation::gateway::GatewayError;
use estivation::models::config::internal_config_models::ModelThinkingEffort;
use estivation::models::device_models::Device;
use estivation::models::session::{ModelOutput, ModelResponse, Session, Turn, UserPrompt};

use estivation::models::state::app_state::AppState;

use crate::ui::input::{self, InputBlock, InputResult};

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
                    for item in &response.output {
                        match item {
                            ModelOutput::Reasoning { content } => {
                                println!("{}", content.clone().dim().italic())
                            }
                            ModelOutput::Text { content } => println!("{}", content),
                            ModelOutput::ToolCall {
                                id,
                                tool_name,
                                arguments,
                            } => {
                                // TODO: work on tool call
                            }
                        }
                    }
                    if response
                        .output
                        .iter()
                        .all(|o| !matches!(o, ModelOutput::ToolCall { .. }))
                    {
                        session.lock().unwrap().turns.push(current_turn);
                        break;
                    }
                }
            }
        }
    }
}
