---
id: py/unnecessary-collection-call
title: "{} , not dict()"
languages: [python]
fix: auto
stability: preview
ported_from: [ruff/C408, pylint/use-dict-literal]
since: 0.5.0
---

An empty dict is written `{}`, not `dict()`. (Ruff also rewrites `list()`, `tuple()` and `dict(a=1)`; those are left out.)

**Why:** The literal is faster and reads as the value it is.

```snipe
match:
  pattern: dict()
message:
  what: "`$$MATCH` builds an empty dict by calling the type"
  why: "The `{}` literal is faster, since it skips the name lookup and the call, and reads as the value it is"
  after_fix: "The call becomes `{}`, an equal empty dict; behaviour does not change"
fix: "{}"
```

## Examples

### Python

#### Don't

```python
cache = dict()
```

#### Do

```python
cache = {}
```
