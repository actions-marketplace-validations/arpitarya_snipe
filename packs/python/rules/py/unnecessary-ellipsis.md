---
id: py/unnecessary-ellipsis
title: "No ... beside other statements"
languages: [python]
fix: auto
stability: preview
ported_from: [pylint/unnecessary-ellipsis]
since: 0.5.0
---

A `...` statement in a block that has other statements (a docstring counts) is removed.

**Why:** `...` is only a placeholder for an empty block.

```snipe
match:
  kind: expression_statement
  regex: '^\.\.\.$'
  inside: {kind: block}
  any:
    - follows: {stopBy: end, not: {kind: comment}, regex: '\S'}
    - precedes: {stopBy: end, not: {kind: comment}, regex: '\S'}
message:
  what: "A `...` placeholder sits beside other statements in this block (line $$LINE)"
  why: "`...` only stands in for an empty block; next to a docstring or other statements it does nothing and suggests the body is unfinished"
  after_fix: "The `...` line is removed; the other statements run as before, so behaviour does not change"
fix: [remove]
```

## Examples

### Python

#### Don't

```python
def f():
    """Not built yet."""
    ...
```

#### Do

```python
def f():
    """Not built yet."""
```
