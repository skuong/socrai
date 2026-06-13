use std::env;

pub fn new() -> String {
    dotenvy::dotenv().ok();

    let is_local = std::env::var("LOCAL")
        .map(|local| local == "true")
        .unwrap_or(false);

    let local_model =
        env::var("MODEL").unwrap_or_else(|_| "google/gemini-3-flash-preview".to_string());

    let model = if is_local {
        local_model
    } else {
        "anthropic/claude-haiku-4.5".to_string()
    };

    model
}
