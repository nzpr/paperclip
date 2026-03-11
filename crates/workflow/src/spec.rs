//! Denotational specification for workflow semantics.
//!
//! This crate depends only on the agent interface. Concrete agent runtimes stay
//! behind the `agent` crate.

pub use agent::spec::AgentAlg;

pub mod execution;
pub mod organization;
