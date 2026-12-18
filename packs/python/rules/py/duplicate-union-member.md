---
id: py/duplicate-union-member
title: "No type twice in a union"
languages: [python]
fix: suggest
fix_reason: "the union text changes; the type is the same"
stability: preview
ported_from: [ruff/PYI016]
since: 0.5.0
---

A union does not list the same member twice.

**Why:** The duplicate adds nothing and usually hides a typo.

```snipe
match:
  kind: binary_operator
  pattern: $A | $A
message:
  what: "`$A` appears twice in this union"
  why: "The second `$A` adds nothing to the union and usually hides a typo where a different type was meant"
  after_fix: "The union text shrinks to one `$A`; the type means the same, but if a different type was intended you need to put it in instead"
fix: "$A"
```

## Examples

### Python

#### Don't

```python
def f(x: int | int) -> None: ...
```

#### Do

```python
def f(x: int) -> None: ...
```
