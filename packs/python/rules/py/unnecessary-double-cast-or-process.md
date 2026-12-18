---
id: py/unnecessary-double-cast-or-process
title: "No list() or tuple() inside a call that takes any iterable"
languages: [python]
fix: auto
stability: preview
ported_from: [ruff/C414]
since: 0.5.0
---

`list`, `tuple`, `set` and `sorted` are not called on the result of `list(x)` or `tuple(x)`: `set(list(x))` is `set(x)`.

**Why:** The inner call copies the iterable only for the outer one to copy it again.

```snipe
match:
  pattern: $F($G($X))
constraints:
  F: {regex: '^(list|tuple|set|sorted)$'}
  G: {regex: '^(list|tuple)$'}
  X: {not: {any: [{kind: keyword_argument}, {kind: list_splat}, {kind: dictionary_splat}]}}
message:
  what: "`$F()` is applied to `$G($X)`, so the iterable is copied twice"
  why: "The inner `$G()` builds a whole new collection only for `$F()` to read and copy it again, which costs time and memory for nothing"
  after_fix: "The inner `$G()` is removed and `$F($X)` is kept; the result is the same, built once"
fix: "$F($X)"
```

## Examples

### Python

#### Don't

```python
unique = set(list(items))
```

#### Do

```python
unique = set(items)
```
