use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Result of extracting a token delta from a single Server-Sent Event (SSE) line.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum SseDelta {
    /// Text content delta (OpenAI, Anthropic `text_delta`, Gemini `parts[].text`).
    Text(String),
    /// Streaming tool/function-call JSON argument fragment (OpenAI `tool_calls`, Anthropic `input_json_delta`).
    ToolArgs(String),
    /// End-of-stream marker (`data: [DONE]`, Anthropic `message_stop`, OpenAI `response.completed`).
    Done,
    /// Non-content control frame (`event:`, `:comment`, `ping`, `thinking_delta`, `thought: true`, empty line).
    Ignore,
}

impl SseDelta {
    /// Returns the extracted string slice if this frame carried `Text` or `ToolArgs`.
    pub fn as_str(&self) -> Option<&str> {
        match self {
            SseDelta::Text(s) | SseDelta::ToolArgs(s) => Some(s.as_str()),
            SseDelta::Done | SseDelta::Ignore => None,
        }
    }

    /// Consumes the delta and returns the inner payload if `Text` or `ToolArgs`.
    pub fn into_string(self) -> Option<String> {
        match self {
            SseDelta::Text(s) | SseDelta::ToolArgs(s) => Some(s),
            SseDelta::Done | SseDelta::Ignore => None,
        }
    }
}

