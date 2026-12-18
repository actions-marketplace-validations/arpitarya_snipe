---
id: py/invalid-all-format
title: "__all__ is a list or tuple"
languages: [python]
fix: manual
fix_reason: "the names to export are the author's"
fix_exception: value
stability: preview
ported_from: [ruff/PLE0605]
since: 0.5.0
---

`__all__` is assigned a list or tuple of strings, not a string or other value.

**Why:** A string is iterated character by character, so `from m import *` imports each letter.

```snipe
match:
  kind: assignment
  all:
  - has: {field: left, regex: ^__all__$}
  - has:
      field: right
      pattern: $V
      any:
      - {kind: string}
      - {kind: integer}
      - {kind: dictionary}
      - {kind: set}
      - {kind: none}
message:
  what: "`__all__` is assigned `$V`, which is not a list or tuple of names"
  why: "`from m import *` iterates `__all__`, so a string is read one character at a time and each letter is looked up as a name; other values raise an error or export nothing"
  after_fix: "Write `__all__` as a list or tuple of name strings; which names to export is yours to decide, and star-imports then bring in exactly those names"
```

## How to fix

1. Write `__all__ = ["name", ...]`.

## Examples

### Python

#### Don't

```python
__all__ = "load"
```

#### Do

```python
__all__ = ["load"]
```
