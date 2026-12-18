---
id: py/unnecessary-class-parentheses
title: "class A:, not class A():"
languages: [python]
fix: auto
stability: preview
ported_from: [ruff/UP039]
since: 0.5.0
---

A class with no bases is written without empty parentheses.

**Why:** The parentheses say nothing.

```snipe
match:
  kind: argument_list
  regex: '^\(\s*\)$'
  inside: {kind: class_definition, has: {field: name, pattern: $N}}
message:
  what: "The class `$N` has empty parentheses and no bases"
  why: "The empty parentheses say nothing and suggest a base list that was forgotten or removed"
  after_fix: "The `()` is removed so the header reads `class $N:`; the class is the same"
fix: ""
```

## Examples

### Python

#### Don't

```python
class A():
    pass
```

#### Do

```python
class A:
    pass
```
