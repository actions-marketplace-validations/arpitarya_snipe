---
id: py/string-or-bytes-too-long
title: "No long string literals in stubs"
languages: [python]
files: ["**/*.pyi"]
fix: auto
stability: preview
ported_from: [ruff/PYI053]
since: 0.5.0
---

A string or bytes literal longer than 50 characters in a stub is written `...`.

**Why:** Long values are implementation detail, not interface.

```snipe
match:
  kind: string
  regex: ^.{53,}$
  all:
  - not:
      inside:
        any:
        - {kind: type}
        - {kind: decorator}
        - {kind: subscript}
  - not:
      inside: {kind: expression_statement, nthChild: 1}
message:
  what: "A string or bytes literal over 50 characters in a stub (line $$LINE)"
  why: "A long literal value is implementation detail, not interface, and it bloats the stub and can drift from the real value"
  after_fix: "The literal becomes `...`; type checkers read the stub the same way, and the value stays in the implementation"
fix: '...'
```

## Examples

### Python

#### Don't

```python path=api.pyi
def f(x: str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa") -> None: ...
```

#### Do

```python path=api.pyi
def f(x: str = ...) -> None: ...
```
