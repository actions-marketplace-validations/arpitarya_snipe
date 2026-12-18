---
id: py/singledispatchmethod-function
title: "singledispatch on plain functions"
languages: [python]
fix: suggest
fix_reason: "the function then dispatches on its first argument, which is what was meant"
stability: preview
ported_from: [ruff/PLE1520]
since: 0.5.0
---

A module-level function is decorated `@functools.singledispatch`, not `@functools.singledispatchmethod`.

**Why:** `singledispatchmethod` expects a method; on a function it dispatches on the second argument.

```snipe
match:
  kind: decorator
  regex: '^@functools\.singledispatchmethod$'
  inside: {kind: decorated_definition, inside: {kind: module}}
message:
  what: "`$$MATCH` decorates a plain module-level function"
  why: "`singledispatchmethod` expects a method; on a function it dispatches on the second argument, so calls dispatch on the wrong value or fail"
  after_fix: "The decorator becomes `@functools.singledispatch`, which dispatches on the function's first argument, as was meant; registered variants that took a different argument as the dispatching one need a look"
fix: "@functools.singledispatch"
```

## Examples

### Python

#### Don't

```python
@functools.singledispatchmethod
def handle(x):
    pass
```

#### Do

```python
@functools.singledispatch
def handle(x):
    pass
```
