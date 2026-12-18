---
id: py/invalid-field-call
title: "dataclasses.field() only in a dataclass body"
languages: [python]
fix: manual
fix_reason: "the value moves into a dataclass, or the call is replaced by the value it was meant to make"
fix_exception: restructure
stability: preview
ported_from: [pylint/invalid-field-call]
since: 0.5.0
---

`dataclasses.field()` (or `field()` imported from it) is called only as the value of an annotated class attribute.

**Why:** Elsewhere `field()` returns an inert `Field` object and does nothing.

```snipe
match:
  kind: call
  has: {field: function, pattern: $F, regex: '^(dataclasses\.)?field$'}
  not:
    inside:
      kind: assignment
      field: right
      has: {field: type, kind: type}
      inside: {kind: expression_statement, inside: {kind: block, inside: {kind: class_definition}}}
where:
  $$MATCH: {imported-from: dataclasses}
message:
  what: "`$F()` is called outside the value of a dataclass attribute"
  why: "`field()` only has an effect as the default of an annotated attribute in a dataclass body; anywhere else it returns an inert `Field` object that does nothing, so the value you meant to build is never produced"
  after_fix: "Use `$F()` only as the value of an annotated attribute in a `@dataclass`, or write the plain value instead; which one is meant is yours to decide, and the object then holds a real value"
```

## How to fix

1. Use `field()` only as an annotated attribute of a `@dataclass`; elsewhere, write the value.

## Examples

### Python

#### Don't

```python
from dataclasses import field

items = field(default_factory=list)
```

#### Do

```python
from dataclasses import dataclass, field


@dataclass
class Cart:
    items: list = field(default_factory=list)
```
