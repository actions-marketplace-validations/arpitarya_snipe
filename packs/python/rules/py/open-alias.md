---
id: py/open-alias
title: "open(), not io.open()"
languages: [python]
fix: auto
stability: preview
ported_from: [ruff/UP020]
since: 0.5.0
---

`io.open` is written `open`.

**Why:** In Python 3 they are the same function.

```snipe
match:
  kind: attribute
  regex: '^io\.open$'
  inside: {kind: call, field: function}
message:
  what: "`$$MATCH` is called where the builtin `open` does the same"
  why: "In Python 3 `io.open` and the builtin `open` are the same function, so going through `io` adds an import and a second spelling for one thing"
  after_fix: "`open` replaces it with the same behaviour; the `io` import may become unused"
fix: "open"
```

## Examples

### Python

#### Don't

```python
f = io.open(path)
```

#### Do

```python
f = open(path)
```
