---
id: py/global-at-module-level
title: "No global at module level"
languages: [python]
fix: auto
stability: preview
ported_from: [ruff/PLW0604]
since: 0.5.0
---

A `global` statement does not appear at module level.

**Why:** Every module-level name is already global; the statement does nothing.

```snipe
match:
  kind: global_statement
  inside: {kind: module}
message:
  what: "`$$MATCH` is written at module level"
  why: "Every module-level name is already global, so the statement does nothing and suggests a function scope that is not there"
  after_fix: "The statement is deleted; the name is global either way, so behaviour does not change"
fix: [remove]
```

## Examples

### Python

#### Don't

```python
global count
count = 0
```

#### Do

```python
count = 0
```
