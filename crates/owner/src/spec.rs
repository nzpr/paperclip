//! Denotational specification for owner-authored work definition.
//!
//! This crate describes how a human owner defines work that enters the
//! workflow graph. It depends only on workflow semantics.

pub use workflow::spec::{execution, organization, AgentAlg};

pub mod authoring;
pub mod intent;
