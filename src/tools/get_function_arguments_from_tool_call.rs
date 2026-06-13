use crate::tools::{
    ToolCall,
    handle_tool_calls::{
        BashToolFunctionArgument, ReadToolFunctionArgument, WriteToolFunctionArgument,
    },
};

pub(crate) trait ToolCallFunctionArgument {
    type ReturnType;
    fn get_function_args(&self, tool_call: &ToolCall) -> Result<Self::ReturnType, String>;
}

pub(crate) struct ReadTool;

impl ToolCallFunctionArgument for ReadTool {
    type ReturnType = String;
    fn get_function_args(&self, tool_call: &ToolCall) -> Result<Self::ReturnType, String> {
        let arguments: ReadToolFunctionArgument =
            serde_json::from_str(tool_call.function.arguments.as_str())
                .map_err(|err| err.to_string())?;

        Ok(arguments.file_path)
    }
}

pub(crate) struct WriteTool;

impl ToolCallFunctionArgument for WriteTool {
    type ReturnType = (String, String);
    fn get_function_args(&self, tool_call: &ToolCall) -> Result<Self::ReturnType, String> {
        let arguments: WriteToolFunctionArgument =
            serde_json::from_str(tool_call.function.arguments.as_str())
                .map_err(|err| err.to_string())?;

        Ok((arguments.content, arguments.file_path))
    }
}

pub(crate) struct BashTool;

impl ToolCallFunctionArgument for BashTool {
    type ReturnType = String;
    fn get_function_args(&self, tool_call: &ToolCall) -> Result<Self::ReturnType, String> {
        let arguments: BashToolFunctionArgument =
            serde_json::from_str(tool_call.function.arguments.as_str())
                .map_err(|err| err.to_string())?;

        Ok(arguments.command)
    }
}
