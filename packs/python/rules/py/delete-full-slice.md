---
id: py/delete-full-slice
title: "x.clear(), not del x[:]"
languages: [python]
fix: suggest
fix_reason: "the same for a list or dict; another type may lack `clear`"
stability: preview
ported_from: [ruff/FURB131]
since: 0.5.0
---

`del items[:]` is written `items.clear()`.

**Why:** `clear` names the operation.

```snipe
match:
  kind: delete_statement
  pattern: del $X[:]
constraints:
  X: {any: [{kind: identifier}, {kind: attribute}]}
message:
  what: "`del $X[:]` empties `$X` by deleting a full slice"
  why: "The slice form hides that the whole container is being emptied, so a reader has to recognise the idiom"
  after_fix: "`$X.clear()` names the operation and gives the same result for a list or dict; a type without a `clear` method would raise an AttributeError"
fix: "$X.clear()"
```

## Examples

### Python

#### Don't

```python
del items[:]
```

#### Do

```python
items.clear()
```
