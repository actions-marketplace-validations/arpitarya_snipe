---
id: py/invalid-class-object
title: "__class__ is assigned a class"
languages: [python]
fix: manual
fix_reason: "which class was meant is the author's"
fix_exception: value
stability: preview
ported_from: [pylint/invalid-class-object]
since: 0.5.0
---

`obj.__class__` is not assigned a literal (a number, a string, `None`, a list …).

**Why:** Python raises `TypeError`: `__class__` must be a class.

```snipe
match:
  kind: assignment
  all:
    - has: {field: left, kind: attribute, regex: '\.__class__$'}
    - has: {field: right, pattern: $V, any: [{kind: integer}, {kind: float}, {kind: string}, {kind: none}, {kind: 'true'}, {kind: 'false'}, {kind: list}, {kind: dictionary}, {kind: tuple}]}
message:
  what: "`__class__` is assigned the literal `$V`, which is not a class"
  why: "`__class__` must be a class, so Python raises `TypeError` when this assignment runs"
  after_fix: "Assign the class object itself; which class the object should become is yours to decide, and the assignment then changes the object's type"
```

## How to fix

1. Assign the class object itself.

## Examples

### Python

#### Don't

```python
obj.__class__ = "Other"
```

#### Do

```python
obj.__class__ = Other
```
