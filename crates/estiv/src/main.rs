use estivation::{responses_api::get_model_list, run};

#[tokio::main]
async fn main() {
    if std::env::args().count() < 2 && !std::env::args().nth(1).is_none() {
        eprintln!("parameters are required");
        std::process::exit(2);
    }
    match get_model_list().await {
        Ok(text) => println!("{text}"),
        Err(err) => {
            eprintln!("error: {err}");
            std::process::exit(1);
        }
    }
    let prompt = std::env::args().nth(1).unwrap();
    match run(&prompt).await {
        Ok(text) => println!("{text}"),
        Err(err) => {
            eprintln!("error: {err}");
            std::process::exit(1);
        }
    }
}
