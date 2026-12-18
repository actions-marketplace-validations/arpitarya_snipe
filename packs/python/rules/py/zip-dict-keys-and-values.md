---
id: py/zip-dict-keys-and-values
title: "d.items(), not zip(d.keys(), d.values())"
languages: [python]
fix: suggest
fix_reason: "the same for a dict; a mapping whose views differ would change"
stability: preview
ported_from: [ruff/SIM911]
since: 0.5.0
---

`zip(d.keys(), d.values())` is written `d.items()`.

**Why:** `items` gives the pairs directly.

```snipe
match:
  pattern: zip($D.keys(), $D.values())
message:
  what: "`zip($D.keys(), $D.values())` rebuilds the pairs of `$D`"
  why: "`$D.items()` gives the key and value pairs directly, so zipping the two views is longer and makes a reader check that they line up"
  after_fix: "`$D.items()` replaces it with the same pairs for a dict; a mapping whose key and value views differ would give another result"
fix: "$D.items()"
```

## Examples

### Python

#### Don't

```python
for k, v in zip(cfg.keys(), cfg.values()):
    pass
```

#### Do

```python
for k, v in cfg.items():
    pass
```
