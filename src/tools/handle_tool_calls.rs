use serde::{Deserialize, Serialize};
use serde_json::Error;
use std::{
    fs::OpenOptions,
    io::{Read, Write},
};

#[derive(Debug, Deserialize)]
pub(crate) struct ReadToolFunctionArgument {
    pub(crate) file_path: String,
}

#[derive(Debug, Deserialize)]
pub(crate) struct WriteToolFunctionArgument {
    pub(crate) file_path: String,
    pub(crate) content: String,
}

#[derive(Debug, Deserialize, Serialize)]
pub(crate) struct Message {
    pub(crate) role: String,
    pub(crate) content: Option<String>,
    pub(crate) tool_calls: Option<Vec<ToolCall>>,
    pub(crate) tool_call_id: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub(crate) struct ToolCallFunction {
    pub(crate) name: String,
    pub(crate) arguments: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub(crate) struct ToolCall {
    pub(crate) function: ToolCallFunction,
    pub(crate) index: u32,
    pub(crate) id: String,
    #[serde(rename = "type")]
    pub(crate) tool_type: String,
}

pub fn handle_tool_calls(tool_calls: &Vec<ToolCall>) -> Result<Option<Vec<Message>>, String> {
    let mut messages: Vec<Message> = vec![];

    for call in tool_calls {
        if call.function.name == "Read" {
            let mut open_options = OpenOptions::new();
            open_options.read(true);

            let arguments: Result<ReadToolFunctionArgument, Error> =
                serde_json::from_str(call.function.arguments.as_str());

            match arguments {
                Ok(arguments) => {
                    let mut content = String::new();

                    if let Ok(mut file) = open_options.open(arguments.file_path) {
                        if let Ok(_) = file.read_to_string(&mut content) {
                            messages.push(Message {
                                role: "tool".to_string(),
                                content: Some(content),
                                tool_calls: None,
                                tool_call_id: Some(call.id.clone()),
                            });
                        }
                    }
                }
                Err(err) => {
                    println!("{}", err);
                }
            }
        } else if call.function.name == "Write" {
            let mut open_options = OpenOptions::new();
            open_options.append(true);
            open_options.create(true);

            let arguments: Result<WriteToolFunctionArgument, Error> =
                serde_json::from_str(call.function.arguments.as_str());

            match arguments {
                Ok(arguments) => {
                    let content = arguments.content;

                    if let Ok(mut file) = open_options.open(arguments.file_path) {
                        if let Ok(_) = file.write_all(content.as_bytes()) {
                            messages.push(Message {
                                role: "tool".to_string(),
                                content: Some(content),
                                tool_calls: None,
                                tool_call_id: Some(call.id.clone()),
                            });
                        }
                    }
                }
                Err(err) => {
                    println!("{}", err);
                }
            }
        }
    }

    Ok(Some(messages))
}
