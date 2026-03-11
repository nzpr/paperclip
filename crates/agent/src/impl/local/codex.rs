use serde_json::Value;

use super::model::{BillingMode, CodexConfig, ImplementationKind, Response, Session, Usage};
use super::process::ProcessOutput;

pub fn billing_mode(config: &CodexConfig) -> BillingMode {
    match config
        .common
        .env
        .get("OPENAI_API_KEY")
        .map(|value| value.trim())
    {
        Some(value) if !value.is_empty() => BillingMode::Api,
        _ => BillingMode::Subscription,
    }
}

pub fn build_args(config: &CodexConfig, session: Option<&Session>) -> Vec<String> {
    let mut args = vec!["exec".to_owned(), "--json".to_owned()];
    if config.search {
        args.insert(0, "--search".to_owned());
    }
    if config.dangerously_bypass_approvals_and_sandbox {
        args.push("--dangerously-bypass-approvals-and-sandbox".to_owned());
    }
    if let Some(model) = &config.model {
        if !model.trim().is_empty() {
            args.push("--model".to_owned());
            args.push(model.clone());
        }
    }
    if let Some(effort) = &config.model_reasoning_effort {
        if !effort.trim().is_empty() {
            args.push("-c".to_owned());
            args.push(format!(
                "model_reasoning_effort={}",
                serde_json::to_string(effort).unwrap()
            ));
        }
    }
    args.extend(config.common.extra_args.iter().cloned());

    if let Some(session) = session {
        args.push("resume".to_owned());
        args.push(session.session_id.clone());
        args.push("-".to_owned());
    } else {
        args.push("-".to_owned());
    }

    args
}

pub fn parse_output(config: &CodexConfig, output: &ProcessOutput, retried: bool) -> Response {
    let parsed = parse_codex_jsonl(&output.stdout);
    let session = parsed.session_id.map(|session_id| Session {
        implementation: ImplementationKind::Codex,
        session_id,
        cwd: config.common.cwd.clone(),
    });

    Response {
        implementation: ImplementationKind::Codex,
        text: parsed.summary,
        session,
        usage: Some(parsed.usage),
        provider: Some("openai".to_owned()),
        model: config.model.clone(),
        billing_mode: billing_mode(config),
        raw_stdout: output.stdout.clone(),
        raw_stderr: output.stderr.clone(),
        exit_code: output.exit_code,
        timed_out: output.timed_out,
        retry_without_session: retried,
    }
}

pub fn is_unknown_session(output: &ProcessOutput) -> bool {
    let haystack = format!("{}\n{}", output.stdout, output.stderr).to_lowercase();
    haystack.contains("unknown session")
        || haystack.contains("unknown thread")
        || haystack.contains("session") && haystack.contains("not found")
        || haystack.contains("thread") && haystack.contains("not found")
        || haystack.contains("missing rollout path")
}

#[derive(Debug)]
struct ParsedCodexOutput {
    session_id: Option<String>,
    summary: String,
    usage: Usage,
}

fn parse_codex_jsonl(stdout: &str) -> ParsedCodexOutput {
    let mut session_id = None;
    let mut messages = Vec::new();
    let mut usage = Usage::default();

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
            "thread.started" => {
                session_id = value
                    .get("thread_id")
                    .and_then(Value::as_str)
                    .map(ToOwned::to_owned)
                    .or(session_id);
            }
            "item.completed" => {
                let Some(item) = value.get("item") else {
                    continue;
                };
                let item_type = item.get("type").and_then(Value::as_str).unwrap_or_default();
                if item_type == "agent_message" {
                    if let Some(text) = item.get("text").and_then(Value::as_str) {
                        if !text.trim().is_empty() {
                            messages.push(text.trim().to_owned());
                        }
                    }
                }
            }
            "turn.completed" => {
                let usage_obj = value.get("usage").and_then(Value::as_object);
                if let Some(usage_obj) = usage_obj {
                    usage.input_tokens = read_u64(usage_obj, "input_tokens", usage.input_tokens);
                    usage.cached_input_tokens =
                        read_u64(usage_obj, "cached_input_tokens", usage.cached_input_tokens);
                    usage.output_tokens = read_u64(usage_obj, "output_tokens", usage.output_tokens);
                }
            }
            _ => {}
        }
    }

    ParsedCodexOutput {
        session_id,
        summary: messages.join("\n\n").trim().to_owned(),
        usage,
    }
}

fn read_u64(map: &serde_json::Map<String, Value>, key: &str, fallback: u64) -> u64 {
    map.get(key).and_then(Value::as_u64).unwrap_or(fallback)
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;
    use std::path::PathBuf;

    use super::super::model::CommonConfig;
    use super::*;

    fn config() -> CodexConfig {
        CodexConfig {
            common: CommonConfig {
                command: None,
                cwd: PathBuf::from("/tmp"),
                env: BTreeMap::new(),
                prompt_template: None,
                extra_args: Vec::new(),
                timeout: None,
            },
            model: Some("gpt-5-codex".to_owned()),
            model_reasoning_effort: Some("high".to_owned()),
            search: true,
            dangerously_bypass_approvals_and_sandbox: true,
        }
    }

    #[test]
    fn builds_resume_args() {
        let args = build_args(
            &config(),
            Some(&Session {
                implementation: ImplementationKind::Codex,
                session_id: "sess-1".to_owned(),
                cwd: PathBuf::from("/tmp"),
            }),
        );
        assert_eq!(args[0], "--search");
        assert!(args.iter().any(|value| value == "resume"));
        assert!(args.iter().any(|value| value == "sess-1"));
    }

    #[test]
    fn parses_codex_jsonl() {
        let parsed = parse_codex_jsonl(
            r#"{"type":"thread.started","thread_id":"t1"}
{"type":"item.completed","item":{"type":"agent_message","text":"hello"}}
{"type":"turn.completed","usage":{"input_tokens":1,"cached_input_tokens":2,"output_tokens":3}}"#,
        );
        assert_eq!(parsed.session_id.as_deref(), Some("t1"));
        assert_eq!(parsed.summary, "hello");
        assert_eq!(parsed.usage.input_tokens, 1);
        assert_eq!(parsed.usage.cached_input_tokens, 2);
        assert_eq!(parsed.usage.output_tokens, 3);
    }

    #[test]
    fn detects_unknown_session() {
        let output = ProcessOutput {
            stdout: String::new(),
            stderr: "session abc not found".to_owned(),
            exit_code: Some(1),
            timed_out: false,
        };
        assert!(is_unknown_session(&output));
    }
}
