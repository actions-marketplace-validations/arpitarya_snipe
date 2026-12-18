---
id: py/mutable-fromkeys-value
title: "No mutable value in dict.fromkeys"
languages: [python]
fix: suggest
fix_reason: "the comprehension gives each key its own value, which changes behaviour if sharing was relied on"
stability: preview
ported_from: [ruff/RUF024]
since: 0.5.0
---

`dict.fromkeys(keys, [])` is written as a comprehension, so each key gets its own list.

**Why:** `fromkeys` stores the one value under every key; appending to one appends to all.

```snipe
match:
  pattern: dict.fromkeys($K, $V)
constraints:
  V: {any: [{kind: list}, {kind: dictionary}, {kind: set}]}
message:
  what: "`dict.fromkeys($K, $V)` stores one shared `$V` under every key"
  why: "`fromkeys` does not copy its value, so every key points at the same object and changing one entry changes all of them"
  after_fix: "A comprehension `{key: $V for key in $K}` builds a new value per key; code that relied on the entries being shared will now see separate ones"
fix: "{key: $V for key in $K}"
```

## Examples

### Python

#### Don't

```python
groups = dict.fromkeys(names, [])
```

#### Do

```python
groups = {key: [] for key in names}
```
