# Decision: Define identity as OCAP semantics, not roles or memberships

## Task
TASK-RUST-IDENTITY-OCAP-SPEC-001

## Date
2026-03-11

## Context
The remaining DD slice worth extracting is identity, but it should not be modeled as corporate auth machinery. The target system wants capability-based authority, concise semantics, and no ambient role model.

## Decision
Add a standalone `crates/identity` crate with a minimal OCAP spec:
- authority-bearing capabilities
- attenuation / delegation
- claim-based capability bootstrap
- revocation

## Reasoning
In this model, identity matters only as possession of authority-bearing references. Roles, memberships, and ACL-style checks are control-plane policy, not denotational core. OCAP is the correct base because it makes authority explicit, compositional, and attenuable.

## Consequences
- The identity slice is dependency-free and generic.
- Authorization is modeled through capabilities, not ambient principal lookup.
- Invite/join style bootstrap is reduced to capability claims rather than user-management workflow.

## Scope
Task-specific

## Links
- Related ADR:
- Related evolution event: `evolution/events/2026-03-11-identity-ocap-spec.md`
- Evidence (files/tests):
  - `crates/identity/src/spec.rs`
  - `crates/identity/src/spec/ocap.rs`
