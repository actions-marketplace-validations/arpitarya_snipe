---
id: py/typed-argument-default-in-stub
title: "Simple defaults only in stubs"
languages: [python]
files: ["**/*.pyi"]
fix: auto
stability: preview
ported_from: [ruff/PYI011]
since: 0.5.0
---

A typed parameter's default in a stub is `...` unless it is a short literal (a number, short string, `None`, `True`, `False`).

**Why:** The default's value is not part of the interface type checkers read; `...` keeps stubs simple.

```snipe
match:
  kind: typed_default_parameter
  has: {field: value, pattern: $V, not: {any: [{kind: integer}, {kind: float}, {kind: none}, {kind: 'true'}, {kind: 'false'}, {kind: ellipsis}, {kind: string, regex: '^.{0,52}$'}, {kind: unary_operator, regex: '^-\d'}]}}
message:
  what: "The stub spells out the default `$V` instead of `...`"
  why: "A stub's default value is not part of the interface type checkers read, so writing it out only adds noise and can drift from the real implementation"
  after_fix: "The default becomes `...`; the parameter's type and the signature a checker sees are unchanged"
fix:
  - replace: {target: $V, with: "..."}
```

## Examples

### Python

#### Don't

```python path=api.pyi
def f(x: list[int] = [1, 2]) -> None: ...
```

#### Do

```python path=api.pyi
def f(x: list[int] = ...) -> None: ...
```
