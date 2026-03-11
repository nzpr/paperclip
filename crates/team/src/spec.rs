//! Denotational specification for team semantics.
//!
//! This crate depends on the generic agent interface and project definition
//! semantics. Concrete agent runtimes stay behind the `agent` crate. The team
//! layer interprets project definitions into solutions.

pub use agent::spec::AgentAlg;
pub use project::spec as project;

pub mod execution;
pub mod management;
pub mod organization;
pub mod solution;
