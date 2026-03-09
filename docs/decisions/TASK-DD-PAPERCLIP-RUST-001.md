# Decision: Scope the Paperclip DD around semantic control-plane algebras with explicit UI and CLI surfaces

## Task
TASK-DD-PAPERCLIP-RUST-001

## Date
2026-03-09

## Context
The request was to reverse-engineer the Paperclip repository and produce a denotational design spec suitable for a Rust reimplementation. The codebase spans server, UI, CLI, adapters, DB schema, invite/join onboarding, secrets, portability, and live run orchestration. A narrow backend-only spec would miss product-defining behaviors that live in UI routing, CLI operations, and adapter/runtime integration.

## Options Considered
- Focus only on the REST server and DB schema.
- Produce a full product DD covering backend invariants plus UI, CLI, adapter, and onboarding surfaces.

## Decision
Produce a full-product DD as a Rust source artifact, with the server/domain model as the semantic core and explicit algebras for board surface, agent surface, CLI facade, portability, invites/join flow, and live events.

## Reasoning
The Rust recreation target needs behavior, not just table layouts. Paperclip’s product identity depends on more than CRUD: atomic checkout, wake coalescing, issue execution locking, agent runtime session reuse, invite-to-hire flows, secret normalization, export/import portability, and the board/agent interaction surfaces. Modeling those as first-class algebras preserves the semantics that distinguish Paperclip from a generic task tracker.

## Consequences
Expected impacts and risks.
- The DD is larger than a service-only spec, but it is closer to a faithful product model.
- Some UI/CLI algebras are intentionally projection-oriented rather than pixel- or parser-specific.
- The spec emphasizes current implemented behavior over unresolved long-horizon draft spec items.

## Scope
Task-specific

## Links
- Related ADR:
- Related evolution event: `evolution/events/2026-03-09-paperclip-dd-spec.md`
- Evidence (files/tests):
  - `docs/specs/paperclip_control_plane_dd.rs`
  - `packages/db/src/schema/*`
  - `server/src/services/*`
  - `server/src/middleware/auth.ts`
  - `server/src/routes/access.ts`
  - `ui/src/App.tsx`
  - `cli/src/index.ts`
