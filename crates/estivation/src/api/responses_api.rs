use reqwest::RequestBuilder;

use crate::{
    api::api_connect::ApiError,
    models::{
        api::responses_api_models::{
            ResponsesChatMessageRole, ResponsesInputElement, ResponsesInputElementMessageType,
            ResponsesReasoning, ResponsesRequest, ResponsesResponse,
            ResponsesResponseOutputItemContent, ResponsesResponseStatus, ResponsesTool,
            ResponsesToolAllowedCallers,
        },
        config::internal_config_models::{InferenceProvider, tool_visible_for},
        session::{ModelOutput, Session, Turn},
        state::{app_state::AppState, model_reference::ModelRef},
        tools::tool::HarnessTool,
    },
};

use crate::config::get_api_key;

pub fn build_responses_api_request(
    session: &Session,
    current_turn: &Turn,
    state: &AppState,
) -> ResponsesRequest {
    let mut input: Vec<ResponsesInputElement> = vec![];
    for turn in &session.turns {
        input.push(ResponsesInputElement::Message {
            role: ResponsesChatMessageRole::User,
            content: vec![ResponsesInputElementMessageType::InputText {
                text: turn.prompt.content.clone(),
            }],
            status: ResponsesResponseStatus::Completed,
        });
        for output in &turn.model_responses {
            for event in &output.output {
                match event {
                    ModelOutput::Reasoning { content } => {
                        continue;
                        // input.push(ResponsesInputElement::Reasoning {
                        //     content: Some(ResponsesResponseOutputItemContent::OutputText {
                        //         text: content.clone(),
                        //         annotations: vec![],
                        //     }),
                        //     encrypted_content: None,
                        //     id: String::new(),
                        //     status: ResponsesResponseStatus::Completed,
                        //     summary: vec![],
                        // })
                    }
                    ModelOutput::Text { content } => input.push(ResponsesInputElement::Message {
                        role: ResponsesChatMessageRole::Assistant,
                        content: vec![ResponsesInputElementMessageType::InputText {
                            text: content.clone(),
                        }],
                        status: ResponsesResponseStatus::Completed,
                    }),
                    ModelOutput::ToolCall {
                        id,
                        tool_name,
                        arguments,
                        result,
                    } => {
                        input.push(ResponsesInputElement::FunctionCall {
                            arguments: arguments.clone().unwrap_or(String::from("{}")),
                            is_async: Some(false),
                            call_id: id.clone(),
                            caller: None,
                            id: None,
                            name: tool_name.clone(),
                            namespace: None,
                            status: ResponsesResponseStatus::Completed,
                        });
                        if result.is_some() {
                            input.push(ResponsesInputElement::FunctionCallOutput {
                                call_id: id.clone(),
                                id: None,
                                name: Some(tool_name.clone()),
                                namespace: None,
                                output: result.clone().unwrap().content,
                                status: ResponsesResponseStatus::Completed,
                            })
                        };
                    }
                }
            }
        }
    }
    input.push(ResponsesInputElement::Message {
        role: ResponsesChatMessageRole::User,
        content: vec![ResponsesInputElementMessageType::InputText {
            text: current_turn.prompt.content.clone(),
        }],
        status: ResponsesResponseStatus::Incomplete,
    });
    for output in &current_turn.model_responses {
        for event in &output.output {
            match event {
                ModelOutput::Reasoning { content } => {
                    continue;
                    // input.push(ResponsesInputElement::Reasoning {
                    //     content: Some(ResponsesResponseOutputItemContent::OutputText {
                    //         text: content.clone(),
                    //         annotations: vec![],
                    //     }),
                    //     encrypted_content: None,
                    //     id: String::new(),
                    //     status: ResponsesResponseStatus::Completed,
                    //     summary: vec![],
                    // })
                }
                ModelOutput::Text { content } => input.push(ResponsesInputElement::Message {
                    role: ResponsesChatMessageRole::Assistant,
                    content: vec![ResponsesInputElementMessageType::InputText {
                        text: content.clone(),
                    }],
                    status: ResponsesResponseStatus::Completed,
                }),
                ModelOutput::ToolCall {
                    id,
                    tool_name,
                    arguments,
                    result,
                } => {
                    input.push(ResponsesInputElement::FunctionCall {
                        arguments: arguments.clone().unwrap_or(String::from("{}")),
                        is_async: Some(false),
                        call_id: id.clone(),
                        caller: None,
                        id: None,
                        name: tool_name.clone(),
                        namespace: None,
                        status: ResponsesResponseStatus::Completed,
                    });
                    if result.is_some() {
                        input.push(ResponsesInputElement::FunctionCallOutput {
                            call_id: id.clone(),
                            id: None,
                            name: Some(tool_name.clone()),
                            namespace: None,
                            output: result.clone().unwrap().content,
                            status: ResponsesResponseStatus::Completed,
                        })
                    };
                }
            }
        }
    }
    let model_ref_res = ModelRef::parse(&current_turn.model.clone());
    if model_ref_res.is_none() {
        panic!("This should never happen");
    }
    let model_ref = model_ref_res.unwrap();
    let provider_res = state
        .config
        .providers
        .iter()
        .find(|p| p.id == model_ref.provider);
    if provider_res.is_none() {
        panic!("This should never happen");
    }
    let provider = provider_res.unwrap();
    let tools_for_provider: Vec<&Box<dyn HarnessTool>> = state
        .tools
        .values()
        .filter(|t| tool_visible_for(&provider.classification, &t.config().classification))
        .collect();
    let responses_request_tools: Vec<ResponsesTool> = tools_for_provider
        .iter()
        .map(|t| ResponsesTool::Function {
            allowed_callers: vec![ResponsesToolAllowedCallers::Direct],
            is_async: Some(false),
            defer_loading: Some(false),
            description: Some(t.description().to_string()),
            name: t.name().to_string(),
            output_schema: None,
            parameters: Some(t.input_schema()),
            strict: Some(true),
        })
        .collect();
    ResponsesRequest::new(
        input,
        model_ref.model,
        ResponsesReasoning::new(current_turn.reasoning_effort.clone()),
        responses_request_tools,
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
    // let response = request_builder.json(&request).send().await;
    // if let Err(e) = response {
    //     eprintln!("Request failed: {e}");
    //     return Err(ApiError::RequestFailed);
    // }
    // let response = response.unwrap();
    // let status = response.status();
    // let body = response
    //     .text()
    //     .await
    //     .map_err(|_| ApiError::ErrorParsingResponseBody)?;
    // eprintln!("HTTP {status}");
    // eprintln!("Body: {body}"); // Achtung: text() konsumiert die Response – danach kein .json() mehr möglich
    // let parsed = serde_json::from_str::<ResponsesResponse>(&body).map_err(|e| {
    //     eprintln!("Parse error: {e}"); // z. B. 'missing field `annotations` at line 42 column 3'
    //     ApiError::ErrorParsingResponseBody
    // })?;
    // return Ok(parsed);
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
