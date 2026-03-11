use serde_json::Value;

use super::model::{BillingMode, ClaudeConfig, ImplementationKind, Response, Session, Usage};
use super::process::ProcessOutput;

pub fn billing_mode(config: &ClaudeConfig) -> BillingMode {
    match config
        .common
        .env
        .get("ANTHROPIC_API_KEY")
        .map(|value| value.trim())
    {
        Some(value) if !value.is_empty() => BillingMode::Api,
        _ => BillingMode::Subscription,
    }
}

pub fn build_args(config: &ClaudeConfig, session: Option<&Session>) -> Vec<String> {
    let mut args = vec![
        "--print".to_owned(),
        "-".to_owned(),
        "--output-format".to_owned(),
        "stream-json".to_owned(),
        "--verbose".to_owned(),
    ];
    if let Some(session) = session {
        args.push("--resume".to_owned());
        args.push(session.session_id.clone());
    }
    if config.dangerously_skip_permissions {
        args.push("--dangerously-skip-permissions".to_owned());
    }
    if config.chrome {
        args.push("--chrome".to_owned());
    }
    if let Some(model) = &config.model {
        if !model.trim().is_empty() {
            args.push("--model".to_owned());
            args.push(model.clone());
        }
    }
    if let Some(effort) = &config.effort {
        if !effort.trim().is_empty() {
            args.push("--effort".to_owned());
            args.push(effort.clone());
        }
    }
    if let Some(max_turns) = config.max_turns_per_run {
        if max_turns > 0 {
            args.push("--max-turns".to_owned());
            args.push(max_turns.to_string());
        }
    }
    if let Some(instructions_file_path) = &config.instructions_file_path {
        args.push("--append-system-prompt-file".to_owned());
        args.push(instructions_file_path.to_string_lossy().into_owned());
    }
    args.extend(config.common.extra_args.iter().cloned());
    args
}

pub fn parse_output(config: &ClaudeConfig, output: &ProcessOutput, retried: bool) -> Response {
    let parsed = parse_claude_stream_json(&output.stdout);
    let session = parsed.session_id.map(|session_id| Session {
        implementation: ImplementationKind::Claude,
        session_id,
        cwd: config.common.cwd.clone(),
    });

    Response {
        implementation: ImplementationKind::Claude,
        text: parsed.summary,
        session,
        usage: parsed.usage,
        provider: Some("anthropic".to_owned()),
        model: parsed.model.or_else(|| config.model.clone()),
        billing_mode: billing_mode(config),
        raw_stdout: output.stdout.clone(),
        raw_stderr: output.stderr.clone(),
        exit_code: output.exit_code,
        timed_out: output.timed_out,
        retry_without_session: retried,
    }
}

pub fn is_unknown_session(output: &ProcessOutput) -> bool {
    let parsed = parse_claude_result_event(&output.stdout);
    let mut messages = vec![output.stderr.clone(), output.stdout.clone()];
    if let Some(parsed) = parsed {
        if let Some(result) = parsed.get("result").and_then(Value::as_str) {
            messages.push(result.to_owned());
        }
        if let Some(errors) = parsed.get("errors").and_then(Value::as_array) {
            for error in errors {
                if let Some(message) = error.get("message").and_then(Value::as_str) {
                    messages.push(message.to_owned());
                }
            }
        }
    }
    let haystack = messages.join("\n").to_lowercase();
    haystack.contains("unknown session")
        || haystack.contains("session id") && haystack.contains("not found")
        || haystack.contains("no conversation found with session id")
}

#[derive(Debug)]
struct ParsedClaudeOutput {
    session_id: Option<String>,
    model: Option<String>,
    usage: Option<Usage>,
    summary: String,
}

