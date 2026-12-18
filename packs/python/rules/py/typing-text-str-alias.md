---
id: py/typing-text-str-alias
title: "str, not typing.Text"
languages: [python]
fix: suggest
fix_reason: "the `typing` import may become unused"
stability: preview
ported_from: [ruff/UP019]
since: 0.5.0
---

`typing.Text` is written `str`.

**Why:** `Text` was an alias kept for Python 2 and is deprecated.

```snipe
match:
  kind: identifier
  regex: '^Text$'
  inside: {kind: type, stopBy: end}
message:
  what: "`$$MATCH` is the Python 2-era alias for `str` in this annotation"
  why: "`typing.Text` was kept for Python 2 compatibility and is deprecated; it makes a reader wonder whether it differs from `str`, and it is not a distinct type"
  after_fix: "`str` is the same type, so checking is unchanged; if `Text` was the last use of the `typing` import, that import becomes unused and should go too"
fix: "str"
```

## Examples

### Python

#### Don't

```python
def f(x: Text) -> None:
    pass
```

#### Do

```python
def f(x: str) -> None:
    pass
```
