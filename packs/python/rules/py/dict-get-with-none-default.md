---
id: py/dict-get-with-none-default
title: "d.get(k), not d.get(k, None)"
languages: [python]
fix: auto
stability: preview
ported_from: [ruff/SIM910]
since: 0.5.0
---

`d.get(k, None)` is written `d.get(k)`.

**Why:** `None` is already the default.

```snipe
match:
  pattern: $D.get($K, None)
constraints:
  K: {not: {any: [{kind: keyword_argument}, {kind: list_splat}]}}
message:
  what: "`$D.get($K, None)` passes the default that `get` already uses"
  why: "`get` returns `None` for a missing key without being told, so the extra argument only adds noise"
  after_fix: "`$D.get($K)` returns the same value for every key; only the spelling changes"
fix: "$D.get($K)"
```

## Examples

### Python

#### Don't

```python
port = cfg.get("port", None)
```

#### Do

```python
port = cfg.get("port")
```
