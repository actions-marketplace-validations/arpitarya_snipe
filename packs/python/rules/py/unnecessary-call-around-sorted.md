---
id: py/unnecessary-call-around-sorted
title: "No list() around sorted()"
languages: [python]
fix: auto
stability: preview
ported_from: [ruff/C413]
since: 0.5.0
---

`list(sorted(x))` is written `sorted(x)`.

**Why:** `sorted` already returns a new list.

```snipe
match:
  pattern: list(sorted($$$A))
message:
  what: "`list()` wraps `sorted($$$A)`, which already returns a list"
  why: "`sorted` always builds and returns a new list, so `list()` copies it a second time for no gain in speed or meaning"
  after_fix: "The outer `list()` is removed and `sorted($$$A)` is kept; the result is the same list, built once"
fix: "sorted($$$A)"
```

## Examples

### Python

#### Don't

```python
names = list(sorted(users))
```

#### Do

```python
names = sorted(users)
```
