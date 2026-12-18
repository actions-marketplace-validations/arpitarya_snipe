---
id: py/convert-typed-dict-functional-to-class
title: "TypedDict as a class"
languages: [python]
fix: manual
fix_reason: "the call becomes a class body with one annotated line per key"
fix_exception: restructure
stability: preview
ported_from: [ruff/UP013]
since: 0.5.0
---

`Point = TypedDict("Point", {"x": int})` is written as a `class Point(TypedDict):` with annotated fields.

**Why:** The class form reads as a type, and supports docstrings and inheritance.

```snipe
match:
  kind: assignment
  has:
    field: right
    kind: call
    all:
    - has: {field: function, pattern: $F, regex: '^(typing\.)?TypedDict$'}
    - has:
        field: arguments
        has:
          kind: dictionary
          has:
            kind: pair
            has: {kind: string, nthChild: 1, regex: '^["''][A-Za-z_]\w*["'']$'}
message:
  what: "`$F(...)` declares a typed dict with the call syntax"
  why: "The class form reads as a type and supports docstrings and inheritance, which the call form cannot carry"
  after_fix: "You write `class Name(TypedDict):` with one `key: type` line per entry, which type checkers read the same way; nothing changes at run time"
```

## How to fix

1. Write `class Name(TypedDict):` with one `key: type` line per entry.

## Examples

### Python

#### Don't

```python
Point = TypedDict("Point", {"x": int, "y": int})
```

#### Do

```python
class Point(TypedDict):
    x: int
    y: int
```
