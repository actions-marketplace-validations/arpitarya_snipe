---
id: py/any-eq-ne-annotation
title: "object, not Any, for __eq__'s other"
languages: [python]
fix: auto
stability: preview
ported_from: [ruff/PYI032]
since: 0.5.0
---

The `other` parameter of `__eq__` and `__ne__` is annotated `object`, not `Any`.

**Why:** `object` is what the protocol accepts; `Any` turns type checking off for the argument.

```snipe
match:
  kind: type
  regex: '^(typing\.)?Any$'
  inside: {kind: typed_parameter, inside: {kind: parameters, inside: {kind: function_definition, has: {field: name, regex: '^__(eq|ne)__$'}}}}
message:
  what: "`$$MATCH` annotates the `other` argument of `__eq__` or `__ne__`"
  why: "`object` is what the comparison protocol accepts, while `Any` turns type checking off for the argument so a wrong comparison goes unseen"
  after_fix: "The annotation becomes `object`; runtime behaviour does not change, and the type checker now checks what the method does with `other`"
fix: "object"
```

## Examples

### Python

#### Don't

```python
class A:
    def __eq__(self, other: Any) -> bool: ...
```

#### Do

```python
class A:
    def __eq__(self, other: object) -> bool: ...
```
