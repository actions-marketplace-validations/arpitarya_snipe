---
id: py/unnecessary-dict-comprehension-for-iterable
title: "dict.fromkeys, not {k: v for k in keys}"
languages: [python]
fix: suggest
fix_reason: "with a mutable value every key would share it; the rule only fires on constants"
stability: preview
ported_from: [ruff/C420]
since: 0.5.0
---

`{k: None for k in keys}` (a constant value) is written `dict.fromkeys(keys, None)`.

**Why:** `fromkeys` says every key gets the same value.

```snipe
match:
  kind: dictionary_comprehension
  pattern: "{$K: $V for $K in $Y}"
  not: {has: {any: [{kind: if_clause}, {kind: for_in_clause, nthChild: 3}]}}
constraints:
  K: {kind: identifier}
  V: {any: [{kind: none}, {kind: integer}, {kind: string}, {kind: 'true'}, {kind: 'false'}, {kind: float}]}
message:
  what: "The comprehension gives every key of `$Y` the same value `$V`"
  why: "A comprehension that never uses its key in the value hides that every key gets one constant; `dict.fromkeys` says so directly"
  after_fix: "It becomes `dict.fromkeys($Y, $V)`; the dict is equal, and it only fires on constants so no mutable value ends up shared across keys"
fix: "dict.fromkeys($Y, $V)"
```

## Examples

### Python

#### Don't

```python
seen = {name: False for name in names}
```

#### Do

```python
seen = dict.fromkeys(names, False)
```
