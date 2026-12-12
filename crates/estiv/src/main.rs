pub mod ui;

use std::error::Error;

use estivation::api::responses_api::{get_model_list, send_prompt_to_api};

use crate::ui::input::{self, InputBlock, InputResult};

#[tokio::main]
async fn main() {
    let mut block: InputBlock = InputBlock::new(input::PromptState {
        model: "mistral-large-4",
        thinking: "high",
        gateway_status: "off",
    });
    loop {
        match block.read() {
            InputResult::Exit => break,
            InputResult::Command(_) => {
                println!("Commands are currently not supported");
                break;
            } // TODO(jd): Update command handling
            InputResult::Prompt(prompt) => {
                println!();
                let response: Result<String, Box<dyn Error>> = send_prompt_to_api(prompt).await;
                match &response {
                    Ok(prompt) => println!("{prompt}"),
                    Err(_) => println!(""), // TODO(jd): Update error handling
                }
            }
        }
    }
}
