# Evolution Event: Project-definition graph semantics extracted and team narrowed to solution interpretation

## Date
2026-03-11

## Task
TASK-RUST-TEAM-GRAPH-SPEC-001

## Summary
Introduced a `project` crate for project-definition graph semantics. The project graph may contain optional unresolved nodes, the owner can correct that graph directly, any owner-visible project data point can receive commentary through a stable address, and the `team` crate now interprets the project as a solution via a histomorphic pass while project management coordinates and escalates unresolved decisions back to the owner.

## Artifacts
- `crates/project/src/spec/definition.rs`
- `crates/team/src/spec/management.rs`
- `crates/team/src/spec/solution.rs`
- `crates/owner/src/spec/authoring.rs`
- `docs/decisions/TASK-RUST-TEAM-GRAPH-SPEC-001.md`

## Evidence
- Source behavior inferred from and aligned with:
  - `server/src/services/heartbeat.ts`
  - `server/src/services/issues.ts`
  - `docs/guides/board-operator/managing-tasks.md`
  - `docs/api/issues.md`
  - `docs/api/goals-and-projects.md`
- Validation:
  - `cargo fmt`
  - `cargo test`

## Assumptions
- Planning is iterative and owner-visible.
- Not every graph node is fully decided when first introduced.
- Owner commentary must survive graph refinement and node filling.
- The execution/dependency graph is part of the project definition, not owned by the team layer.
- Project-manager coordination is a semantic role over the graph, not just a UI convenience.
