---
id: py/type-none-comparison
title: "x is None, not type(x) is type(None)"
languages: [python]
fix: auto
stability: preview
ported_from: [ruff/FURB169]
since: 0.5.0
---

`type(x) is type(None)` is written `x is None`.

**Why:** `None` is the only instance of its type.

```snipe
match:
  any:
    - pattern: type($X) is type(None)
    - pattern: type($X) == type(None)
message:
  what: "`type($X)` is compared with `type(None)`"
  why: "`None` is the only instance of its type, so the comparison is a longer way of writing `$X is None`"
  after_fix: "The test becomes `$X is None` and gives the same result; behaviour does not change"
fix: "$X is None"
```

## Examples

### Python

#### Don't

```python
if type(v) is type(None):
    pass
```

#### Do

```python
if v is None:
    pass
```
