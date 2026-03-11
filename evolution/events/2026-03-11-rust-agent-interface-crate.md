# Evolution Event: Generic Rust agent crate extracted

## Date
2026-03-11

## Task
TASK-RUST-AGENT-INTERFACE-001

## Summary
Extracted a standalone Rust crate implementing generic agent behavior from the existing Codex/Claude adapters, with a colocated denotational spec defining the crate boundary and local Codex/Claude code grouped under `src/impl/local/`.

## Artifacts
- `crates/agent/Cargo.toml`
- `crates/agent/src/spec.rs`
- `crates/agent/src/lib.rs`
- `crates/agent/src/impl/mod.rs`
- `crates/agent/src/impl/local/mod.rs`
- `crates/agent/src/impl/local/codex.rs`
- `crates/agent/src/impl/local/claude.rs`
- `crates/agent/src/impl/local/process.rs`
- `crates/agent/src/impl/local/template.rs`
- `docs/decisions/TASK-RUST-AGENT-INTERFACE-001.md`

## Evidence
- Source behavior extracted from:
  - `packages/adapters/codex-local/src/server/execute.ts`
  - `packages/adapters/codex-local/src/server/parse.ts`
  - `packages/adapters/codex-local/src/server/index.ts`
  - `packages/adapters/claude-local/src/server/execute.ts`
  - `packages/adapters/claude-local/src/server/parse.ts`
  - `packages/adapters/claude-local/src/server/index.ts`
  - `packages/adapter-utils/src/types.ts`
  - `docs/adapters/codex-local.md`
  - `docs/adapters/claude-local.md`
- Validation:
  - `cargo fmt`
  - `cargo test`

## Assumptions
- The current implementation family is intentionally synchronous and local-process based.
- Prompt rendering is narrowed to the request/response use case and does not recreate the full orchestration templating surface.
- Session resume is modeled around `(implementation kind, cwd, session id)`, which matches the current adapter behavior closely enough for extraction.
