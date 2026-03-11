# Evolution Event: Owner task-definition semantics extracted

## Date
2026-03-11

## Task
TASK-RUST-OWNER-SPEC-001

## Summary
Extracted a separate Rust `owner` crate for the semantics of human-authored work definition. The crate describes owner intent, goal/project/task authoring, annotations such as comments and mentions, and projection of those mutations into workflow-visible signals.

## Artifacts
- `crates/owner/Cargo.toml`
- `crates/owner/src/spec.rs`
- `crates/owner/src/spec/intent.rs`
- `crates/owner/src/spec/authoring.rs`
- `docs/decisions/TASK-RUST-OWNER-SPEC-001.md`

## Evidence
- Source behavior extracted from:
  - `server/src/routes/issues.ts`
  - `server/src/routes/projects.ts`
  - `server/src/routes/goals.ts`
  - `server/src/services/issues.ts`
  - `docs/api/issues.md`
  - `docs/api/goals-and-projects.md`
  - `docs/guides/board-operator/managing-tasks.md`
- Validation:
  - `cargo fmt`
  - `cargo test`

## Assumptions
- Human task definition is a declaration layer over workflow state.
- Assignment, comments, and mentions are the primary owner-to-workflow projection mechanisms.
- The owner crate should depend only on workflow semantics.
