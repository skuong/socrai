use crate::tools::Message;

pub fn create_tool_message(id: String, content: String) -> Message {
    Message {
        role: "tool".to_string(),
        content: Some(content),
        tool_calls: None,
        tool_call_id: Some(id),
    }
}
