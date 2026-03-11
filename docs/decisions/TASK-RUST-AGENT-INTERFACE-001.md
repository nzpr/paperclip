# Decision: Extract a standalone Rust crate around generic agent behavior

## Task
TASK-RUST-AGENT-INTERFACE-001

## Date
2026-03-11

## Context
The goal was to extract the Codex/Claude interaction behavior into a Rust crate without binding the crate identity to a particular product or transport. The user asked for the crate boundary to be defined by a colocated denotational spec and for the spec to describe agent behavior, with local Codex and Claude kept as one implementation family.

## Options Considered
- Port the entire Paperclip heartbeat/control-plane stack into Rust.
- Extract a generic agent crate whose current implementation family is local Codex and Claude, with the spec colocated in the crate.

## Decision
Create a standalone crate `crates/agent` defined by `src/spec.rs`, with runtime implementation grouped under `src/impl/` and concrete local Codex/Claude behavior isolated under `src/impl/local/`.

## Reasoning
The user asked for an agent, not a crate named after a particular implementation detail. This shape preserves the real invocation contracts from the existing adapters while keeping the public abstraction generic:
- the spec defines agent behavior instead of a local transport
- the concrete implementation details live under `impl/local`
- session resume semantics are preserved
- the library API is portable beyond the original TypeScript control plane

## Consequences
Expected impacts and risks.
- The crate is useful immediately for local CLI-backed agents.
- It does not yet include Paperclip API skill injection, heartbeat orchestration, or UI bindings.
- Claude/Codex CLI flag drift remains an external compatibility risk and is intentionally surfaced at the crate boundary.

## Scope
Task-specific

## Links
- Related ADR:
- Related evolution event: `evolution/events/2026-03-11-rust-agent-interface-crate.md`
- Evidence (files/tests):
  - `crates/agent/src/spec.rs`
  - `crates/agent/src/lib.rs`
  - `crates/agent/src/impl/mod.rs`
  - `crates/agent/src/impl/local/mod.rs`
  - `crates/agent/src/impl/local/codex.rs`
  - `crates/agent/src/impl/local/claude.rs`
  - `packages/adapters/codex-local/src/server/execute.ts`
  - `packages/adapters/claude-local/src/server/execute.ts`
  - `packages/adapters/codex-local/src/server/parse.ts`
  - `packages/adapters/claude-local/src/server/parse.ts`
