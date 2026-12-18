---
type: Handoff
name: W-204
description: "Arpit, 2026-12-18 (Cowork voice): build W-189's option A — a per-function flow walk for JavaScript, ported from the Python pass — and the two rules that wait on it."
item: W-204
filed: 2026-12-18
filed_by: "Arpit (Cowork voice, Opus 5.5)"
updated: 2026-12-18
updated_by: "Cowork (Opus 5.5)"
ball: agent
---

# W-204 — A flow walk for JavaScript, and the two rules on it

## At a glance

| step | what we do | what it gives us | state |
|---|---|---|---|
| 1 | `js_flow` in `crates/snipe-semantic`: one function at a time, in execution order — branches join, loops walk twice, `try`/`catch`/`finally`, early exits; `await` and `yield` are suspension points | the routes through a function | ⏳ |
| 2 | `js/require-atomic-updates` (with ESLint's `allowProperties`) | a value read before a suspension and written after it | ⏳ |
| 3 | `js/no-multiple-promise-resolver-calls` | `resolve`/`reject` reached twice on one path | ⏳ |
| 4 | Pin behaviour from ESLint's and the upstream tests (read, never copied; L2); run on the corpus | false positives counted | ⏳ |

**Arpit, 2026-12-18 (voice):** *"Let's file this as work item. Whatever you proposed sounds good."* — on [the proposal](../proposals/js-code-path-graph.md).

**Model:** Opus.

## Goal

[SR-CODE-PATH-GRAPH](../../records/0121_code-path-graph.md) built as accepted: the two rules, `stability: preview`, in no preset.

## Definition of done

| DoD | what | state |
|---|---|---|
| 1 · pass | `js_flow` built only when a rule that asks is on (L8); `check_cold_10k` unchanged with default presets | ⏳ |
| 2 · rules | both rules with three-part messages (L12), smallest span (L13), fix per L4 | ⏳ |
| 3 · tests | `snipe test packs/js` and `cargo test -p snipe-semantic -p snipe-native` pass | ⏳ |
| 4 · parity | both rows marked built in `work/proposals/rule-parity/*.csv` | ⏳ |

## Blockers

None.

## Unblocks

[W-102](W-102-guidance-vs-check-experiment.md) — its run waits until every rule is built.

## Record affected

[SR-CODE-PATH-GRAPH](../../records/0121_code-path-graph.md) (its *As built*), [SR-RULE-PACKS](../../records/0101_rule-packs.md).

## Hazards

- ESLint's rule was pulled from `eslint:recommended` for false positives: keep both `preview` and out of every preset.
- One function only: nested functions, callbacks and class bodies are other walks.
- No new dependency (L11): `oxc_cfg` is prior art only.
