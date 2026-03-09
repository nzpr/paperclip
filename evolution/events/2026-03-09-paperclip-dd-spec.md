# Evolution Event: Paperclip denotational design extraction

## Date
2026-03-09

## Task
TASK-DD-PAPERCLIP-RUST-001

## Summary
Extracted a repository-backed denotational design spec for the full Paperclip product as a Rust source artifact, centered on control-plane semantics and expanded to cover UI, CLI, onboarding, portability, adapters, secrets, and runtime orchestration.

## Artifacts
- `docs/specs/paperclip_control_plane_dd.rs`
- `docs/decisions/TASK-DD-PAPERCLIP-RUST-001.md`

## Evidence
- Product/docs baseline:
  - `README.md`
  - `doc/SPEC.md`
  - `doc/SPEC-implementation.md`
  - `docs/start/core-concepts.md`
  - `docs/start/architecture.md`
  - `docs/api/authentication.md`
  - `docs/cli/overview.md`
  - `docs/adapters/overview.md`
- Schema:
  - `packages/db/src/schema/companies.ts`
  - `packages/db/src/schema/agents.ts`
  - `packages/db/src/schema/goals.ts`
  - `packages/db/src/schema/projects.ts`
  - `packages/db/src/schema/project_workspaces.ts`
  - `packages/db/src/schema/issues.ts`
  - `packages/db/src/schema/issue_comments.ts`
  - `packages/db/src/schema/labels.ts`
  - `packages/db/src/schema/issue_labels.ts`
  - `packages/db/src/schema/approvals.ts`
  - `packages/db/src/schema/approval_comments.ts`
  - `packages/db/src/schema/issue_approvals.ts`
  - `packages/db/src/schema/heartbeat_runs.ts`
  - `packages/db/src/schema/heartbeat_run_events.ts`
  - `packages/db/src/schema/agent_runtime_state.ts`
  - `packages/db/src/schema/agent_task_sessions.ts`
  - `packages/db/src/schema/agent_wakeup_requests.ts`
  - `packages/db/src/schema/cost_events.ts`
  - `packages/db/src/schema/company_memberships.ts`
  - `packages/db/src/schema/principal_permission_grants.ts`
  - `packages/db/src/schema/invites.ts`
  - `packages/db/src/schema/join_requests.ts`
  - `packages/db/src/schema/company_secrets.ts`
  - `packages/db/src/schema/company_secret_versions.ts`
- Runtime/services:
  - `server/src/services/companies.ts`
  - `server/src/services/access.ts`
  - `server/src/services/agents.ts`
  - `server/src/services/projects.ts`
  - `server/src/services/goals.ts`
  - `server/src/services/issues.ts`
  - `server/src/services/approvals.ts`
  - `server/src/services/heartbeat.ts`
  - `server/src/services/costs.ts`
  - `server/src/services/dashboard.ts`
  - `server/src/services/secrets.ts`
  - `server/src/services/company-portability.ts`
- Auth/surfaces:
  - `server/src/middleware/auth.ts`
  - `server/src/app.ts`
  - `server/src/routes/access.ts`
  - `ui/src/App.tsx`
  - `cli/src/index.ts`
  - `packages/adapter-utils/src/types.ts`

## Assumptions
- The DD models currently implemented semantics first, even where older draft specs describe broader future intent.
- UI and CLI are modeled as semantic surfaces and projections, not framework-specific render trees or parser details.
- Open questions not resolved in code were excluded from hard semantic commitments.
