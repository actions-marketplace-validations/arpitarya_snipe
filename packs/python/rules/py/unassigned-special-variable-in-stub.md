---
id: py/unassigned-special-variable-in-stub
title: "A stub gives __all__ its value"
languages: [python]
files: ["**/*.pyi"]
fix: manual
fix_reason: "the names it lists are the author's"
fix_exception: value
stability: preview
ported_from: [ruff/PYI035]
since: 0.5.0
---

In a stub, `__all__`, `__match_args__` and `__slots__` are assigned their value, not only annotated.

**Why:** Type checkers read the value of these names; an annotation alone tells them nothing.

```snipe
match:
  kind: assignment
  not: {regex: '='}
  all:
    - has: {field: left, pattern: $N, regex: '^__(all|match_args|slots)__$'}
    - has: {field: type, kind: type}
message:
  what: "`$N` is only annotated in the stub and never assigned"
  why: "Type checkers read the value of `__all__`, `__match_args__` and `__slots__`; an annotation alone tells them nothing, so the exported names or match positions are unknown"
  after_fix: "Assign the list yourself (`$N = [...]`); you choose which names belong, and checkers then see them as the module's real interface"
```

## How to fix

1. Assign the value: `__all__ = ["name", ...]`.

## Examples

### Python

#### Don't

```python path=api.pyi
__all__: list[str]
```

#### Do

```python path=api.pyi
__all__ = ["connect"]
```
