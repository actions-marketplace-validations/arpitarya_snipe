---
id: py/os-getcwd
title: "pathlib, not os.getcwd"
languages: [python]
fix: suggest
fix_reason: "the result is a `Path` (or uses one), and `pathlib` must be imported; review code that expects a string"
stability: preview
ported_from: [ruff/PTH109]
since: 0.5.0
---

`os.getcwd()` is written with `pathlib`: `Path.cwd`.

**Why:** `pathlib` keeps paths as objects, and its methods compose; mixing the two styles makes path code harder to read.

```snipe
match:
  pattern: 'os.getcwd()'
message:
  what: "`os.getcwd()` returns the working directory as a plain string (line $$LINE)"
  why: "A string cannot be joined or inspected as a path without more `os.path` calls, so mixing it with `pathlib` makes path code harder to read"
  after_fix: "`pathlib.Path.cwd()` returns a `Path` instead of a string, so code that treats the result as a `str` needs `str(...)`; `pathlib` must be imported"
fix: 'pathlib.Path.cwd()'
```

## Examples

### Python

#### Don't

```python
x = os.getcwd()
```

#### Do

```python
x = pathlib.Path.cwd()
```
