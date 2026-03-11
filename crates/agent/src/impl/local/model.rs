use std::collections::BTreeMap;
use std::path::PathBuf;
use std::time::Duration;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ImplementationKind {
    Codex,
    Claude,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Session {
    pub implementation: ImplementationKind,
    pub session_id: String,
    pub cwd: PathBuf,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum BillingMode {
    Api,
    Subscription,
    Unknown,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Usage {
    pub input_tokens: u64,
    pub cached_input_tokens: u64,
    pub output_tokens: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Request {
    pub prompt: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Response {
    pub implementation: ImplementationKind,
    pub text: String,
    pub session: Option<Session>,
    pub usage: Option<Usage>,
    pub provider: Option<String>,
    pub model: Option<String>,
    pub billing_mode: BillingMode,
    pub raw_stdout: String,
    pub raw_stderr: String,
    pub exit_code: Option<i32>,
    pub timed_out: bool,
    pub retry_without_session: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CommonConfig {
    pub command: Option<String>,
    pub cwd: PathBuf,
    pub env: BTreeMap<String, String>,
    pub prompt_template: Option<String>,
    pub extra_args: Vec<String>,
    pub timeout: Option<Duration>,
}

impl CommonConfig {
    pub fn timeout_secs(&self) -> Option<u64> {
        self.timeout.map(|value| value.as_secs())
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CodexConfig {
    pub common: CommonConfig,
    pub model: Option<String>,
    pub model_reasoning_effort: Option<String>,
    pub search: bool,
    pub dangerously_bypass_approvals_and_sandbox: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ClaudeConfig {
    pub common: CommonConfig,
    pub model: Option<String>,
    pub effort: Option<String>,
    pub chrome: bool,
    pub max_turns_per_run: Option<u32>,
    pub dangerously_skip_permissions: bool,
    pub instructions_file_path: Option<PathBuf>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ImplementationConfig {
    Codex(CodexConfig),
    Claude(ClaudeConfig),
}

impl ImplementationConfig {
    pub fn kind(&self) -> ImplementationKind {
        match self {
            Self::Codex(_) => ImplementationKind::Codex,
            Self::Claude(_) => ImplementationKind::Claude,
        }
    }

    pub fn common(&self) -> &CommonConfig {
        match self {
            Self::Codex(config) => &config.common,
            Self::Claude(config) => &config.common,
        }
    }
}
