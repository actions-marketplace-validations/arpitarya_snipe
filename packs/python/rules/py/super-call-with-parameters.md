---
id: py/super-call-with-parameters
title: "super(), not super(Class, self)"
languages: [python]
fix: auto
fix_reason: "auto inside a method of the named class, where the two forms are the same"
stability: preview
ported_from: [ruff/UP008, pylint/super-with-arguments]
since: 0.5.0
---

`super(MyClass, self)` inside `MyClass`'s method is written `super()`.

**Why:** The arguments repeat what Python already knows, and break if the class is renamed.

```snipe
match:
  kind: call
  pattern: super($C, $S)
  inside:
    kind: function_definition
    stopBy: end
    has: {field: parameters, regex: '^\(\s*(self|cls)\b'}
    inside: {kind: block, inside: {kind: class_definition, has: {field: name, pattern: $C}}}
constraints:
  S: {regex: '^(self|cls)$'}
message:
  what: "`super($C, ...)` repeats the class `$C` that Python already knows"
  why: "The arguments restate the enclosing class and the first parameter, and they go stale if the class is renamed, raising a TypeError or reaching the wrong parent"
  after_fix: "The call becomes `super()`, which resolves to the same parent inside a method of `$C`; behaviour does not change"
fix: "super()"
```

## Examples

### Python

#### Don't

```python
class A(B):
    def __init__(self):
        super(A, self).__init__()
```

#### Do

```python
class A(B):
    def __init__(self):
        super().__init__()
```
