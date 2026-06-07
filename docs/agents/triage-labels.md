# Triage Labels

The skills speak in terms of five canonical triage roles. This file maps those roles to the vocabulary used for this repo's issue tracker.

Segments tasks do not use issue labels in the current tool API, so treat these as canonical state names to use in task titles, bodies, and summaries when triage state needs to be recorded.

| Label in mattpocock/skills | Vocabulary in this repo | Meaning                                  |
| -------------------------- | ----------------------- | ---------------------------------------- |
| `needs-triage`             | `needs-triage`          | Maintainer needs to evaluate this issue  |
| `needs-info`               | `needs-info`            | Waiting on reporter for more information |
| `ready-for-agent`          | `ready-for-agent`       | Fully specified, ready for an AFK agent  |
| `ready-for-human`          | `ready-for-human`       | Requires human implementation            |
| `wontfix`                  | `wontfix`               | Will not be actioned                     |

When a skill mentions a role, use the corresponding vocabulary string from this table.
