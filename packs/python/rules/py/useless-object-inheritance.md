---
id: py/useless-object-inheritance
title: "No explicit object base"
languages: [python]
fix: auto
stability: preview
ported_from: [ruff/UP004]
since: 0.5.0
---

A class does not list `object` as its only base.

**Why:** Every Python 3 class inherits from `object`.

```snipe
match:
  kind: argument_list
  regex: '^\(\s*object\s*\)$'
  inside: {kind: class_definition}
message:
  what: "This class lists `object` as its only base: `$$MATCH`"
  why: "Every Python 3 class already inherits from `object`, so naming it only carries over a Python 2 habit and adds noise to the class line"
  after_fix: "The parentheses are removed and the class has the same base `object` implicitly; behaviour does not change"
fix: ""
```

## Examples

### Python

#### Don't

```python
class A(object):
    pass
```

#### Do

```python
class A:
    pass
```
