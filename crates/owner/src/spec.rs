//! Denotational specification for owner-authored work definition.
//!
//! This crate describes how a human owner defines and revises projects, then
//! interacts with the team interpretation of those projects.

pub use project::spec as project;
pub use team::spec::{execution, management, organization, solution, AgentAlg};

pub mod authoring;
pub mod intent;
