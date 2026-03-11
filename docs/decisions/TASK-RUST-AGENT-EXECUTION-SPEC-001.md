# Decision: Model organization and execution as a workflow crate over the agent interface

## Task
TASK-RUST-AGENT-EXECUTION-SPEC-001

## Date
2026-03-11

## Context
The next extraction target was not hiring, onboarding, or other product ceremony. The user wanted the part that actually makes an agent company executable: organization shape, work decomposition, issue ancestry, wakeup coalescing, execution locking, run lifecycle, and resumable session semantics.

## Options Considered
- Describe the product in business terms such as hiring, training, and governance workflows.
- Extract only the execution-bearing semantics: organization graph, work graph, and heartbeat/run/session formalism.

## Decision
Create a separate `crates/workflow` crate for organization and execution semantics, and make it depend only on the `agent` crate's interface surface.

## Reasoning
The interesting invariant in this repo is not “a company hires employees.” It is:
- work is arranged as trees and scopes
- agents operate over inherited task context
- wakeups are coalesced or deferred according to execution ownership
- issue execution is serialized
- resumable state is tracked globally and per task

Those semantics belong to workflow composition, not to the agent abstraction itself. Splitting them into a `workflow` crate preserves the correct dependency direction: workflow interprets work and invokes agents through the abstract `agent` interface only.

## Consequences
- The workflow crate now names the real execution model directly.
- The agent crate stays focused on generic agent behavior plus concrete runtime implementations.
- Local Codex/Claude remain just one implementation family beneath the agent interface.
- Business-process surfaces such as hiring remain out of scope for this extraction slice.

## Scope
Task-specific

## Links
- Related ADR:
- Related evolution event: `evolution/events/2026-03-11-agent-organization-execution-spec.md`
- Evidence (files/tests):
  - `crates/workflow/src/spec.rs`
  - `crates/workflow/src/spec/organization.rs`
  - `crates/workflow/src/spec/execution.rs`
  - `crates/agent/src/spec.rs`
  - `server/src/services/heartbeat.ts`
  - `server/src/services/issues.ts`
  - `server/src/services/agents.ts`
  - `packages/db/src/schema/agents.ts`
  - `packages/db/src/schema/issues.ts`
  - `packages/db/src/schema/heartbeat_runs.ts`
  - `skills/paperclip/SKILL.md`
