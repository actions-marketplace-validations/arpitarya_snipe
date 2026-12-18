---
id: py/class-with-mixed-type-vars
title: "No Generic[...] base beside type parameters"
languages: [python]
fix: suggest
fix_reason: "the `Generic[...]` base is removed; review that its type variables are the class's parameters"
stability: preview
ported_from: [ruff/RUF053]
since: 0.5.0
---

A class with PEP 695 type parameters (`class A[T]:`) does not also list `Generic[...]` as a base.

**Why:** Mixing the two styles is a TypeError at class creation.

```snipe
match:
  kind: subscript
  regex: '^(typing\.)?Generic\['
  inside:
    kind: argument_list
    inside: {kind: class_definition, has: {kind: type_parameter}}
message:
  what: "`$$MATCH` is a base of a class that already has type parameters"
  why: "A class written `class A[T]` is already generic, and listing `Generic[...]` beside the type parameters is a TypeError when the class is created"
  after_fix: "The `Generic[...]` base is removed and the type parameters stay; check that its type variables are the class's own parameters so no generic is lost"
fix: [remove]
```

## Examples

### Python

#### Don't

```python
class Box[T](Base, Generic[T]):
    pass
```

#### Do

```python
class Box[T](Base):
    pass
```
