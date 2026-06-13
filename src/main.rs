mod client;
mod model;
mod tools;
use clap::Parser;
use serde_json::{Value, json};

use crate::tools::{Message, ToolCall, handle_tool_calls};

#[derive(Parser)]
#[command(author, version, about)]
struct Args {
    #[arg(short = 'p', long)]
    prompt: String,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    dotenvy::dotenv().ok();
    let args = Args::parse();

    let client = client::new();

    let model = model::new();
    let tools = vec![tools::read(), tools::write(), tools::bash()];
    let mut messages = vec![Message {
        role: "user".to_string(),
        content: Some(args.prompt.clone()),
        tool_calls: None,
        tool_call_id: None,
    }];

    loop {
        let response: Value = client
            .chat()
            .create_byot(json!({
                "messages": messages,
                "model": model,
                "tools": tools
            }))
            .await?;

        if let Some(tool_calls) = response["choices"][0]["message"]["tool_calls"].as_array() {
            let calls: Vec<ToolCall> = tool_calls
                .iter()
                .map(|value| serde_json::from_value(value.clone()))
                .collect::<Result<_, serde_json::Error>>()?;

            let assistant_message = Message {
                role: "assistant".to_string(),
                content: None,
                tool_calls: Some(calls.iter().cloned().collect()),
                tool_call_id: None,
            };

            messages.push(assistant_message);

            if let Some(tool_messages) = handle_tool_calls(&calls)? {
                for message in tool_messages {
                    messages.push(message);
                }
            }
        } else if let Some(content) = response["choices"][0]["message"]["content"].as_str() {
            println!("{}", content);
            break;
        }
    }

    Ok(())
}
