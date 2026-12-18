---
id: py/duplicate-literal-member
title: "No value twice in a Literal"
languages: [python]
fix: auto
stability: preview
ported_from: [ruff/PYI062]
since: 0.5.0
---

A `Literal[...]` lists each value once.

**Why:** The duplicate adds nothing.

```snipe
match:
  kind: type
  pattern: $V
  follows: {stopBy: end, kind: type, pattern: $V}
  inside: {kind: type_parameter, inside: {kind: generic_type, regex: '^(typing\.)?Literal\['}}
message:
  what: "`$V` is listed more than once in this `Literal`"
  why: "A `Literal` is a set of allowed values, so the repeat adds nothing and usually means a different value was meant here"
  after_fix: "The repeat is removed; the set of allowed values is the same, so type checking is unchanged"
fix: [remove]
```

## Examples

### Python

#### Don't

```python
def f(m: Literal["r", "w", "r"]) -> None: ...
```

#### Do

```python
def f(m: Literal["r", "w"]) -> None: ...
```
