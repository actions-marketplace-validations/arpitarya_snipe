---
id: py/use-list-literal
title: "[], not list()"
languages: [python]
fix: auto
stability: preview
ported_from: [pylint/use-list-literal]
since: 0.5.0
---

An empty list is written `[]`, not `list()`.

**Why:** The literal is faster and reads as the value.

```snipe
match:
  pattern: list()
message:
  what: "`list()` builds an empty list through a function call (line $$LINE)"
  why: "The call looks up the name `list` and calls it, which is slower than the `[]` literal, and the literal reads as the value it is"
  after_fix: "`[]` replaces it and produces the same empty list; only the spelling changes"
fix: "[]"
```

## Examples

### Python

#### Don't

```python
items = list()
```

#### Do

```python
items = []
```
