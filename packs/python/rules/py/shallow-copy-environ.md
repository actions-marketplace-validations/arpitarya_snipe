---
id: py/shallow-copy-environ
title: "os.environ.copy(), not copy.copy(os.environ)"
languages: [python]
fix: suggest
fix_reason: "the copy becomes a plain dict that no longer writes through to the environment, which is what was meant"
stability: preview
ported_from: [ruff/PLW1507]
since: 0.5.0
---

`copy.copy(os.environ)` is written `os.environ.copy()`.

**Why:** `copy.copy` of `os.environ` shares the underlying environment, so changes to the copy change the process environment.

```snipe
match:
  pattern: copy.copy(os.environ)
message:
  what: "`$$MATCH` copies `os.environ` with `copy.copy`"
  why: "`copy.copy` of `os.environ` shares the underlying process environment, so a change to the supposed copy also changes the real environment and affects later child processes"
  after_fix: "`os.environ.copy()` gives a plain `dict` that no longer writes through to the environment, which is what a copy is for; code that counted on the write-through must set `os.environ` itself"
fix: "os.environ.copy()"
```

## Examples

### Python

#### Don't

```python
env = copy.copy(os.environ)
```

#### Do

```python
env = os.environ.copy()
```