/// Extracts a content or tool-argument delta from a single frontier LLM SSE line.
///
/// Supports:
/// - OpenAI Chat Completions & OpenAI-compatible runtimes (`vLLM`, `SGLang`, `LiteLLM`, `Ollama`)
/// - OpenAI Responses API (`response.output_text.delta`, `response.function_call_arguments.delta`)
/// - Anthropic Messages API (`text_delta`, `input_json_delta`; skips `thinking_delta`)
/// - Google Gemini SSE (`candidates[0].content.parts[].text`; skips `thought: true` parts)
pub fn extract_sse_delta(line: &str) -> SseDelta {
    let trimmed = line.trim();
    if trimmed.is_empty() || trimmed.starts_with(':') {
        return SseDelta::Ignore;
    }

    let payload = if let Some(rest) = trimmed.strip_prefix("data:") {
        rest.trim()
    } else if trimmed.starts_with('{') {
        trimmed
    } else {
        return SseDelta::Ignore;
    };

    if payload.is_empty() {
        return SseDelta::Ignore;
    }
    if payload == "[DONE]" {
        return SseDelta::Done;
    }

    let Ok(val) = serde_json::from_str::<Value>(payload) else {
        return SseDelta::Ignore;
    };

    // 1. Typed event envelopes (Anthropic Messages API & OpenAI Responses API)
    if let Some(ev_type) = val.get("type").and_then(Value::as_str) {
        match ev_type {
            "response.output_text.delta" => {
                if let Some(s) = val.get("delta").and_then(Value::as_str) {
                    if !s.is_empty() {
                        return SseDelta::Text(s.to_string());
                    }
                }
                return SseDelta::Ignore;
            }
            "response.function_call_arguments.delta" => {
                if let Some(s) = val.get("delta").and_then(Value::as_str) {
                    if !s.is_empty() {
                        return SseDelta::ToolArgs(s.to_string());
                    }
                }
                return SseDelta::Ignore;
            }
            "response.completed" | "message_stop" => return SseDelta::Done,
            "content_block_delta" => {
                if let Some(delta) = val.get("delta") {
                    match delta.get("type").and_then(Value::as_str) {
                        Some("text_delta") => {
                            if let Some(s) = delta.get("text").and_then(Value::as_str) {
                                if !s.is_empty() {
                                    return SseDelta::Text(s.to_string());
                                }
                            }
                        }
                        Some("input_json_delta") => {
                            if let Some(s) = delta.get("partial_json").and_then(Value::as_str) {
                                if !s.is_empty() {
                                    return SseDelta::ToolArgs(s.to_string());
                                }
                            }
                        }
                        _ => {}
                    }
                }
                return SseDelta::Ignore;
            }
            _ => return SseDelta::Ignore,
        }
    }

    // 2. OpenAI Chat Completions & OpenAI-compatible servers (vLLM / SGLang / LiteLLM / Ollama)
    if let Some(delta) = val
        .get("choices")
        .and_then(Value::as_array)
        .and_then(|c| c.first())
        .and_then(|c| c.get("delta"))
    {
        if let Some(content) = delta.get("content").and_then(Value::as_str) {
            if !content.is_empty() {
                return SseDelta::Text(content.to_string());
            }
        }
        if let Some(args) = delta
            .get("tool_calls")
            .and_then(Value::as_array)
            .and_then(|tc| tc.first())
            .and_then(|tc| tc.get("function"))
            .and_then(|f| f.get("arguments"))
            .and_then(Value::as_str)
        {
            if !args.is_empty() {
                return SseDelta::ToolArgs(args.to_string());
            }
        }
        return SseDelta::Ignore;
    }

    // 3. Google Gemini streamGenerateContent?alt=sse
    if let Some(parts) = val
        .get("candidates")
        .and_then(Value::as_array)
        .and_then(|c| c.first())
        .and_then(|c| c.get("content"))
        .and_then(|c| c.get("parts"))
        .and_then(Value::as_array)
    {
        let mut combined = String::new();
        for part in parts {
            if part.get("thought").and_then(Value::as_bool) == Some(true) {
                continue;
            }
            if let Some(text) = part.get("text").and_then(Value::as_str) {
                combined.push_str(text);
            }
        }
        if !combined.is_empty() {
            return SseDelta::Text(combined);
        }
    }

    SseDelta::Ignore
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_openai_chat_completions_text_and_tool_args() {
        let text_line = r#"data: {"id":"chatcmpl-1","choices":[{"index":0,"delta":{"content":"{\"ok\":"}}]}"#;
        assert_eq!(extract_sse_delta(text_line), SseDelta::Text("{\"ok\":".into()));

        let tool_line = r#"data: {"choices":[{"delta":{"tool_calls":[{"index":0,"function":{"arguments":"{\"k\":1"}}]}}]}"#;
        assert_eq!(extract_sse_delta(tool_line), SseDelta::ToolArgs("{\"k\":1".into()));

        assert_eq!(extract_sse_delta("data: [DONE]"), SseDelta::Done);
        assert_eq!(extract_sse_delta(": keep-alive"), SseDelta::Ignore);
    }

    #[test]
    fn extracts_openai_responses_api_deltas() {
        let text_line = r#"data: {"type":"response.output_text.delta","delta":"flowchart LR\n"}"#;
        assert_eq!(extract_sse_delta(text_line), SseDelta::Text("flowchart LR\n".into()));

        let fn_line = r#"data: {"type":"response.function_call_arguments.delta","delta":"{\"x\":42"}"#;
        assert_eq!(extract_sse_delta(fn_line), SseDelta::ToolArgs("{\"x\":42".into()));

        assert_eq!(
            extract_sse_delta(r#"data: {"type":"response.completed"}"#),
            SseDelta::Done
        );
    }

    #[test]
    fn extracts_anthropic_messages_api_and_skips_thinking() {
        let text_line = r#"data: {"type":"content_block_delta","index":0,"delta":{"type":"text_delta","text":"```json\n{\"a\":1"}}"#;
        assert_eq!(extract_sse_delta(text_line), SseDelta::Text("```json\n{\"a\":1".into()));

        let tool_line = r#"data: {"type":"content_block_delta","index":1,"delta":{"type":"input_json_delta","partial_json":"{\"city\":\"NYC"}}"#;
        assert_eq!(extract_sse_delta(tool_line), SseDelta::ToolArgs("{\"city\":\"NYC".into()));

        let thinking = r#"data: {"type":"content_block_delta","index":0,"delta":{"type":"thinking_delta","thinking":"let me reason..."}}"#;
        assert_eq!(extract_sse_delta(thinking), SseDelta::Ignore);

        assert_eq!(extract_sse_delta("event: content_block_delta"), SseDelta::Ignore);
        assert_eq!(
            extract_sse_delta(r#"data: {"type":"message_stop"}"#),
            SseDelta::Done
        );
    }

    #[test]
    fn extracts_gemini_sse_and_skips_thought_parts() {
        let line = r#"data: {"candidates":[{"content":{"parts":[{"thought":true,"text":"internal"},{"text":"{\"score\":99"}]}}]}"#;
        assert_eq!(extract_sse_delta(line), SseDelta::Text("{\"score\":99".into()));
    }
}
