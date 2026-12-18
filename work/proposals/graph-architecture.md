---
type: Proposal
title: The project graph at 100k–1M files — tune the cache first, then relink only what changed
description: "W-167's proposal (Cowork, Opus 5.5, 2026-12-16): today's pipeline from the code, W-168's numbers per stage, three designs; ruled 2026-12-18 — (a) then (b), built as W-206 and W-207; (c) to the backlog."
status: graduated
timestamp: 2026-12-18T08:45:00+05:30
---

# Graph architecture — W-167's proposal

**Ruled 2026-12-18** (Arpit, voice): *"Let's file this as work item. Whatever you proposed sounds good."* → **(a) then (b)**: [W-206](../open/W-206-graph-cache-and-layout.md), then [W-207](../open/W-207-graph-incremental-relink.md). **(c)** and the open size questions → BACKLOG B-086.

## §1 — Today's pipeline, from the code (read 2026-12-16)

| stage | where | what it does |
|---|---|---|
| read | `snipe-engine/src/project.rs` `graph_sources` | reads every graph language file under the root again (`graph-read`) |
| facts | `project.rs` `all_facts` / `source_facts` | per file, in parallel (rayon); key = blake3(`graph-facts`, `FACTS_VERSION`, language, text, grammar fingerprint) |
| cache | `snipe-cache/src/lib.rs` `DiskCache` | **one file on disk per key** (`entries/xx/…`), temp file + rename; `prune` sorts every entry by mtime when over `max_size` (512 MB) |
| link | `snipe-graph/src/link.rs` | `Graph { modules: BTreeMap<String, Module>, uses: BTreeMap<(String, String), Vec<Use>> }`; string keys; some links scan `modules.keys()` by prefix |
| rules | `project.rs` `run_graph_rules_on` | every project rule over the whole graph |
| watch | `snipe-engine/src/watch.rs` | keeps sources and facts in memory, but **relinks the whole graph** on each change; >256 changes reload in full |
| hook | `snipe hook <file>` | rebuilds everything: read, every cache lookup, full link, every project rule |

## §2 — Prior art (read 2026-12-16)

| system | what it teaches | licence (L2) |
|---|---|---|
| salsa (rust-analyzer) | early cutoff: a dependent is recomputed only if what it read actually changed; durability levels; LRU — read for the idea, not as a dependency (L11) | Apache-2.0 / MIT |
| Knip | builds one full module graph per run, `--cache` for per-file work; graph explorer behind its LSP/MCP | ISC |
| SCIP | per-document records so indexing can stream, run in parallel and be incremental | Apache-2.0 |
| Glean, Kythe, Nx, TS project references | **not read this pass** — named by W-167; read before W-206/W-207 change the design | — |

## §3 — W-168's numbers per stage ([RESULTS.md](../../experiments/graph-scale/RESULTS.md); loaded Mac, upper bounds)

| what breaks | evidence | stage |
|---|---|---|
| 1 · the one-file hook | 2.0 s at 10k (target 300 ms), 12 s at 100k | hook rebuilds all |
| 2 · the cache | `graph-cache-write` 1,510 s summed at 1M, more than extraction (721 s); 512 MB prune makes warm ≈ cold past ~200k (1M warm 955 s vs cold 1,186 s) | one file per entry; prune default |
| 3 · memory | ~6 KiB a file: 1.4 GiB at 100k, 6.1 GiB at 1M | string-keyed maps |
| 4 · superlinear | `graph-read` 200× for 100× files; `graph-rules` builds a `LineIndex` per finding | read, rules |
| caveat | real repos resolve/link 4–11× heavier per file than the generator (ionic, tanstack-query) | resolve, link |

## §4 — Designs

| | design | changes | expected (to be measured) | laws |
|---|---|---|---|---|
| **(a)** | **tune today's**: pack the cache (one pack file per run or per shard, not a file per key); graph facts exempt from the prune or the default scaled to the repo; interned paths (`u32` ids) and flat adjacency arrays; one `LineIndex` per file in `graph-rules`; fix `graph-read`'s growth | SR-CACHE decision 3 and 6, SR-ARCHITECTURE 17 | removes most of `cache-write`/`cache-read`; warm stays warm past 200k; memory down by the string overhead. Hook still a full relink | L5 byte-identical; L8; L9 cache on disk |
| **(b)** | **persisted, linked graph with incremental relink**: a per-file signature hash (exports + imports); an edited file with an unchanged signature reruns only its own rules; otherwise relink its reverse dependents; the daemon, watch and hook reuse it | SR-MODULE-GRAPH 1 and 5, SR-ARCHITECTURE 17 | hook cost set by the edit, not the repo — the only route to 300 ms | L5: must pass the cold-vs-warm byte-identical test |
| (c) | **shard by workspace package**, link through package boundaries in parallel | SR-MODULE-GRAPH, SR-CONFIG `root` | bounds memory per shard; helps 1M monorepos | — |

## §5 — Questions

| question | state |
|---|---|
| may the cache's on-disk format change (SR-CACHE)? | answered by picking (a) |
| is 1M a target, or 100k? | **open** — B-086, decided with W-207's budgets |
| a memory ceiling? | **open** — B-086 |

## §6 — Recommendation (ruled)

(a) first — every option needs it; then (b) for the hook. (c) only if CI numbers at 100k show linking or memory is the wall. No salsa dependency: copy early cutoff.
