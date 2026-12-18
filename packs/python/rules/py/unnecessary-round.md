---
id: py/unnecessary-round
title: "No round() of an int"
languages: [python]
fix: auto
stability: preview
ported_from: [ruff/RUF057]
since: 0.5.0
---

`round()` with no digits is not called on an int literal or on `len()`.

**Why:** The value is already an int.

```snipe
match:
  pattern: round($X)
constraints:
  X: {any: [{kind: integer}, {regex: '^len\('}]}
message:
  what: "`round($X)` rounds a value that is already an int"
  why: "`$X` is an integer literal or a `len()` result, so `round()` with no digits returns it unchanged and only adds a call and a misleading hint that it could be fractional"
  after_fix: "`$X` is used directly; the value and its type are the same, so behaviour does not change"
fix: "$X"
```

## Examples

### Python

#### Don't

```python
n = round(len(items))
```

#### Do

```python
n = len(items)
```
