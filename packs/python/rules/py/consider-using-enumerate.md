---
id: py/consider-using-enumerate
title: "enumerate, not range(len(...))"
languages: [python]
fix: manual
fix_reason: "the item's name is the author's"
fix_exception: value
stability: preview
ported_from: [pylint/consider-using-enumerate]
since: 0.5.0
---

`for i in range(len(xs)):` whose body reads `xs[i]` iterates `enumerate(xs)` instead.

**Why:** `enumerate` gives the index and the item together, without indexing.

```snipe
match:
  kind: for_statement
  all:
    - has: {field: left, kind: identifier, pattern: $I}
    - has: {field: right, pattern: range(len($L))}
    - has: {field: body, has: {kind: subscript, stopBy: end, pattern: '$L[$I]'}}
message:
  what: "`$I` indexes `$L` through `range(len($L))`"
  why: "Looping on indexes and then reading `$L[$I]` is noisier than needed, and breaks if `$L` is an iterator or any non-indexable iterable"
  after_fix: "`enumerate($L)` gives the index and the item together, and you choose the item's name and use it for `$L[$I]`; the loop visits the same elements"
```

## How to fix

1. Write `for i, item in enumerate(xs):` and use `item` for `xs[i]`.

## Examples

### Python

#### Don't

```python
for i in range(len(names)):
    print(i, names[i])
```

#### Do

```python
for i, name in enumerate(names):
    print(i, name)
```
