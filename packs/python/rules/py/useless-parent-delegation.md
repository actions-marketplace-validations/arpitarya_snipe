---
id: py/useless-parent-delegation
title: "No method that only calls super()"
languages: [python]
fix: suggest
fix_reason: "the method is removed; the parent's is inherited unchanged"
stability: preview
ported_from: [pylint/useless-parent-delegation]
since: 0.5.0
---

A method whose whole body calls the parent's method of the same name with the same (no) arguments is removed.

**Why:** Inheritance already does that.

```snipe
match:
  kind: function_definition
  all:
  - has: {field: name, pattern: $M}
  - has: {field: parameters, regex: ^\(\s*self\s*\)$}
  - has:
      field: body
      regex: ^(return\s+)?super\(\)\.\w+\(\)$
      has:
        stopBy: end
        kind: attribute
        regex: ^super\(\)\.
        has: {field: attribute, pattern: $M}
  - inside:
      kind: block
      inside: {kind: class_definition}
message:
  what: "`$M` only calls `super().$M()` and does nothing else"
  why: "Inheritance already runs the parent's `$M` when the subclass does not define it, so the override only adds a stack frame and a method to maintain"
  after_fix: "The method is removed and the parent's `$M` is inherited unchanged; check that nothing relies on the override, such as a decorator, a docstring or a `__qualname__` lookup"
fix: [remove]
```

## Examples

### Python

#### Don't

```python
class A(B):
    def close(self):
        super().close()
    def run(self):
        pass
```

#### Do

```python
class A(B):
    def run(self):
        pass
```
