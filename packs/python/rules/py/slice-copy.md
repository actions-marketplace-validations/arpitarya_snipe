---
id: py/slice-copy
title: "x.copy(), not x[:]"
languages: [python]
fix: suggest
fix_reason: "the same for a list; a sequence of another type may lack `copy`"
stability: preview
ported_from: [ruff/FURB145]
since: 0.5.0
---

A full-slice copy `x[:]` assigned to a name is written `x.copy()`.

**Why:** `copy` names the operation.

```snipe
match:
  kind: subscript
  pattern: $X[:]
  inside: {kind: assignment, field: right}
constraints:
  X: {kind: identifier}
message:
  what: "`$X[:]` copies `$X` with a full slice"
  why: "The slice does not say it is a copy, so a reader has to know the idiom; `copy` names the operation"
  after_fix: "`$X.copy()` makes the same shallow copy for a list; a sequence of another type, such as a tuple or `str`, has no `copy` method and would raise instead"
fix: "$X.copy()"
```

## Examples

### Python

#### Don't

```python
backup = items[:]
```

#### Do

```python
backup = items.copy()
```
