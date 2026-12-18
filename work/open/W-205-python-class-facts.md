---
type: Handoff
name: W-205
description: "Arpit, 2026-12-18 (Cowork voice): build W-177's option B — methods, parameters and decorators in the graph's Python class facts, so the class rows follow an imported base."
item: W-205
filed: 2026-12-18
filed_by: "Arpit (Cowork voice, Opus 5.5)"
updated: 2026-12-18
updated_by: "Cowork (Opus 5.5)"
ball: agent
---

# W-205 — Python class facts across files

## At a glance

| step | what we do | what it gives us | state |
|---|---|---|---|
| 1 | Extend `PyClass` (`crates/snipe-graph/src/facts.rs`) with methods (name, parameters with kinds and defaults, decorators) and class decorators; bump `FACTS_VERSION` | an imported class's shape | ⏳ |
| 2 | `py_classes.rs` follows an imported base through the graph (the per-file rule asks, as `Asked` already does) | the "not with an imported base" limit lifted | ⏳ |
| 3 | The 17 rows of [the proposal](../proposals/python-type-checker.md) §1 re-pinned; each rule page updated | what each rule reads, stated | ⏳ |

**Arpit, 2026-12-18 (voice):** *"Let's file this as work item. Whatever you proposed sounds good."*

**Model:** Opus.

## Goal

SR-PY-INFERENCE decision 8 built as ruled: class facts from the project graph, no type checker.

## Definition of done

| DoD | what | state |
|---|---|---|
| 1 · facts | the new fields, cached by content (L5); cold vs warm byte-identical | ⏳ |
| 2 · rules | the class rows follow imported bases only when `py/project` is on (L8: a default-preset cold check pays nothing) | ⏳ |
| 3 · tests | `snipe test packs/python`; `cargo test -p snipe-graph -p snipe-native` | ⏳ |

## Blockers

None.

## Record affected

[SR-PY-INFERENCE](../../records/0120_python-inference.md) decision 8 (*As built*), [SR-MODULE-GRAPH](../../records/0122_module-graph.md) decision 12.

## Hazards

- A base reached through `*` imports, `__getattr__` or a call is not followed: the rule stays silent, never guesses.
- The call-return rows stay open ([compare](../compare/python-type-checker.compare.md)).
