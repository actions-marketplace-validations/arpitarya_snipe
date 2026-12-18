---
id: py/stub-body-multiple-statements
title: "A stub function's body is one statement"
languages: [python]
files: ["**/*.pyi"]
fix: manual
fix_reason: "the body is replaced by `...`, and a docstring kept if wanted"
fix_exception: restructure
stability: preview
ported_from: [ruff/PYI048]
since: 0.5.0
---

A function in a stub has a body of one statement: `...`, or a docstring.

**Why:** A stub declares; any code in it is never run, and several statements suggest it was copied from an implementation.

```snipe
match:
  kind: function_definition
  has: {field: body, has: {nthChild: 2, not: {kind: comment}}}
  all: [{has: {field: name, pattern: $F}}]
message:
  what: "The stub function `$F` has a body of more than one statement"
  why: "A stub only declares the signature, so code in the body is never run, and several statements suggest the implementation was copied into the stub"
  after_fix: "You replace the body with `...` and may keep a docstring; the stub then declares only the interface, and type checkers read it the same way"
```

## How to fix

1. Replace the body with `...` (a docstring may stay).

## Examples

### Python

#### Don't

```python path=api.pyi
def f() -> int:
    x = 1
    return x
```

#### Do

```python path=api.pyi
def f() -> int: ...
```
