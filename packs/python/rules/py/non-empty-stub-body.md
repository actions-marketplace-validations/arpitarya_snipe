---
id: py/non-empty-stub-body
title: "A stub function has no body"
languages: [python]
files: ["**/*.pyi"]
fix: auto
stability: preview
ported_from: [ruff/PYI010]
since: 0.5.0
---

A stub function's body is only `...`.

**Why:** A stub declares a signature; a body is never run and only misleads.

```snipe
match:
  kind: block
  all:
  - inside: {kind: function_definition, field: body}
  - not: {regex: '^(\.\.\.|pass|"""[\s\S]*""")$'}
  - not:
      has: {kind: expression_statement, regex: '^(\.\.\.|"""[\s\S]*""")$', nthChild: 1}
message:
  what: "This stub function has a body that is more than `...` (line $$LINE)"
  why: "A stub only declares a signature for a type checker; a real body is never run from a stub and only misleads readers into thinking it is the implementation"
  after_fix: "The body becomes `...`; layout only for callers, since a stub is never executed"
fix: '...'
```

## Examples

### Python

#### Don't

```python path=api.pyi
def f(x: int) -> int:
    return x
```

#### Do

```python path=api.pyi
def f(x: int) -> int:
    ...
```
