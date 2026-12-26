use reqwest::RequestBuilder;

use crate::{
    api::api_connect::ApiError,
    models::{
        api::responses_api_models::{
            ResponsesChatMessage, ResponsesChatMessageRole, ResponsesReasoning, ResponsesRequest,
            ResponsesResponse,
        },
        config::internal_config_models::InferenceProvider,
        session::{ModelOutput, Session, Turn},
        state::{app_state::AppState, model_reference::ModelRef},
    },
};

use crate::config::get_api_key;

pub fn build_responses_api_request(session: &Session, current_turn: &Turn) -> ResponsesRequest {
    let mut input: Vec<ResponsesChatMessage> = vec![];
    for turn in &session.turns {
        input.push(ResponsesChatMessage {
            role: ResponsesChatMessageRole::User,
            content: turn.prompt.content.clone(),
        });
        for output in &turn.model_responses {
            for event in &output.output {
                // TODO(jd): How is this best displayed in text for the agent so the agent knows that those are tools calls?
                input.push(ResponsesChatMessage {
                    role: ResponsesChatMessageRole::Assistant,
                    content: match event {
                        ModelOutput::Text { content } => content.clone(),
                        ModelOutput::Reasoning { content } => content.clone(),
                        ModelOutput::ToolCall {
                            id,
                            tool_name,
                            arguments,
                        } => {
                            format!("tool call for tool {} should not happen", tool_name)
                        }
                    },
                });
            }
        }
    }
    input.push(ResponsesChatMessage {
        role: ResponsesChatMessageRole::User,
        content: current_turn.prompt.content.clone(),
    });
    let model_ref = ModelRef::parse(&current_turn.model.clone());
    if model_ref.is_none() {
        panic!("This should never happen");
    }
    ResponsesRequest::new(
        input,
        model_ref.unwrap().model,
        ResponsesReasoning::new(current_turn.reasoning_effort.clone()),
        vec![],
    )
}

pub async fn send_responses_request(
    request: ResponsesRequest,
    state: &AppState,
    provider: String,
) -> Result<ResponsesResponse, ApiError> {
    let client = reqwest::Client::new();
    let inference_provider: &InferenceProvider = state
        .catalog
        .providers
        .iter()
        .find(|p| p.id == provider)
        .ok_or(ApiError::RequestFailed)?;
    let base_url = inference_provider.base_url.clone();
    let mut request_builder: RequestBuilder = client.post(format!("{base_url}/responses"));
    if inference_provider.key.is_some() {
        let api_key_response = get_api_key(inference_provider.key.clone().unwrap());
        if api_key_response.is_err() {
            return Err(ApiError::ConfigError {
                error: api_key_response.err().unwrap(),
            });
        }
        let api_key: String = api_key_response.unwrap();
        request_builder = request_builder.bearer_auth(api_key);
    }
    let response = request_builder.json(&request).send().await;
    if let Err(e) = response {
        eprintln!("Request failed: {e}");
        return Err(ApiError::RequestFailed);
    }
    let parsed_response = response
        .unwrap()
        .json::<ResponsesResponse>()
        .await
        .map_err(|_| ApiError::ErrorParsingResponseBody)?;
    return Ok(parsed_response);
}
