---
id: py/unnecessary-type-union
title: "type[A | B], not type[A] | type[B]"
languages: [python]
fix: suggest
fix_reason: "the annotation text changes; the type is the same"
stability: preview
ported_from: [ruff/PYI055]
since: 0.5.0
---

`type[A] | type[B]` is written `type[A | B]`.

**Why:** One `type[...]` reads as the one thing it is.

```snipe
match:
  kind: union_type
  all:
  - not:
      has: {kind: type, nthChild: 3}
  - has:
      kind: type
      nthChild: 1
      has:
        kind: generic_type
        regex: ^type\[
        has:
          kind: type_parameter
          not:
            has: {kind: type, nthChild: 2}
          has: {kind: type, pattern: $A}
  - has:
      kind: type
      nthChild: 2
      has:
        kind: generic_type
        regex: ^type\[
        has:
          kind: type_parameter
          not:
            has: {kind: type, nthChild: 2}
          has: {kind: type, pattern: $B}
message:
  what: "`type[$A] | type[$B]` is a union of two `type[...]` annotations"
  why: "Two `type[...]` wrappers say what one says more directly; `type[$A | $B]` reads as the single thing it is, a class that is either `$A` or `$B`"
  after_fix: "The annotation text becomes `type[$A | $B]`, which type checkers treat as the same type; only the spelling changes"
fix: type[$A | $B]
```

## Examples

### Python

#### Don't

```python
def f(x: type[int] | type[str]) -> None: ...
```

#### Do

```python
def f(x: type[int | str]) -> None: ...
```
