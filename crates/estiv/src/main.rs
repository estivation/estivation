use std::io::Write;

use estivation::api::responses_api::get_model_list;
use serde_json;

async fn print_pretty(data: &str) -> serde_json::Result<()> {
    let value = serde_json::from_str::<serde_json::Value>(data)?;
    serde_json::to_writer_pretty(std::io::stdout(), &value)?;
    Ok(())
}

#[tokio::main]
async fn main() {
    let models: String;
    match get_model_list().await {
        Ok(text) => models = text,
        Err(err) => {
            eprintln!("error: {err}");
            std::process::exit(1);
        }
    }
    let _ = print_pretty(&models).await;

    let mut line: String = String::new();
    // loop {
    line.clear();
    std::io::stdout().flush().expect("Failed to flush stdout");
    std::io::stdin()
        .read_line(&mut line)
        .expect("Failed to read line");
    let trimmed_line = line.trim();
    let parts = trimmed_line.split(' ');
    let prompt: Vec<&str> = parts.collect();
    println!();
    let prompt_string: String = prompt.join(" ");
    println!("You entered the prompt: {prompt_string}");
    // }
}
