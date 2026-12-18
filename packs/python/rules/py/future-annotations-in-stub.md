---
id: py/future-annotations-in-stub
title: "No __future__ annotations in stubs"
languages: [python]
files: ["**/*.pyi"]
fix: auto
stability: preview
ported_from: [ruff/PYI044]
since: 0.5.0
---

A stub does not import `annotations` from `__future__`.

**Why:** Stubs are never executed; the import does nothing.

```snipe
match:
  kind: future_import_statement
  regex: '^from\s+__future__\s+import\s+annotations$'
message:
  what: "`$$MATCH` is in a stub file"
  why: "Stubs are never executed, so the import does nothing and only suggests that the file runs"
  after_fix: "The import line is deleted; a stub is read by type checkers only, so nothing changes"
fix: [remove]
```

## Examples

### Python

#### Don't

```python path=api.pyi
from __future__ import annotations
def f() -> None: ...
```

#### Do

```python path=api.pyi
def f() -> None: ...
```
