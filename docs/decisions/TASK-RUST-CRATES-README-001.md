# Decision: Add a crates-level backbone readme

## Task
TASK-RUST-CRATES-README-001

## Date
2026-03-11

## Context
The extracted crates now form the backbone of a new project, but that structure is only implicit in the crate names and scattered task notes. A single entrypoint is needed so later work can resume from the intended semantic split.

## Decision
Add `crates/README.md` describing:
- the purpose of each crate
- the dependency direction
- the current interpretation of the extracted core

## Reasoning
The crate split is now the primary architectural skeleton. A concise readme in the `crates` directory makes that skeleton visible without forcing a reader through the decision log first.

## Consequences
- The current backbone is easier to resume later.
- The dependency shape is documented next to the crates themselves.
- The readme remains descriptive only; it does not add new semantics.

## Scope
Task-specific

## Links
- Related ADR:
- Related evolution event: `evolution/events/2026-03-11-crates-readme.md`
- Evidence (files/tests):
  - `crates/README.md`
