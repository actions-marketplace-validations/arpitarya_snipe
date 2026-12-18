---
id: py/list-reverse-copy
title: "x.reverse(), not x = x[::-1]"
languages: [python]
fix: suggest
fix_reason: "`reverse` changes the list in place, which other references to it now see"
stability: preview
ported_from: [ruff/FURB187]
since: 0.5.0
---

`items = items[::-1]` is written `items.reverse()`.

**Why:** Reversing in place does not copy the list.

```snipe
match:
  kind: expression_statement
  has: {kind: assignment, pattern: '$X = $X[::-1]'}
constraints:
  X: {kind: identifier}
message:
  what: "`$X = $X[::-1]` builds a reversed copy of `$X` just to assign it back"
  why: "The slice allocates a whole new list and rebinds the name, when `reverse()` flips the list in place without a copy"
  after_fix: "`$X.reverse()` reverses the list in place; any other name that refers to the same list now sees the reversed order too, where the old line left it untouched"
fix: "$X.reverse()"
```

## Examples

### Python

#### Don't

```python
items = items[::-1]
```

#### Do

```python
items.reverse()
```
