---
id: py/use-sequence-for-iteration
title: "Iterate a tuple, not a set literal"
languages: [python]
fix: suggest
fix_reason: "the order becomes the written order, where the set's was arbitrary; duplicates are kept"
stability: preview
ported_from: [ruff/PLC0208, pylint/use-sequence-for-iteration]
since: 0.5.0
---

A `for` loop does not iterate a set literal.

**Why:** A set's order is arbitrary, so the loop's order is too.

```snipe
match:
  kind: set
  pattern: "{$A, $$$R}"
  inside: {kind: for_statement, field: right}
message:
  what: "`for` iterates the set literal `$$MATCH`"
  why: "A set's iteration order is arbitrary, so the loop runs in an order that is not the written one and can differ between runs or Python builds"
  after_fix: "A tuple replaces the set, so the loop runs in the written order and keeps duplicates; check that the order is acceptable or that duplicates cannot occur"
fix: "($A, $$$R)"
```

## Examples

### Python

#### Don't

```python
for mode in {"r", "w"}:
    print(mode)
```

#### Do

```python
for mode in ("r", "w"):
    print(mode)
```
