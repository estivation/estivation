use std::error::Error;

fn get_base_url() -> String {
    let base_url = std::env::var("ESTIVATION_BASE_URL");
    if base_url.is_err() {
        return "error".to_string();
    }
    let base_url_string = base_url.unwrap();
    return base_url_string;
}

fn get_api_key() -> String {
    let api_key = std::env::var("ESTIVATION_API_KEY");
    if api_key.is_err() {
        return "error".to_string();
    }
    let api_key_string = api_key.unwrap();
    return api_key_string;
}

pub async fn get_model_list() -> Result<String, u8> {
    let client = reqwest::Client::new();
    let base_url = get_base_url();
    let api_key = get_api_key();
    let body = client
        .get(format!("{base_url}/models"))
        .bearer_auth(api_key)
        .send()
        .await;
    if let Err(e) = body {
        eprintln!("Request failed: {e}");
        return Err(2);
    }
    let body_reponse = body.unwrap();
    let text_wrapped = body_reponse.text().await;
    if text_wrapped.is_err() {
        return Err(3);
    }
    let text = text_wrapped.unwrap();
    return Ok(text);
}

pub async fn send_prompt_to_api(prompt: String) -> Result<String, Box<dyn Error>> {
    return Ok(format!("echo: {prompt}"));
}
