---
id: py/builtin-open
title: "Path.open, not open()"
languages: [python]
fix: suggest
fix_reason: "`pathlib` must be imported"
stability: preview
ported_from: [ruff/PTH123]
since: 0.5.0
---

`open(path)` with a path literal is written `pathlib.Path(path).open()`.

**Why:** `pathlib` keeps paths as objects.

```snipe
match:
  pattern: open($P)
constraints:
  P: {kind: string}
message:
  what: "`open($P)` opens the path literal `$P` as a plain string"
  why: "`pathlib` keeps paths as objects with joining, checking and reading methods, while a string path is easy to mangle by concatenation"
  after_fix: "`pathlib.Path($P).open()` opens the same file the same way; it needs `pathlib` imported"
fix: 'pathlib.Path($P).open()'
```

## Examples

### Python

#### Don't

```python
f = open("notes.txt")
```

#### Do

```python
f = pathlib.Path("notes.txt").open()
```
