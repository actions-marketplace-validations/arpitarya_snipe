---
id: py/pass-statement-stub-body
title: "`...`, not pass, in a stub body"
languages: [python]
files: ["**/*.pyi"]
fix: auto
stability: preview
ported_from: [ruff/PYI009]
since: 0.5.0
---

A stub function's body is `...`, not `pass`.

**Why:** `...` is the stub convention; `pass` reads as an implementation.

```snipe
match:
  kind: pass_statement
  inside: {kind: block, not: {has: {nthChild: 2}}, inside: {kind: function_definition}}
message:
  what: "A stub function's body is `$$MATCH` instead of `...`"
  why: "`...` is the stub convention; `pass` reads as an implementation that does nothing"
  after_fix: "`...` replaces it; a stub is never run, so nothing changes at run time"
fix: "..."
```

## Examples

### Python

#### Don't

```python path=api.pyi
def f(x: int) -> int:
    pass
```

#### Do

```python path=api.pyi
def f(x: int) -> int:
    ...
```
