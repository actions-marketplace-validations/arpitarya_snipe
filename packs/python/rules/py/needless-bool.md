---
id: py/needless-bool
title: "Return the condition, not True or False"
languages: [python]
fix: suggest
fix_reason: "`bool(...)` calls `__bool__`, just as the `if` did; the text changes"
stability: preview
ported_from: [ruff/SIM103, pylint/simplifiable-if-statement]
since: 0.5.0
---

`if cond: return True else: return False` is written `return bool(cond)`.

**Why:** The branches restate the condition.

```snipe
match:
  kind: if_statement
  pattern: |
    if $C:
        return True
    else:
        return False
message:
  what: "`if $C: return True else: return False` restates its own condition"
  why: "The two branches only turn the condition into a bool, so a reader checks both branches to learn what a single expression says"
  after_fix: "`return bool($C)` gives the same bool, since `bool` runs the same `__bool__` test as the `if` did; the text changes and the result does not"
fix: "return bool($C)"
```

## Examples

### Python

#### Don't

```python
def ok(x):
    if x > 0:
        return True
    else:
        return False
```

#### Do

```python
def ok(x):
    return bool(x > 0)
```
