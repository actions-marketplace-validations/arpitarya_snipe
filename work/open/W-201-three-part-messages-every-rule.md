---
type: Handoff
name: W-201
description: "Arpit, 2026-12-16 (Cowork voice): rewrite every rule's message into L12's three parts, across all packs, then remove the migration switch."
item: W-201
filed: 2026-12-16
filed_by: "Arpit (Cowork voice, Opus 5.5)"
updated: 2026-12-16
updated_by: "Claude Code (Sonnet 5.5)"
ball: agent
---

# W-201 — Every rule's message rewritten for L12

## At a glance

| step | what we do | what it gives us | state |
|---|---|---|---|
| 1 | List every rule's message: 1,952 `message:` lines in `packs/*/rules` today, plus native rules | the size of the job | ⏳ |
| 2 | Rewrite them pack by pack into `what`, `why`, `after_fix`, each proven by `snipe test` | every message explains itself | ⏳ |
| 3 | Remove W-200's migration switch; a plain-string `message:` no longer loads | the law is total | ⏳ |

**Arpit, 2026-12-16 (voice):** *"Create work items so that L9 and L10 can be implemented for all the laws."*

**Model:** Sonnet, one pack per session; Opus reviews a sample of each pack.

## Goal

Every first-party rule in all 27 packs, and every native and engine rule, carries an L12 message.

## Definition of done

| DoD | what | state |
|---|---|---|
| 1 · packs | all packs pass `snipe test` with W-200's checks on | ⏳ |
| 2 · natives | `crates/snipe-native` messages in three parts | ⏳ |
| 3 · switch | migration switch gone; SR-LAW-12's veto command prints nothing | ⏳ |

## Blockers

None. W-200 (the schema and the checks) closed 2026-12-16. The loader takes both forms until step 3; `snipe test` checks only the three-part rules, so each pack it converts is proven as it goes. Count first: the packs hold 2,973 rule files, not 1,952 `message:` lines (a rule can carry more than one).

## Record affected

No SR affected beyond SR-LAW-12's consequence line.

## Hazards

- `why` must not be the rule title reworded. Write it from the rule's docs, not from its name.
- A mechanical rewrite will pass the empty checks and fail the spirit; review samples.
