//! Denotational specification for the agent crate.
//!
//! This crate defines agent behavior itself. Workflow and organizational
//! semantics live in a separate crate that depends only on these traits.

/// Meaning of an agent that accepts a request and yields a response plus resumable state.
pub trait AgentAlg {
    type Config;
    type Request;
    type Session;
    type Response;
    type Error;

    /// Laws:
    /// - `talk` yields assistant-visible output, execution metadata, and the next resumable session.
    /// - session continuity is a property of `(implementation_kind, cwd, session_id)`.
    /// - if a resumed session is no longer valid, the implementation may retry once without it.
    /// - prompts are rendered before invocation and remain implementation-agnostic at this level.
    fn respond(
        &self,
        config: &Self::Config,
        request: &Self::Request,
        session: Option<&Self::Session>,
    ) -> Result<Self::Response, Self::Error>;
}

/// Meaning of building an implementation-specific execution plan from abstract agent intent.
pub trait InvocationAlg {
    type Config;
    type Request;
    type Session;
    type Plan;

    /// Laws:
    /// - the plan is fully determined by implementation kind, config, request, and resumable session.
    /// - a resumable session is used only when it belongs to the same working directory.
    fn build_plan(
        &self,
        config: &Self::Config,
        request: &Self::Request,
        session: Option<&Self::Session>,
    ) -> Self::Plan;
}

/// Meaning of extracting structured output from implementation-specific stdout/stderr.
pub trait OutputParseAlg {
    type Config;
    type RawOutput;
    type Session;
    type Response;

    /// Laws:
    /// - parsing is implementation-specific but produces a common response shape.
    /// - parsing may recover assistant text from structured events or fall back to stdout/stderr summaries.
    /// - session identity is recovered from implementation output when present.
    fn parse_output(&self, config: &Self::Config, output: &Self::RawOutput) -> Self::Response;

    fn is_unknown_session(
        &self,
        config: &Self::Config,
        output: &Self::RawOutput,
        session: &Self::Session,
    ) -> bool;
}

/// Meaning of prompt rendering used across implementations.
pub trait PromptRenderAlg {
    type Request;

    /// Laws:
    /// - when a template contains `{{prompt}}`, the request prompt is substituted into that position.
    /// - otherwise the template, when present, prefixes the prompt.
    /// - rendering is deterministic for the same template and request.
    fn render_prompt(&self, template: Option<&str>, request: &Self::Request) -> String;
}
