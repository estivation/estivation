use std::collections::HashMap;

use thiserror::Error;

use crate::{
    api::api_connect::{ApiError, route_request},
    models::{
        config::internal_config_models::GatewayConfig,
        gateway_models::Gateway,
        session::{ModelOutput, ModelResponse, Turn},
        state::app_state::AppState,
    },
};

#[derive(Debug, Error, Clone)]
pub enum GatewayError {
    #[error("Error happened when communicating with the API. check for more information")]
    ApiError { error: ApiError },
}

impl Gateway {
    pub fn new(gateway_config: GatewayConfig) -> Self {
        Self {
            mapping_table: HashMap::new(),
            gateway_config: gateway_config,
        }
    }

    pub async fn send_prompt(
        &mut self,
        turn: &Turn,
        state: &AppState,
    ) -> Result<ModelResponse, GatewayError> {
        let censored_text = self.check_and_replace_values(turn.prompt.content.clone());
        let mut internal_turn = turn.clone();
        internal_turn.prompt.content = censored_text;
        let request_result: Result<Turn, ApiError> = route_request(internal_turn, &state).await;
        match request_result {
            Ok(mut turn) => {
                for output in &mut turn.model_responses {
                    for event in &mut output.output {
                        match event {
                            ModelOutput::Text { content } => {
                                *content = self.resubstitute_values(std::mem::take(content))
                            }
                            ModelOutput::Reasoning { content } => {
                                *content = self.resubstitute_values(std::mem::take(content))
                            }
                            // TODO(jd): check for tool call block does exactly
                            ModelOutput::ToolCall {
                                id,
                                tool_name,
                                arguments,
                                ..
                            } => {
                                // TODO: update
                                // for value in
                                //     tool.input_arguments.iter_mut().flat_map(|m| m.values_mut())
                                // {
                                //     *value = self.resubstitute_values(std::mem::take(value));
                                // }
                                // if let Some(output_text) = &mut tool.output {
                                //     *output_text =
                                //         self.resubstitute_values(std::mem::take(output_text))
                                // }
                            }
                        }
                    }
                }
                Ok(turn.model_responses.last().unwrap().clone())
            }
            Err(e) => Err(GatewayError::ApiError { error: e }),
        }
    }

    /// Takes any string of characters, searches secrets and private values,
    /// keeps track of the replaced values and returns the censored strings
    fn check_and_replace_values(&mut self, text: String) -> String {
        text // TODO(jd): implement method
    }

    fn resubstitute_values(&mut self, censored_text: String) -> String {
        censored_text // TODO(jd): implement method
    }
}
