---
id: py/literal-membership
title: "Test membership in a set literal"
languages: [python]
fix: suggest
fix_reason: "a set needs hashable items, which a list did not"
stability: preview
ported_from: [ruff/PLR6201, pylint/use-set-for-membership]
since: 0.5.0
---

`x in [a, b, c]` and `x in (a, b, c)` with literal items are written `x in {a, b, c}`. The fix covers lists.

**Why:** A set tests membership in constant time and says order does not matter.

```snipe
match:
  kind: list
  pattern: "[$A, $$$R]"
  not: {has: {any: [{kind: list}, {kind: dictionary}, {kind: set}, {kind: list_splat}]}}
  inside: {kind: comparison_operator, regex: '\sin\s+\[', has: {field: operators, regex: 'in'}}
message:
  what: "Membership is tested against a list literal that starts with `$A`"
  why: "A set answers `in` by hashing in constant time and says that order does not matter, while a list is scanned item by item and suggests an order that is not used"
  after_fix: "A set literal replaces the list with the same items; the result is the same, but a set needs hashable items, so an unhashable item raises `TypeError`"
fix: "{$A, $$$R}"
```

## Examples

### Python

#### Don't

```python
if mode in ["a", "b"]:
    pass
```

#### Do

```python
if mode in {"a", "b"}:
    pass
```
