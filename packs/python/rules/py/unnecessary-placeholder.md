---
id: py/unnecessary-placeholder
title: "No pass beside other statements"
languages: [python]
fix: auto
stability: preview
ported_from: [ruff/PIE790, pylint/unnecessary-pass]
since: 0.5.0
---

A `pass` in a block that has other statements (a docstring counts) is removed.

**Why:** `pass` is only needed where a block would otherwise be empty.

```snipe
match:
  kind: pass_statement
  inside: {kind: block}
  any:
    - follows: {stopBy: end, not: {kind: comment}, regex: '\S'}
    - precedes: {stopBy: end, not: {kind: comment}, regex: '\S'}
message:
  what: "A `pass` sits beside other statements in this block (line $$LINE)"
  why: "`pass` is only needed where a block would otherwise be empty; next to other statements it does nothing and suggests unfinished code"
  after_fix: "The `pass` line is removed; the other statements run as before, so behaviour does not change"
fix: [remove]
```

## Examples

### Python

#### Don't

```python
def f():
    """Do nothing yet."""
    pass
```

#### Do

```python
def f():
    """Do nothing yet."""
```
