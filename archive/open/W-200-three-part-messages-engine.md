---
type: Handoff
name: W-200
description: "Arpit, 2026-12-16 (Cowork voice): build L12 in the engine: the three-part message (what, why, after fix) in the rule schema, every output and the editor, with the loader and snipe test checks."
item: W-200
filed: 2026-12-16
filed_by: "Arpit (Cowork voice, Opus 5.5)"
updated: 2026-12-16
updated_by: "Claude Code (Sonnet 5.5)"
ball: agent
---

# W-200 — Messages say what, why and what the fix does (L12, the engine)

## At a glance

| step | what we do | what it gives us | state |
|---|---|---|---|
| 1 | Add `what`, `why` and `after_fix` to a rule's `message:` in the schema; the loader refuses a rule missing any | the law has teeth at load | ✅ |
| 2 | Carry the three parts through text, JSON, SARIF, MCP, agent and LSP output | every reader gets all three | ✅ |
| 3 | The editor: the diagnostic message is three lines; the hover card adds only badges, diff and actions, never the message again | no repeated text in the hover | ✅ |
| 4 | `snipe test` checks each `Don't` example's rendered message (decision 6) | vague messages fail CI | ✅ |
| 5 | Adapter mappings and the engine's own errors and rules (`format/*`, `snipe/*`, `graph/*`) speak in three parts | nothing escapes the law | ✅ |

**Arpit, 2026-12-16 (voice):** *"Create work items so that L9 and L10 can be implemented for all the laws."* (L9 and L10 as spoken are the drafts filed as L12 and L13.)

**Model:** Opus.

## Goal

[SR-LAW-12](../../records/0014_LAW-12-every-message-explains-itself.md) decisions 1–11 built and enforced, so that rules can be migrated (W-201).

## Definition of done

| DoD | what | state |
|---|---|---|
| 1 · schema | `message:` takes `what` / `why` / `after_fix` with `$CAPTURE` interpolation; a plain-string `message:` is accepted only behind a migration switch that W-201 removes | ✅ |
| 2 · outputs | the joined line and three fields in every format; `ci_formats.rs`, `mcp_parity.rs` cover them | ✅ |
| 3 · editor | `snipe-lsp` sends the three-line message; `packaging/vscode/src/findings` stops repeating it in the card | ✅ |
| 4 · tests | `snipe test` decision 6 checks; a `laws.rs` case for L12 | ✅ |
| 5 · engine | `format/unformatted` (`crates/snipe-rules/src/engine_rules.rs`, `crates/snipe-cli/src/format_cmd.rs`) names its kinds of difference; config and load errors in three parts; adapter mapping tables carry a `why` | ✅ `format/*`, `snipe/*`, `graph/*`, `git/*`, baseline and adapter messages; config, load and usage errors (the `ConfigError`, `LoadError` and `EngineError::Usage` types have no constructor with fewer than three parts, and the CLI's `fail` refuses a bare string); MCP argument errors |

## Blockers

None. Closed 2026-12-16: every DoD row ✅. What it left for W-201: the pack rules still on the plain string, the natives, and the migration switch `snipe_rules::PLAIN_MESSAGES_ALLOWED`. What it left for W-202: nothing.

## Record affected

SR-LAW-12 (the "nothing checks this law yet" consequence goes), SR-RULE-FORMAT, SR-EDITOR, SR-CLI-MCP.

## Hazards

- Every output format changes shape: corpus snapshots move. Regenerate them in the same change.
- Keep the joined line one line; L8's budgets still hold.
