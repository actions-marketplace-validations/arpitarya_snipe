---
id: py/isinstance-type-none
title: "x is None, not isinstance(x, type(None))"
languages: [python]
fix: auto
stability: preview
ported_from: [ruff/FURB168]
since: 0.5.0
---

`isinstance(x, type(None))` is written `x is None`.

**Why:** `None` is the only instance of its type.

```snipe
match:
  pattern: isinstance($X, type(None))
message:
  what: "`isinstance($X, type(None))` is a long way to test `$X` for `None`"
  why: "`None` is the only instance of its type, so the identity test says the same thing without building `type(None)` and calling `isinstance`, and it reads as the idiom it is"
  after_fix: "`$X is None` replaces the call; the result is identical, so behaviour is unchanged"
fix: "$X is None"
```

## Examples

### Python

#### Don't

```python
if isinstance(v, type(None)):
    pass
```

#### Do

```python
if v is None:
    pass
```
