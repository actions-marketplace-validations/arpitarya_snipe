---
id: py/invalid-index-type
title: "Index with an int, not another literal"
languages: [python]
fix: manual
fix_reason: "which index was meant is the author's"
fix_exception: value
stability: preview
ported_from: [ruff/RUF016]
since: 0.5.0
---

A list, tuple or string literal is not indexed with a float, string, list, dict or other non-integer literal.

**Why:** That raises TypeError every time the line runs.

```snipe
match:
  kind: subscript
  all:
    - has: {field: value, any: [{kind: list}, {kind: tuple}, {kind: string}, {kind: list_comprehension}]}
    - has: {field: subscript, pattern: $I, any: [{kind: float}, {kind: string}, {kind: list}, {kind: dictionary}, {kind: set}, {kind: none}]}
message:
  what: "A sequence literal is indexed with `$I`, which is not an integer or slice"
  why: "Lists, tuples and strings accept only integers or slices as an index, so this line raises `TypeError` every time it runs"
  after_fix: "Use an integer index or a slice; which element was meant is yours to decide, and the line then returns that element instead of raising"
```

## How to fix

1. Use an integer index or a slice.

## Examples

### Python

#### Don't

```python
x = [1, 2, 3]["0"]
```

#### Do

```python
x = [1, 2, 3][0]
```
