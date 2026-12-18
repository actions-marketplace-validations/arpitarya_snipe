---
type: Handoff
name: W-206
description: "Arpit, 2026-12-18 (Cowork voice): build W-167's design (a) — a packed cache, a prune that keeps warm runs warm, interned paths and flat adjacency — measured with snipe bench --graph."
item: W-206
filed: 2026-12-18
filed_by: "Arpit (Cowork voice, Opus 5.5)"
updated: 2026-12-18
updated_by: "Cowork (Opus 5.5)"
ball: agent
---

# W-206 — The graph's cache and layout, tuned

## At a glance

| step | what we do | what it gives us | state |
|---|---|---|---|
| 1 | Read Glean, Kythe, Nx and TS project references (not read in W-167) for anything that changes steps 2–4 | the prior art complete | ⏳ |
| 2 | Pack the cache: one pack file per run or per shard, not one file per key (`snipe-cache`) | `graph-cache-write` 1,510 s summed at 1M goes | ⏳ |
| 3 | Graph facts kept by the prune, or `max_size` scaled to the repo | warm stays warm past ~200k | ⏳ |
| 4 | Interned paths (`u32` ids), flat adjacency in `snipe-graph`; one `LineIndex` per file in `graph-rules`; `graph-read`'s growth fixed | memory and the superlinear stages | ⏳ |
| 5 | `snipe bench --graph` at 10k–1M, idle machine or CI, beside W-168's table | measured, not guessed | ⏳ |

**Arpit, 2026-12-18 (voice):** *"Let's file this as work item. Whatever you proposed sounds good."* — design (a) of [the proposal](../proposals/graph-architecture.md).

**Model:** Opus.

## Definition of done

| DoD | what | state |
|---|---|---|
| 1 · same answer | cold vs warm byte-identical (the existing test, L5) | ⏳ |
| 2 · numbers | a new table in `experiments/graph-scale/RESULTS.md` | ⏳ |
| 3 · disk | the cache stays inside L9's budget at the sizes run | ⏳ |

## Blockers

None.

## Unblocks

[W-207](W-207-graph-incremental-relink.md).

## Record affected

[SR-CACHE](../../records/0109_cache.md) decisions 3 and 6, [SR-ARCHITECTURE](../../records/0108_architecture.md) decision 17, [SR-MODULE-GRAPH](../../records/0122_module-graph.md) decision 1.

## Hazards

- No new dependency (L11) — no embedded database, no graph crate.
- A loaded machine (LESSONS): name what else is running.
- 1M files is ~4 GB plus caches (L9): generate outside the repo, delete after.
