# Issue Tracker: Segments

Issues, PRDs, and implementation tasks for this repo live in Segments.

## Project

- Project: `shellwhy`

When a Segments tool is called from this repo, it auto-scopes to the `shellwhy` project.

## Conventions

- Use `segments_ready` for "what should I work on next?" rather than listing all todos and filtering manually.
- Use `segments_create_tasks` for two or more tasks. Use `segments_create_task` for a single task.
- Always set priority when creating tasks:
  - `0` incident
  - `1` ship-critical
  - `2` standard
  - `3` extra
- Set `blocked_by` whenever a task literally cannot start until another task is done.
- Use `segments_update_task` or `segments_update_tasks` to mark work `in_progress` when claimed and `done` when landed.
- Use `segments_recent` for end-of-session summaries or recently completed work.

## When a skill says "publish to the issue tracker"

Create one or more Segments tasks in the `shellwhy` project. For PRDs or larger plans, create tracer-bullet implementation tasks rather than one vague umbrella task.

## When a skill says "fetch the relevant ticket"

Use `segments_get_task` with the task ID or unique prefix. If the user asks what to work on, use `segments_ready`.

## Labels and triage

Segments tasks do not use issue labels in the current tool API. Use the canonical triage vocabulary in `docs/agents/triage-labels.md` in task titles, bodies, or summaries when a triage state needs to be recorded.
