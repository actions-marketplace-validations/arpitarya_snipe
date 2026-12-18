---
id: py/unnecessary-literal-within-list-call
title: "A list literal, not list([...])"
languages: [python]
fix: auto
stability: preview
ported_from: [ruff/C410]
since: 0.5.0
---

`list([1, 2])` is written `[1, 2]`.

**Why:** The outer call copies a list just built.

```snipe
match:
  pattern: list([$$$A])
message:
  what: "`$$MATCH` copies a list that was just built"
  why: "The outer `list()` copies a list literal that was just built, which costs time and creates a second object for nothing"
  after_fix: "The `list()` call is dropped and the literal `[...]` is kept; the list is the same"
fix: "[$$$A]"
```

## Examples

### Python

#### Don't

```python
names = list(["a", "b"])
```

#### Do

```python
names = ["a", "b"]
```
