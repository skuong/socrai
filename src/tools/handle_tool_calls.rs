use open_file::OpenFileOperation;
use serde::{Deserialize, Serialize};
use std::{
    io::{Read, Write},
    process::Command,
};

use crate::tools::{
    BashTool, ReadTool, WriteTool, create_tool_message,
    get_function_arguments_from_tool_call::ToolCallFunctionArgument, open_file,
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

#[derive(Debug, Deserialize)]
pub(crate) struct BashToolFunctionArgument {
    pub(crate) command: String,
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

    for tool_call in tool_calls {
        if tool_call.function.name == "Read" {
            let file_path = ReadTool.get_function_args(tool_call)?;

            let mut content = String::new();
            let mut file = open_file(file_path, OpenFileOperation::Read)?;

            if let Ok(_) = file.read_to_string(&mut content) {
                messages.push(create_tool_message(tool_call.id.clone(), content));
            }
        } else if tool_call.function.name == "Write" {
            let (content, file_path) = WriteTool.get_function_args(tool_call)?;
            let mut file = open_file(file_path, OpenFileOperation::Write)?;

            if let Ok(_) = file.write_all(content.as_bytes()) {
                messages.push(create_tool_message(tool_call.id.clone(), content));
            }
        } else if tool_call.function.name == "Bash" {
            let command = BashTool.get_function_args(tool_call)?;

            let output = Command::new("sh")
                .arg("-c")
                .arg(command)
                .output()
                .map_err(|err| err.to_string())?;

            if output.status.success() {
                let stdout = String::from_utf8_lossy(&output.stdout).to_string();
                messages.push(create_tool_message(tool_call.id.clone(), stdout));
            } else {
                let stderr = String::from_utf8_lossy(&output.stderr).to_string();
                messages.push(create_tool_message(tool_call.id.clone(), stderr));
            }
        }
    }

    Ok(Some(messages))
}
