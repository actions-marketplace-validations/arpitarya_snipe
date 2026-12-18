---
id: py/implicit-cwd
title: "Path.cwd(), not Path().resolve()"
languages: [python]
fix: suggest
fix_reason: "`cwd` does not resolve symlinks in the current directory's path"
stability: preview
ported_from: [ruff/FURB177]
since: 0.5.0
---

`Path().resolve()` and `Path(".").resolve()` are written `Path.cwd()`.

**Why:** `cwd` names what is meant.

```snipe
match:
  kind: call
  all:
  - has: {field: function, kind: attribute, regex: '^(pathlib\.)?Path\(\s*(["'']\.["''])?\s*\)\.resolve$'}
  - has: {field: arguments, regex: ^\(\s*\)$}
message:
  what: "`Path().resolve()` gets the current directory the long way (line $$LINE)"
  why: "`cwd` names what is meant, and the empty `Path()` is easy to read as a mistake"
  after_fix: "`Path.cwd()` replaces it; `cwd` does not resolve symlinks in the current directory's path, so the result can differ when the working directory is reached through a link"
fix: Path.cwd()
```

## Examples

### Python

#### Don't

```python
here = Path().resolve()
```

#### Do

```python
here = Path.cwd()
```
