---
id: py/print-empty-string
title: "print(), not print('')"
languages: [python]
fix: auto
stability: preview
ported_from: [ruff/FURB105]
since: 0.5.0
---

`print("")` is written `print()`.

**Why:** An empty string adds nothing to the newline `print()` already writes.

```snipe
match:
  kind: call
  all:
  - has: {field: function, regex: ^print$}
  - has: {field: arguments, regex: ^\(\s*(""|'')\s*\)$}
message:
  what: "`$$MATCH` passes an empty string to `print`"
  why: "An empty string adds nothing to the newline `print()` already writes, so the argument is noise"
  after_fix: "`print()` replaces it and writes the same blank line"
fix: print()
```

## Examples

### Python

#### Don't

```python
print("")
```

#### Do

```python
print()
```
