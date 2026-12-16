---
type: Proposal
title: Why "snipe lint" finds nothing on the VS Code Marketplace, and what to change
description: "W-203's first research pass, 2026-12-16 (Cowork, Opus 5.5): the listing is excluded from VS Code-filtered search entirely; the ranked fixes for the decider."
status: draft
timestamp: 2026-12-16T10:00:00+05:30
---

# Marketplace search — W-203's proposal

**For the decider to pick** (§3). Measured 2026-12-16 against the Marketplace's own gallery API and its search page, from the decider's Chrome.

## §1 — What we found

**The listing exists, but VS Code's search never shows it. This is an exclusion, not a ranking problem.**

| query | without the VS Code filter | with the VS Code filter (what the website and VS Code use) |
|---|---|---|
| `snipe lint` | **#1** | absent (2,204 results) |
| `snipe` | **#1** | absent (24 results; the website shows the same 24) |
| `snipelint` | — | 0 results |
| `snipe-vscode`, the display name, `publisher:"snipe"` | — | absent |

The listing itself (`snipe.snipe-vscode`, 0.6.4):

- flags `validated, public, preview`; installation target `Microsoft.VisualStudio.Code` (correct);
- eight platform builds, no universal build; first published 2026-12-10; 2 installs, 274 downloads;
- tags: the 13 language and tool words from `keywords`. **No `snipe`, `snipelint` or `lint`**;
- publisher flag `verified`, but **domain not verified**.

Control group, same filtered query: `rust-lang.rust-analyzer`, `charliermarsh.ruff` (platform builds only, no universal), `biomejs.biome` and `oxc.oxc-vscode` all rank #1 for their names. Extensions published today (2026-12-16) already appear, so the index is not just slow.

## §2 — Likely causes, to test in this order

1. **A Marketplace-side hold or index fault on this listing.** Nothing in the metadata explains why the filtered index drops it while the unfiltered one ranks it first. Check the publisher management page for a warning; if none, ask Marketplace support (`vsmarketplace@microsoft.com`) to reindex `snipe.snipe-vscode`.
2. **The upload path.** The listing is uploaded by `curl` to the gallery API (W-95), not by `vsce`. A step `vsce` performs, or a manifest field it writes, may be what puts a listing into the filtered index. Compare `scripts/vsix.py`'s `extension.vsixmanifest` field by field with a `vsce package` output.
3. **`preview: true` with near-zero installs.** Probably lowers ranking, but doesn't explain total absence. Test last.

## §3 — Recommended changes (for the decider)

| # | change | why | cost |
|---|---|---|---|
| A | Ask Marketplace support to reindex, citing §1's table | the likely fix for cause 1 | an email |
| B | Add `snipe`, `snipelint`, `lint`, `ai`, `agents`, `rules` to `keywords` (30 max) | these become tags; search matches tags | one release |
| C | Put `snipelint` in the display name, e.g. "snipe (snipelint): Lint, Format, Spell for AI Agents" | the npm/PyPI name people type | one release |
| D | Verify the publisher's domain | trust badge, and likely a ranking signal | DNS record |
| E | Drop `preview` once 1.0 ships | preview listings sit lower | a ruling |
| F | Compare the hand-built `.vsix` manifest with `vsce`'s (cause 2) | rules out our uploader | an hour |

Recommended: **A and F now, B and C in the next release**, D when convenient, E with 1.0.

## §4 — Not changing

The extension id `snipe.snipe-vscode`. A rename strands existing installs, and the id is not what search matches on.
