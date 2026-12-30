use reqwest::RequestBuilder;
use thiserror::Error;

use crate::{
    api::responses_api::{build_responses_api_request, send_responses_request},
    config::{self, ConfigError},
    models::{
        api::responses_api_models::{ResponsesRequest, ResponsesResponse},
        config::internal_config_models::InferenceProvider,
        session::{ModelResponse, Turn},
        state::{app_state::AppState, model_reference::ModelRef},
    },
};

#[derive(Debug, Error, Clone)]
pub enum ApiError {
    #[error("Error in the configuration, see params for more information")]
    ConfigError { error: ConfigError },
    #[error("Request to API failed")]
    RequestFailed,
    #[error("Response body cannot be parsed")]
    ErrorParsingResponseBody,
}

pub async fn get_model_list(provider: &InferenceProvider) -> Result<String, ApiError> {
    let client = reqwest::Client::new();
    let base_url: String = provider.base_url.clone();
    let request_builder: RequestBuilder;
    if provider.key.is_some() {
        let api_key_response = config::get_api_key(provider.key.clone().unwrap());
        if api_key_response.is_err() {
            return Err(ApiError::ConfigError {
                error: api_key_response.err().unwrap(),
            });
        }
        let api_key: String = api_key_response.unwrap();
        request_builder = client
            .get(format!("{base_url}/models"))
            .bearer_auth(api_key);
    } else {
        request_builder = client.get(format!("{base_url}/models"));
    }
    let body = request_builder.send().await;
    if let Err(e) = body {
        eprintln!("Request failed: {e}");
        return Err(ApiError::RequestFailed);
    }
    let body_reponse = body.unwrap();
    let text_wrapped = body_reponse.text().await;
    if text_wrapped.is_err() {
        return Err(ApiError::ErrorParsingResponseBody);
    }
    let text = text_wrapped.unwrap();
    return Ok(text);
}

pub async fn route_request(turn: Turn, state: &AppState) -> Result<Turn, ApiError> {
    // Somehow decide on what API format to use (as for v0.1 hardcoding mistral responses)
    let request: ResponsesRequest = {
        let session = state
            .active_session
            .as_ref()
            .ok_or(ApiError::RequestFailed)?
            .lock()
            .map_err(|_| ApiError::RequestFailed)?;
        build_responses_api_request(&session, &turn, state)
    };
    let model_ref_for_provider =
        ModelRef::parse(turn.model.as_str()).ok_or(ApiError::RequestFailed)?;
    let responses_response_result: Result<ResponsesResponse, ApiError> =
        send_responses_request(request, state, model_ref_for_provider.provider).await;
    match responses_response_result {
        Ok(responses_response) => {
            let mut latest_turn = turn.clone();
            latest_turn
                .model_responses
                .push(ModelResponse::from_responses_response_output_items(
                    responses_response.id,
                    responses_response.output,
                    responses_response.usage.clone(),
                ));
            Ok(latest_turn)
        }
        Err(_) => Err(ApiError::RequestFailed),
    }
}
