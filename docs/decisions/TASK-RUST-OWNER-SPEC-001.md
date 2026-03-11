# Decision: Model human task definition as an owner crate over team planning

## Task
TASK-RUST-OWNER-SPEC-001

## Date
2026-03-11

## Context
The next semantic slice is how a human owner defines work: creating goals, projects, workspaces, issues, assignments, and comments that enter the team planning system. This is not the same as team execution, and it is not part of the agent abstraction.

## Options Considered
- Keep owner-authored task definition embedded inside the team crate.
- Extract a separate owner crate that depends only on team semantics.

## Decision
Create `crates/owner` as a separate crate for owner-authored task definition semantics, depending only on `team`.

## Reasoning
Owner input is its own layer:
- it is declarative rather than executable
- it allocates and refines work graph nodes
- it projects into team planning through assignments, comments, and mentions

That boundary keeps human authoring distinct from team scheduling and agent execution.

## Consequences
- The repo now has three semantic layers: `agent`, `team`, `owner`.
- Owner semantics can evolve without polluting team or agent abstractions.
- The crate currently captures denotational structure only; no runtime implementation was added.

## Scope
Task-specific

## Links
- Related ADR:
- Related evolution event: `evolution/events/2026-03-11-owner-spec-crate.md`
- Evidence (files/tests):
  - `crates/owner/src/spec.rs`
  - `crates/owner/src/spec/intent.rs`
  - `crates/owner/src/spec/authoring.rs`
  - `server/src/routes/issues.ts`
  - `server/src/routes/projects.ts`
  - `server/src/routes/goals.ts`
  - `server/src/services/issues.ts`
  - `docs/api/issues.md`
  - `docs/api/goals-and-projects.md`
  - `docs/guides/board-operator/managing-tasks.md`
