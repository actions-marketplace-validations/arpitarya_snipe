---
id: py/unnecessary-literal-within-tuple-call
title: "A tuple literal, not tuple([...])"
languages: [python]
fix: auto
stability: preview
ported_from: [ruff/C409]
since: 0.5.0
---

`tuple([1, 2])` is written `(1, 2)`.

**Why:** The literal builds the tuple directly.

```snipe
match:
  pattern: tuple([$$$A])
  has: {field: arguments, has: {kind: list, has: {nthChild: 2}}}
message:
  what: "`$$MATCH` builds a throwaway list to make a tuple"
  why: "The list is built just so `tuple` can read it; a tuple literal builds the tuple directly"
  after_fix: "It becomes a tuple literal with the same items; the tuple is the same"
fix: "($$$A)"
```

## Examples

### Python

#### Don't

```python
pair = tuple([x, y])
```

#### Do

```python
pair = (x, y)
```
