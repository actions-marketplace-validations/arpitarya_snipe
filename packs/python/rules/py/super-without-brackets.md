---
id: py/super-without-brackets
title: "super(), not super"
languages: [python]
fix: auto
stability: preview
ported_from: [ruff/PLW0245]
since: 0.5.0
---

`super.method()` is written `super().method()`.

**Why:** `super` without the call is the builtin type, and the attribute lookup fails.

```snipe
match:
  kind: attribute
  has: {field: object, kind: identifier, regex: '^super$'}
  pattern: super.$A
message:
  what: "`super.$A` uses `super` itself, not a `super()` call"
  why: "Without the call `super` is the builtin type, not a proxy for the parent, so the attribute lookup raises an AttributeError or reaches the wrong thing"
  after_fix: "The code becomes `super().$A`, which looks `$A` up on the parent class; behaviour changes only in that the lookup now works"
fix: "super().$A"
```

## Examples

### Python

#### Don't

```python
class A(B):
    def __init__(self):
        super.__init__()
```

#### Do

```python
class A(B):
    def __init__(self):
        super().__init__()
```
