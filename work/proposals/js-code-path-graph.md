---
type: Proposal
title: A code-path graph for JavaScript — a per-function flow walk, ported from the Python pass
description: "W-189's proposal (Cowork, Opus 5.5, 2026-12-16): three shapes for the graph two JS rules need; ruled 2026-12-18 — option A, built as W-204."
status: graduated
timestamp: 2026-12-18T08:45:00+05:30
---

# JS code-path graph — W-189's proposal

**Ruled 2026-12-18** (Arpit, voice): *"Let's file this as work item. Whatever you proposed sounds good."* → **option A**, built as [W-204](../open/W-204-js-flow-walk.md).

## §1 — What is needed

Two ported rows wait on order of execution inside one function:

| rule | upstream | the question |
|---|---|---|
| `js/require-atomic-updates` | ESLint `require-atomic-updates` | is a value read before an `await`/`yield` and written after it, on some path? |
| `js/no-multiple-promise-resolver-calls` | rule-parity row (P1, class B) | can `resolve`/`reject` of one executor be reached twice on one path? |

The per-file semantic model (`crates/snipe-semantic/src/js.rs`) answers *which binding a name is*; nothing answers *what runs before what*.

## §2 — Prior art (read 2026-12-16)

- **ESLint code-path analysis** — segments per function; `require-atomic-updates` was taken out of `eslint:recommended` in 2019 (eslint/eslint#12599) after a long run of false-positive reports (#11899 and others). Lesson: ship `preview`, in no preset.
- **oxc `oxc_cfg`** (MIT) — basic blocks in a `petgraph` `DiGraph` with typed edges (normal, jump, back edge, finalize, error, new function). Read for its shape only: it builds on oxc's AST, not tree-sitter, and would be two dependencies (L11).
- **snipe's own `py_flow.rs`** (1,056 lines, SR-PY-INFERENCE) — a state walk over one scope in execution order: branches join, loops walk twice, `try` handlers start from "maybe bound", `return`/`raise`/`break` end a path. Already tested against Pylint's functional cases.

## §3 — Options

| | shape | cost | gives |
|---|---|---|---|
| **A** | port the `py_flow` walk to JS: one function at a time, the state carried per name (read-before-suspension; resolver calls so far), `await`/`yield` as suspension points | lowest; the pattern exists | exactly the two rules |
| B | a real per-function CFG (basic blocks + typed edges) in `snipe-semantic` | about 2× A | reusable reachability for future rules |
| C | across calls (interprocedural) | unbounded | rejected — ESLint is per function too |

All three: built only when a rule that needs it is on (L8); same answer with or without an agent (L5); no new dependency (L11).

## §4 — Recommendation (ruled)

**A.** Both rules `stability: preview`, in no preset (ESLint's history). Move to B when a third rule needs reachability — a new item, not this one.

## §5 — Records

[SR-CODE-PATH-GRAPH](../../records/0121_code-path-graph.md) accepted 2026-12-18 with option A's shape.
