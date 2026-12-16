---
type: Handoff
name: W-202
description: "Arpit, 2026-12-16 (Cowork voice): build L13: every diagnostic flags only the smallest span; the formatter reports per region with a region fix; no whole-file range is emitted."
item: W-202
filed: 2026-12-16
filed_by: "Arpit (Cowork voice, Opus 5.5)"
updated: 2026-12-16
updated_by: "Arpit (Cowork voice, Opus 5.5)"
ball: agent
---

# W-202 — Highlight only what is wrong (L13)

## At a glance

| step | what we do | what it gives us | state |
|---|---|---|---|
| 1 | The engine refuses to emit a range covering a whole file; `scope: file` rules anchor at line 1 with an empty range | no more whole-file squiggles | ⏳ |
| 2 | `format/unformatted` emits one diagnostic per diff hunk, on that hunk's lines | each messy region flagged alone | ⏳ |
| 3 | The editor offers "Format this region" and "Format file" on each one | fix one spot or all | ⏳ |
| 4 | Audit every rule for ranges wider than their match; tighten them | the smallest span everywhere | ⏳ |
| 5 | `snipe test` checks ranges against `Do`/`Don't` differences (decision 8) | regressions fail CI | ⏳ |

**Arpit, 2026-12-16 (voice):** *"I don't want the whole file to be flagged. I just want particular lines or just a smallest section whatever has the error to be highlighted."* Then: *"Create work items so that L9 and L10 can be implemented for all the laws."*

**Model:** Opus.

## Goal

[SR-LAW-13](../../records/0015_LAW-13-flag-the-smallest-span.md) decisions 1–8 built and enforced.

## Definition of done

| DoD | what | state |
|---|---|---|
| 1 · engine | whole-file ranges refused (exit 2); `scope: file` in the rule schema | ⏳ |
| 2 · formatter | hunks from `snipe-format`'s diff; one finding each; region fix verified under L4 decision 9 | ⏳ |
| 3 · editor | two code actions per region in `snipe-lsp`; `crates/snipe-lsp/tests/server.rs` covers them | ⏳ |
| 4 · audit | rules reporting a wider range than their match listed and fixed | ⏳ |
| 5 · tests | `snipe test` range checks; a `laws.rs` case for L13 | ⏳ |

## Blockers

None. Pairs with W-200: the per-region message is W-200's.

## Record affected

SR-LAW-13, SR-FORMATTER, SR-EDITOR, SR-RULE-FORMAT (`scope: file`).

## Hazards

- A hunk that can't be formatted alone (its layout depends on lines around it) offers only "Format file"; don't fake a region fix.
- Many small findings per file: check `perf` and the corpus counts.
