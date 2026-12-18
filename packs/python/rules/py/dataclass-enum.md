---
id: py/dataclass-enum
title: "No @dataclass on an Enum"
languages: [python]
fix: suggest
fix_reason: "removing the decorator drops the generated methods the enum did not use"
stability: preview
ported_from: [ruff/RUF049]
since: 0.5.0
---

An `Enum` subclass is not decorated `@dataclass`.

**Why:** Enum members are created by the metaclass; the dataclass machinery conflicts with it and the docs say not to combine them.

```snipe
match:
  kind: decorator
  regex: '^@(dataclasses\.)?dataclass\b'
  inside:
    kind: decorated_definition
    has: {field: definition, kind: class_definition, has: {field: superclasses, regex: '\b(Enum|IntEnum|StrEnum|Flag|IntFlag)\b'}}
message:
  what: "`$$MATCH` decorates a class that is an Enum"
  why: "Enum members are created by the metaclass and the dataclass machinery conflicts with it, so the combination misbehaves and the docs say not to use it"
  after_fix: "The decorator is removed and the enum keeps its members; the methods the dataclass generated (such as `__init__` and `__eq__`) are gone, so check nothing relied on them"
fix: [remove]
```

## Examples

### Python

#### Don't

```python
@dataclass
class Color(Enum):
    RED = 1
```

#### Do

```python
class Color(Enum):
    RED = 1
```
