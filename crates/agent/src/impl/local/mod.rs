mod claude;
mod codex;
mod model;
mod process;
mod template;

use std::path::Path;

use thiserror::Error;

pub use model::{
    BillingMode, ClaudeConfig, CodexConfig, CommonConfig, ImplementationConfig, ImplementationKind,
    Request, Response, Session, Usage,
};
use process::{run_process, ProcessError, ProcessOutput};
use template::PromptRenderer;

use crate::spec::{AgentAlg, InvocationAlg, OutputParseAlg, PromptRenderAlg};

#[derive(Debug, Error)]
pub enum AgentError {
    #[error(
        "session implementation {session_implementation:?} does not match config implementation {config_implementation:?}"
    )]
    SessionImplementationMismatch {
        session_implementation: ImplementationKind,
        config_implementation: ImplementationKind,
    },
    #[error("failed to run implementation process: {0}")]
    Process(#[from] ProcessError),
}

#[derive(Debug, Default, Clone, Copy)]
pub struct Agent;

impl Agent {
    fn command_for_config(config: &ImplementationConfig) -> String {
        match config {
            ImplementationConfig::Codex(config) => config
                .common
                .command
                .clone()
                .unwrap_or_else(|| "codex".to_owned()),
            ImplementationConfig::Claude(config) => config
                .common
                .command
                .clone()
                .unwrap_or_else(|| "claude".to_owned()),
        }
    }

    fn resume_session<'a>(
        config: &ImplementationConfig,
        session: Option<&'a Session>,
    ) -> Result<Option<&'a Session>, AgentError> {
        let Some(session) = session else {
            return Ok(None);
        };
        if session.implementation != config.kind() {
            return Err(AgentError::SessionImplementationMismatch {
                session_implementation: session.implementation,
                config_implementation: config.kind(),
            });
        }
        if session.cwd != config.common().cwd {
            return Ok(None);
        }
        Ok(Some(session))
    }

    fn run_once(
        config: &ImplementationConfig,
        prompt: &str,
        session: Option<&Session>,
    ) -> Result<ProcessOutput, AgentError> {
        let command = Self::command_for_config(config);
        let args = match config {
            ImplementationConfig::Codex(config) => codex::build_args(config, session),
            ImplementationConfig::Claude(config) => claude::build_args(config, session),
        };
        let output = run_process(
            &command,
            &args,
            Path::new(&config.common().cwd),
            &config.common().env,
            prompt,
            config.common().timeout,
        )?;
        Ok(output)
    }
}

impl AgentAlg for Agent {
    type Config = ImplementationConfig;
    type Request = Request;
    type Session = Session;
    type Response = Response;
    type Error = AgentError;

    fn respond(
        &self,
        config: &Self::Config,
        request: &Self::Request,
        session: Option<&Self::Session>,
    ) -> Result<Self::Response, Self::Error> {
        let prompt =
            PromptRenderer.render_prompt(config.common().prompt_template.as_deref(), request);
        let resume_session = Self::resume_session(config, session)?;
        let initial = Self::run_once(config, &prompt, resume_session)?;

        let should_retry_without_session = match (config, resume_session) {
            (ImplementationConfig::Codex(_), Some(_)) => codex::is_unknown_session(&initial),
            (ImplementationConfig::Claude(_), Some(_)) => claude::is_unknown_session(&initial),
            _ => false,
        };

        let (output, retried) = if should_retry_without_session {
            (Self::run_once(config, &prompt, None)?, true)
        } else {
            (initial, false)
        };

        let response = match config {
            ImplementationConfig::Codex(config) => codex::parse_output(config, &output, retried),
            ImplementationConfig::Claude(config) => claude::parse_output(config, &output, retried),
        };

        Ok(response)
    }
}

impl InvocationAlg for Agent {
    type Config = ImplementationConfig;
    type Request = Request;
    type Session = Session;
    type Plan = (String, Vec<String>, String);

    fn build_plan(
        &self,
        config: &Self::Config,
        request: &Self::Request,
        session: Option<&Self::Session>,
    ) -> Self::Plan {
        let prompt =
            PromptRenderer.render_prompt(config.common().prompt_template.as_deref(), request);
        let session = Self::resume_session(config, session).ok().flatten();
        let command = Self::command_for_config(config);
        let args = match config {
            ImplementationConfig::Codex(config) => codex::build_args(config, session),
            ImplementationConfig::Claude(config) => claude::build_args(config, session),
        };
        (command, args, prompt)
    }
}

impl OutputParseAlg for Agent {
    type Config = ImplementationConfig;
    type RawOutput = ProcessOutput;
    type Session = Session;
    type Response = Response;

    fn parse_output(&self, config: &Self::Config, output: &Self::RawOutput) -> Self::Response {
        match config {
            ImplementationConfig::Codex(config) => codex::parse_output(config, output, false),
            ImplementationConfig::Claude(config) => claude::parse_output(config, output, false),
        }
    }

    fn is_unknown_session(
        &self,
        config: &Self::Config,
        output: &Self::RawOutput,
        _session: &Self::Session,
    ) -> bool {
        match config {
            ImplementationConfig::Codex(_) => codex::is_unknown_session(output),
            ImplementationConfig::Claude(_) => claude::is_unknown_session(output),
        }
    }
}
