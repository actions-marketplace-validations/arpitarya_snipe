---
type: Handoff
name: W-207
description: "Arpit, 2026-12-18 (Cowork voice): build W-167's design (b) — keep the linked graph and relink only what an edit changed — so the one-file hook meets 300 ms at 10k; then the graph budgets."
item: W-207
filed: 2026-12-18
filed_by: "Arpit (Cowork voice, Opus 5.5)"
updated: 2026-12-18
updated_by: "Cowork (Opus 5.5)"
ball: agent
---

# W-207 — Relink only what changed

## At a glance

| step | what we do | what it gives us | state |
|---|---|---|---|
| 1 | A per-file signature hash (exports + imports); a reverse-dependency index | which edges an edit can change | ⏳ |
| 2 | An unchanged signature reruns only that file's rules; a changed one relinks its reverse dependents (early cutoff, salsa's idea, not its crate) | cost set by the edit, not the repo | ⏳ |
| 3 | The daemon, `--watch` and `snipe hook` reuse the linked graph | the hook target reachable | ⏳ |
| 4 | W-167 step 6: `graph_*` budgets at 10k and 100k from three CI `perf` runs (L8 decision 4), `bench --graph` in CI's `perf` group, a 50k+ real repo pinned (ruled 2026-11-07) | L8 budgets for the graph | ⏳ |

**Arpit, 2026-12-18 (voice):** *"Let's file this as work item. Whatever you proposed sounds good."* — design (b) of [the proposal](../proposals/graph-architecture.md).

**Model:** Opus.

## Definition of done

| DoD | what | state |
|---|---|---|
| 1 · hook | `graph_hook_one_file` under 300 ms at 10k warm (SR-MODULE-GRAPH decision 5) | ⏳ |
| 2 · same answer | an incremental graph equals a cold build, byte for byte, after every edit in the test set (L5) | ⏳ |
| 3 · budgets | step 4 | ⏳ |

## Blockers

Waits on [W-206](W-206-graph-cache-and-layout.md).

## Record affected

[SR-MODULE-GRAPH](../../records/0122_module-graph.md) decisions 1 and 5, [SR-ARCHITECTURE](../../records/0108_architecture.md) decision 17, [L8](../../records/0010_LAW-8-performance-budgets.md) (budget rows).

## Hazards

- Re-exports and `export *` chains: a signature change travels through barrels.
- Open, not blocking: is 1M a target, and a memory ceiling — BACKLOG B-086.
