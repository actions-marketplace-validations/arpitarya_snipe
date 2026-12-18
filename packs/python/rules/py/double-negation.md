---
id: py/double-negation
title: "No not not"
languages: [python]
fix: auto
stability: preview
ported_from: [ruff/SIM208]
since: 0.5.0
---

`not not x` is written `bool(x)`.

**Why:** Two negations cancel; `bool` says the conversion is the point.

```snipe
match:
  kind: not_operator
  pattern: not not $X
message:
  what: "`not not $X` negates `$X` twice"
  why: "Two negations cancel, so the reader must work out that the point is the conversion to a bool"
  after_fix: "`bool($X)` gives the same True or False and says the conversion is the point; behaviour is unchanged"
fix: "bool($X)"
```

## Examples

### Python

#### Don't

```python
flag = not not value
```

#### Do

```python
flag = bool(value)
```
