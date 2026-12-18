---
id: py/unnecessary-list-call
title: "No list() around a list comprehension"
languages: [python]
fix: auto
stability: preview
ported_from: [ruff/C411]
since: 0.5.0
---

`list([x for x in y])` is written `[x for x in y]`.

**Why:** The comprehension is already a list.

```snipe
match:
  pattern: list($L)
constraints:
  L: {kind: list_comprehension}
message:
  what: "`list()` wraps the comprehension `$L`, which is already a list"
  why: "A list comprehension already builds a new list, so `list()` copies it a second time"
  after_fix: "The outer `list()` is removed and the comprehension is kept; the result is the same list, built once"
fix: "$L"
```

## Examples

### Python

#### Don't

```python
squares = list([n * n for n in nums])
```

#### Do

```python
squares = [n * n for n in nums]
```
