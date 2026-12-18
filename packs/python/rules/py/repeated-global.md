---
id: py/repeated-global
title: "One global statement"
languages: [python]
fix: auto
stability: preview
ported_from: [ruff/FURB154]
since: 0.5.0
---

Consecutive `global` (or `nonlocal`) statements are merged into one.

**Why:** One statement lists the names together.

```snipe
match:
  kind: global_statement
  has: {kind: identifier, pattern: $N}
  regex: '^global\s+\w+$'
  follows: {kind: global_statement, pattern: $PREV}
message:
  what: "`global $N` sits in its own statement right after `$PREV`"
  why: "Several consecutive `global` statements declare names that one statement can list together, so the declarations are spread over extra lines and are harder to scan"
  after_fix: "The name is added to the `global` statement above and this line is removed; the same names stay global, so behaviour does not change"
fix:
  - remove: $$MATCH
  - replace: {target: $PREV, with: "$PREV, $N"}
```

## Examples

### Python

#### Don't

```python
def f():
    global a
    global b
```

#### Do

```python
def f():
    global a, b
```
