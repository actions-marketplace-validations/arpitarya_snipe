---
id: py/str-or-repr-defined-in-stub
title: "No __str__ or __repr__ in stubs"
languages: [python]
files: ["**/*.pyi"]
fix: auto
stability: preview
ported_from: [ruff/PYI029]
since: 0.5.0
---

A stub class does not declare `__str__` or `__repr__` returning `str`.

**Why:** `object` already declares them; the declaration adds nothing.

```snipe
match:
  kind: function_definition
  all:
  - has: {field: name, pattern: $N, regex: ^__(str|repr)__$}
  - has: {field: parameters, regex: ^\(\s*self\s*\)$}
  - has: {field: return_type, regex: ^str$}
  - not:
      inside: {kind: decorated_definition}
  - inside:
      kind: block
      inside: {kind: class_definition}
message:
  what: "The stub class declares `$N` returning `str`"
  why: "`object` already declares `__str__` and `__repr__` with this signature, so the declaration adds nothing to the interface and clutters the stub"
  after_fix: "The declaration is removed; type checkers still see `$N` through `object`, so nothing about the type changes"
fix: [remove]
```

## Examples

### Python

#### Don't

```python path=api.pyi
class A:
    x: int
    def __repr__(self) -> str: ...
```

#### Do

```python path=api.pyi
class A:
    x: int
```
