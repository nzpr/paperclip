# Crates Backbone

This directory holds the semantic backbone of the new system.

## Crates

- `identity`
  OCAP identity semantics. Authority is carried by capabilities, with attenuation, claims, and revocation.

- `agent`
  Generic agent interface plus the current local Codex/Claude implementation.

- `project`
  Project definition semantics. A project is an owner-visible dependency graph with optional nodes, revision, and commentary.

- `team`
  Team semantics. The team interprets a project into a solution and manages execution-oriented coordination around that solution.

- `owner`
  Owner semantics. The owner defines projects and tasks, comments on project data, and corrects what the team produces.

## Dependency Shape

```text
identity

agent

project

team -> agent, project

owner -> team, project
```

## Current Intent

This is not the full product surface of Paperclip.

It is the extracted denotational core for a new system:

- `identity` defines who can act through explicit authority.
- `owner` defines what should be built.
- `project` defines the project as structured work.
- `team` derives a solution from that project.
- `agent` provides the concrete worker interface used by the team.

Everything else can be added later as implementation or optional policy layers.
