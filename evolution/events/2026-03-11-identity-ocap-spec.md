# Evolution Event: OCAP identity spec extracted

## Date
2026-03-11

## Task
TASK-RUST-IDENTITY-OCAP-SPEC-001

## Summary
Added a standalone `identity` crate defining concise object-capability semantics: capabilities as authority-bearing references, attenuation for delegation, claim-based capability bootstrap, and revocation.

## Artifacts
- `crates/identity/src/spec.rs`
- `crates/identity/src/spec/ocap.rs`
- `docs/decisions/TASK-RUST-IDENTITY-OCAP-SPEC-001.md`

## Evidence
- Validation:
  - `cargo fmt`
  - `cargo test`

## Assumptions
- Authority should be explicit and transferable.
- Ambient roles, memberships, and ACLs are not part of the denotational core.
