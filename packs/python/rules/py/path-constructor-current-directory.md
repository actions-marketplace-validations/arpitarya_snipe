---
id: py/path-constructor-current-directory
title: "Path(), not Path(\".\")"
languages: [python]
fix: auto
stability: preview
ported_from: [ruff/PTH201]
since: 0.5.0
---

`Path(".")` is written `Path()`.

**Why:** The current directory is the default.

```snipe
match:
  kind: argument_list
  regex: '^\(\s*["'']\.["'']\s*\)$'
  inside: {kind: call, has: {field: function, regex: '^(pathlib\.)?(Path|PurePath)$'}}
message:
  what: "`Path$$MATCH` spells out the current directory the constructor already defaults to"
  why: "With no argument `Path()` is the current directory, so the `\".\"` only adds noise"
  after_fix: "`Path()` replaces it and means the same path"
fix: '()'
```

## Examples

### Python

#### Don't

```python
here = Path(".")
```

#### Do

```python
here = Path()
```
