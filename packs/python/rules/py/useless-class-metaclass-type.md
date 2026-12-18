---
id: py/useless-class-metaclass-type
title: "No metaclass=type"
languages: [python]
fix: auto
stability: preview
ported_from: [ruff/UP050]
since: 0.5.0
---

A class does not pass `metaclass=type`.

**Why:** `type` is already every class's metaclass.

```snipe
match:
  kind: keyword_argument
  regex: '^metaclass\s*=\s*type$'
  inside: {kind: argument_list, inside: {kind: class_definition}}
message:
  what: "`metaclass=type` is passed in a class definition (line $$LINE)"
  why: "`type` is already the metaclass of every class, so the argument changes nothing and suggests a custom metaclass that is not there"
  after_fix: "The argument is removed; the class keeps `type` as its metaclass, so behaviour does not change"
fix: [remove]
```

## Examples

### Python

#### Don't

```python
class A(Base, metaclass=type):
    pass
```

#### Do

```python
class A(Base):
    pass
```
