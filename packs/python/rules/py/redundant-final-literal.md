---
id: py/redundant-final-literal
title: "No Final[Literal[...]] beside its own value"
languages: [python]
fix: auto
stability: preview
ported_from: [ruff/PYI064]
since: 0.5.0
---

`x: Final[Literal[1]] = 1` is written `x: Final = 1`: `Final` with a literal value already has that literal type.

**Why:** The annotation repeats the value.

```snipe
match:
  kind: assignment
  pattern: '$N: Final[Literal[$V]] = $V'
  has: {field: type, pattern: $T}
message:
  what: "`$N` is annotated `$T` and assigned the same literal `$V`"
  why: "`Final` with a literal value already gives the variable that literal type, so the annotation repeats the value and has to be edited together with it"
  after_fix: "The annotation becomes `Final`, and type checkers infer the same literal type from the value"
fix:
  - replace: {target: $T, with: Final}
```

## Examples

### Python

#### Don't

```python
LIMIT: Final[Literal[10]] = 10
```

#### Do

```python
LIMIT: Final = 10
```
