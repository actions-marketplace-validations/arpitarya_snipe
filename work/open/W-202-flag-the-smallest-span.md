---
type: Handoff
name: W-202
description: "Arpit, 2026-12-16 (Cowork voice): build L13: every diagnostic flags only the smallest span; the formatter reports per region with a region fix; no whole-file range is emitted."
item: W-202
filed: 2026-12-16
filed_by: "Arpit (Cowork voice, Opus 5.5)"
updated: 2026-12-16
updated_by: "Claude Code (Sonnet 5.5)"
ball: arpit
---

# W-202 — Highlight only what is wrong (L13)

## At a glance

| step | what we do | what it gives us | state |
|---|---|---|---|
| 1 | The engine refuses to emit a range covering a whole file; `scope: file` rules anchor at line 1 with an empty range | no more whole-file squiggles | ✅ |
| 2 | `format/unformatted` emits one diagnostic per diff hunk, on that hunk's lines | each messy region flagged alone | ✅ |
| 3 | The editor offers "Format this region" and "Format file" on each one | fix one spot or all | ✅ |
| 4 | Audit every rule for ranges wider than their match; tighten them | the smallest span everywhere | 🔴 audited 2026-12-16: 205 rules wider, 119 disjoint; tightening waits on the decider (below) |
| 5 | `snipe test` checks ranges against `Do`/`Don't` differences (decision 8) | regressions fail CI | 🟡 advisory warning only, until step 4 |

**Arpit, 2026-12-16 (voice):** *"I don't want the whole file to be flagged. I just want particular lines or just a smallest section whatever has the error to be highlighted."* Then: *"Create work items so that L9 and L10 can be implemented for all the laws."*

**Model:** Opus.

## Goal

[SR-LAW-13](../../records/0015_LAW-13-flag-the-smallest-span.md) decisions 1–8 built and enforced.

## Definition of done

| DoD | what | state |
|---|---|---|
| 1 · engine | whole-file ranges refused (exit 2); `scope: file` in the rule schema | ✅ `file_wide: true` stands in for `scope: file` (that key already means something); needs the decider's nod |
| 2 · formatter | hunks from `snipe-format`'s diff; one finding each; region fix verified under L4 decision 9 | ✅ |
| 3 · editor | two code actions per region in `snipe-lsp`; `crates/snipe-lsp/tests/server.rs` covers them | ✅ |
| 4 · audit | rules reporting a wider range than their match listed and fixed | 🔴 listed (below); fixing waits on the ruling |
| 5 · tests | `snipe test` range checks; a `laws.rs` case for L13 | 🟡 the range check warns and does not fail; the `laws.rs` case is in |

## Blockers

The decider, on two things. W-200 (closed 2026-12-16) was the other half.

## What the audit found (2026-12-16)

`snipe test` over all 27 packs: 0 failures, 853 range warnings on 324 rules (`js` 120, `py` 116, `testing` 21, `react` 15, the rest in 16 smaller namespaces) (decision 8's check — each `Don't` finding inside the lines that differ from its `Do`).

| kind | rules | what it is |
|---|---|---|
| **wider** | 205 (604 findings) | the finding covers a whole statement, loop, function or class, and the `Do` changes one line of it |
| **disjoint** | 119 | the finding sits on one line and the `Do` edits another (an import added at the top, a `@keyframes` defined first). Not too wide; decision 8's wording counts it, and it should not |

A `snipe` block names what to match and has no key that says which part of the match to flag, so a rule that matches a `for` statement flags the whole `for`. Tightening 205 rules without one means rewriting each rule's match so its root is the offending part (the `inside:` relation) and re-deriving every fix's targets: possible, and the larger and riskier job.

## Decisions for the decider

1. **`at: $CAPTURE` in the `snipe` block** (SR-RULE-FORMAT): the finding covers that capture's span; the match, the message and the fix are unchanged, so a rule is tightened by one added line. Without it, the 205 are rewritten one by one. *Recommended: add it.* Then the 205 are retuned (one pack per session), and `snipe test`'s range check turns from a warning into a failure, with decision 8 reworded so a finding on a line the `Do` leaves alone, because the `Do` adds a line elsewhere, passes.
2. **`file_wide: true`** (built, in SR-RULE-FORMAT and SR-LAW-13): L13 decision 3 says `scope: file`, but `scope:` already is the key for per-file against project rules, and `file` is its default. `file_wide: true` marks the three rules whose finding is the whole file (`js/no-barrel-files`, `js/no-restricted-syntax`, `py/unsorted-imports`); it draws an empty range at 1:1. *Recommended: keep it, and reword decision 3.*

## Record affected

SR-LAW-13, SR-FORMATTER, SR-EDITOR, SR-RULE-FORMAT (`scope: file`).

## Hazards

- A hunk that can't be formatted alone (its layout depends on lines around it) offers only "Format file"; don't fake a region fix.
- Many small findings per file: check `perf` and the corpus counts.
