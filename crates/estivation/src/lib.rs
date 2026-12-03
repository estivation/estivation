pub mod responses_api;

pub async fn run(prompt: &str) -> Result<String, String> {
    return Ok(format!("entered prompt {prompt}"));
}
