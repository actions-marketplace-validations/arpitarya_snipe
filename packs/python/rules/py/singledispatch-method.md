---
id: py/singledispatch-method
title: "singledispatchmethod on methods"
languages: [python]
fix: suggest
fix_reason: "the method then dispatches on its first argument after `self`, which is what was meant"
stability: preview
ported_from: [ruff/PLE1519]
since: 0.5.0
---

A method is decorated `@functools.singledispatchmethod`, not `@functools.singledispatch`.

**Why:** `singledispatch` dispatches on the first argument, which for a method is `self`.

```snipe
match:
  kind: decorator
  regex: '^@functools\.singledispatch$'
  inside: {kind: decorated_definition, inside: {kind: block, inside: {kind: class_definition}}}
message:
  what: "`$$MATCH` decorates a method, where it dispatches on `self`"
  why: "`singledispatch` dispatches on the first argument, which for a method is always `self`, so every call picks the same implementation and the other registered types are never used"
  after_fix: "The decorator becomes `@functools.singledispatchmethod`, which dispatches on the first argument after `self`; this is what was meant, but the `register` calls on the method should be checked"
fix: "@functools.singledispatchmethod"
```

## Examples

### Python

#### Don't

```python
class A:
    @functools.singledispatch
    def handle(self, x):
        pass
```

#### Do

```python
class A:
    @functools.singledispatchmethod
    def handle(self, x):
        pass
```