fn parse_claude_stream_json(stdout: &str) -> ParsedClaudeOutput {
    let mut session_id = None;
    let mut model = None;
    let mut assistant_texts = Vec::new();
    let mut final_result: Option<Value> = None;

    for raw_line in stdout.lines() {
        let line = raw_line.trim();
        if line.is_empty() {
            continue;
        }
        let Ok(value) = serde_json::from_str::<Value>(line) else {
            continue;
        };
        let event_type = value
            .get("type")
            .and_then(Value::as_str)
            .unwrap_or_default();
        match event_type {
            "system" if value.get("subtype").and_then(Value::as_str) == Some("init") => {
                session_id = value
                    .get("session_id")
                    .and_then(Value::as_str)
                    .map(ToOwned::to_owned)
                    .or(session_id);
                model = value
                    .get("model")
                    .and_then(Value::as_str)
                    .map(ToOwned::to_owned)
                    .or(model);
            }
            "assistant" => {
                session_id = value
                    .get("session_id")
                    .and_then(Value::as_str)
                    .map(ToOwned::to_owned)
                    .or(session_id);
                if let Some(content) = value
                    .get("message")
                    .and_then(|message| message.get("content"))
                    .and_then(Value::as_array)
                {
                    for entry in content {
                        if entry.get("type").and_then(Value::as_str) == Some("text") {
                            if let Some(text) = entry.get("text").and_then(Value::as_str) {
                                if !text.trim().is_empty() {
                                    assistant_texts.push(text.trim().to_owned());
                                }
                            }
                        }
                    }
                }
            }
            "result" => {
                session_id = value
                    .get("session_id")
                    .and_then(Value::as_str)
                    .map(ToOwned::to_owned)
                    .or(session_id);
                final_result = Some(value);
            }
            _ => {}
        }
    }

    if let Some(result) = final_result {
        let usage = result.get("usage").and_then(parse_usage);
        let summary = result
            .get("result")
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(ToOwned::to_owned)
            .unwrap_or_else(|| assistant_texts.join("\n\n").trim().to_owned());
        let model = result
            .get("model")
            .and_then(Value::as_str)
            .map(ToOwned::to_owned)
            .or(model);
        ParsedClaudeOutput {
            session_id,
            model,
            usage,
            summary,
        }
    } else {
        ParsedClaudeOutput {
            session_id,
            model,
            usage: None,
            summary: assistant_texts.join("\n\n").trim().to_owned(),
        }
    }
}

fn parse_claude_result_event(stdout: &str) -> Option<Value> {
    for raw_line in stdout.lines().rev() {
        let line = raw_line.trim();
        if line.is_empty() {
            continue;
        }
        let Ok(value) = serde_json::from_str::<Value>(line) else {
            continue;
        };
        if value.get("type").and_then(Value::as_str) == Some("result") {
            return Some(value);
        }
    }
    None
}

fn parse_usage(value: &Value) -> Option<Usage> {
    let usage = value.as_object()?;
    Some(Usage {
        input_tokens: usage
            .get("input_tokens")
            .and_then(Value::as_u64)
            .unwrap_or(0),
        cached_input_tokens: usage
            .get("cache_read_input_tokens")
            .and_then(Value::as_u64)
            .unwrap_or(0),
        output_tokens: usage
            .get("output_tokens")
            .and_then(Value::as_u64)
            .unwrap_or(0),
    })
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use std::collections::BTreeMap;

    use super::super::model::CommonConfig;
    use super::*;

    fn config() -> ClaudeConfig {
        ClaudeConfig {
            common: CommonConfig {
                command: None,
                cwd: PathBuf::from("/tmp"),
                env: BTreeMap::new(),
                prompt_template: None,
                extra_args: Vec::new(),
                timeout: None,
            },
            model: Some("claude-opus".to_owned()),
            effort: Some("high".to_owned()),
            chrome: true,
            max_turns_per_run: Some(4),
            dangerously_skip_permissions: true,
            instructions_file_path: Some(PathBuf::from("/tmp/instructions.md")),
        }
    }

    #[test]
    fn builds_resume_args() {
        let args = build_args(
            &config(),
            Some(&Session {
                implementation: ImplementationKind::Claude,
                session_id: "sess-1".to_owned(),
                cwd: PathBuf::from("/tmp"),
            }),
        );
        assert!(args.iter().any(|value| value == "--resume"));
        assert!(args
            .iter()
            .any(|value| value == "--append-system-prompt-file"));
    }

    #[test]
    fn parses_claude_stream_json() {
        let parsed = parse_claude_stream_json(
            r#"{"type":"system","subtype":"init","session_id":"s1","model":"claude-opus"}
{"type":"assistant","session_id":"s1","message":{"content":[{"type":"text","text":"hello"}]}}
{"type":"result","session_id":"s1","result":"done","usage":{"input_tokens":1,"cache_read_input_tokens":2,"output_tokens":3}}"#,
        );
        assert_eq!(parsed.session_id.as_deref(), Some("s1"));
        assert_eq!(parsed.model.as_deref(), Some("claude-opus"));
        assert_eq!(parsed.summary, "done");
        let usage = parsed.usage.expect("usage");
        assert_eq!(usage.input_tokens, 1);
        assert_eq!(usage.cached_input_tokens, 2);
        assert_eq!(usage.output_tokens, 3);
    }

    #[test]
    fn detects_unknown_session() {
        let output = ProcessOutput {
            stdout: r#"{"type":"result","result":"No conversation found with session id abc"}"#
                .to_owned(),
            stderr: String::new(),
            exit_code: Some(1),
            timed_out: false,
        };
        assert!(is_unknown_session(&output));
    }
}
