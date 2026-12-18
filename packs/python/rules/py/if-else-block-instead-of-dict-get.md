---
id: py/if-else-block-instead-of-dict-get
title: "d.get(k, default), not if k in d"
languages: [python]
fix: suggest
fix_reason: "`get` evaluates the default even when the key is present"
stability: preview
ported_from: [ruff/SIM401, pylint/consider-using-get]
since: 0.5.0
---

`if k in d: v = d[k] else: v = default` is written `v = d.get(k, default)`.

**Why:** `get` is the one lookup the branches spell out.

```snipe
match:
  kind: if_statement
  pattern: |
    if $K in $D:
        $V = $D[$K]
    else:
        $V = $E
message:
  what: "This `if $K in $D` sets `$V` from `$D[$K]` or from a default"
  why: "The two branches spell out what `get` does in one lookup, and the test and the read are two separate dictionary lookups"
  after_fix: "`$V = $D.get($K, $E)` replaces the block; `get` evaluates the default `$E` even when the key is present, so a default with a side effect or a cost now always runs"
fix: "$V = $D.get($K, $E)"
```

## Examples

### Python

#### Don't

```python
if "port" in cfg:
    port = cfg["port"]
else:
    port = 80
```

#### Do

```python
port = cfg.get("port", 80)
```
