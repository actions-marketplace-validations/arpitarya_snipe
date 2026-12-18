---
id: py/incorrectly-parenthesized-tuple-in-subscript
title: "No parentheses around a subscript tuple"
languages: [python]
fix: auto
stability: preview
ported_from: [ruff/RUF031]
since: 0.5.0
---

A tuple used as a subscript is written without parentheses: `grid[x, y]`.

**Why:** The parentheses add nothing; the tuple is built the same way.

```snipe
match:
  kind: subscript
  pattern: $D[($A, $$$R)]
  not: {has: {field: subscript, has: {kind: list_splat}}}
message:
  what: "`$$MATCH` wraps its subscript tuple in parentheses"
  why: "The parentheses add nothing, since `d[a, b]` builds the same tuple, and the extra pair of brackets makes the index harder to read"
  after_fix: "The parentheses are removed; the subscript builds the same tuple, so behaviour is unchanged"
fix: "$D[$A, $$$R]"
```

## Examples

### Python

#### Don't

```python
cell = grid[(x, y)]
```

#### Do

```python
cell = grid[x, y]
```
