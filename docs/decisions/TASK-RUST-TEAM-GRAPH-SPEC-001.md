# Decision: Represent project definition as an owner-visible dependency graph, with team as interpretation to solution

## Task
TASK-RUST-TEAM-GRAPH-SPEC-001

## Date
2026-03-11

## Context
The owner wants to see a project as a dependency graph, not a hidden decomposition. The team should decompose owner-defined work, analyse it, make suggestions, and build an execution graph. The owner should be able to review that graph, correct it, and have the team revise the plan. Some nodes may be intentionally unresolved until a later decision is made. A project manager should coordinate the graph and escalate to the owner when authority or information is insufficient.

## Options Considered
- Treat planning as a fixed, fully decided DAG generated in one shot.
- Treat planning as a reviewable dependency graph that may contain optional unresolved nodes.

## Decision
Introduce `crates/project` to own project-definition semantics, and narrow `crates/team` to interpretation and management:
- project dependency-graph semantics
- optional fillable nodes
- stable addresses for all owner-visible project data
- project revision and commentary over arbitrary project data points
- team histomorphism from project definition to solution
- project manager coordination and escalation over the solution

## Reasoning
The project graph has to survive revision independently of whatever team currently interprets it. Optional unresolved nodes are necessary because a project often reserves a dependency position before the team can safely choose one implementation branch. Modeling those nodes inside the project definition avoids graph churn and preserves owner-visible continuity during review. Stable data-point addresses are necessary for owner commentary; otherwise comments become detached every time the project is revised or a placeholder node is filled. The team then becomes the correct algebraic layer: a histomorphic interpretation from project definition to solution.

## Consequences
- The project crate now owns the execution/dependency graph as project definition.
- The team crate now distinguishes project definition from solution/execution.
- Owner review is project-graph-native rather than a lossy text approval step.
- Any owner-visible project datum is now commentable through a stable reference.
- Project management and escalation become explicit semantics instead of hidden process assumptions.

## Scope
Task-specific

## Links
- Related ADR:
- Related evolution event: `evolution/events/2026-03-11-team-graph-spec.md`
- Evidence (files/tests):
  - `crates/project/src/spec/definition.rs`
  - `crates/team/src/spec/management.rs`
  - `crates/team/src/spec/solution.rs`
  - `crates/owner/src/spec.rs`
  - `crates/owner/src/spec/authoring.rs`
  - `server/src/services/heartbeat.ts`
  - `server/src/services/issues.ts`
  - `docs/guides/board-operator/managing-tasks.md`
