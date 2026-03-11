# Evolution Event: Workflow organization and execution semantics extracted

## Date
2026-03-11

## Task
TASK-RUST-AGENT-EXECUTION-SPEC-001

## Summary
Extracted a separate Rust workflow crate for organization and execution semantics. The new spec captures the company-scoped work graph, the ancestry-based interpretation of issues, and the execution formalism for wakeups, issue locks, heartbeat runs, and resumable sessions, while depending only on the agent interface.

## Artifacts
- `crates/workflow/Cargo.toml`
- `crates/workflow/src/spec.rs`
- `crates/workflow/src/spec/organization.rs`
- `crates/workflow/src/spec/execution.rs`
- `crates/agent/src/spec.rs`
- `docs/decisions/TASK-RUST-AGENT-EXECUTION-SPEC-001.md`

## Evidence
- Source behavior extracted from:
  - `server/src/services/heartbeat.ts`
  - `server/src/services/issues.ts`
  - `server/src/services/agents.ts`
  - `packages/db/src/schema/agents.ts`
  - `packages/db/src/schema/issues.ts`
  - `packages/db/src/schema/goals.ts`
  - `packages/db/src/schema/projects.ts`
  - `packages/db/src/schema/heartbeat_runs.ts`
  - `packages/db/src/schema/agent_task_sessions.ts`
  - `packages/db/src/schema/agent_wakeup_requests.ts`
  - `skills/paperclip/SKILL.md`
  - `docs/start/core-concepts.md`
- Validation:
  - `cargo fmt`
  - `cargo test`

## Assumptions
- The relevant execution semantics are issue-centric rather than calendar-centric.
- “Histomorphism over project definition” is best modeled here as issue interpretation with ancestry-retaining scope derivation.
- The workflow crate should couple only to the abstract agent interface, not to any concrete agent runtime implementation.
- Hiring and training are intentionally excluded from this extraction slice.
