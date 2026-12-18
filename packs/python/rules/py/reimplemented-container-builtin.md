---
id: py/reimplemented-container-builtin
title: "list, not lambda: []"
languages: [python]
fix: auto
stability: preview
ported_from: [ruff/PIE807]
since: 0.5.0
---

`lambda: []` is written `list` (Ruff also rewrites `lambda: {}` to `dict`; that half is left out).

**Why:** `list` is the factory the lambda spells out.

```snipe
match:
  kind: lambda
  regex: '^lambda\s*:\s*\[\s*\]$'
message:
  what: "`$$MATCH` spells out the factory that `list` already is"
  why: "`list()` returns a new empty list on every call, which is all the lambda does, so the lambda only adds a function layer"
  after_fix: "`list` replaces it and returns a fresh empty list on each call, so behaviour is unchanged"
fix: "list"
```

## Examples

### Python

#### Don't

```python
groups = defaultdict(lambda: [])
```

#### Do

```python
groups = defaultdict(list)
```
