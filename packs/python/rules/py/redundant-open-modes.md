---
id: py/redundant-open-modes
title: "No default mode in open()"
languages: [python]
fix: auto
stability: preview
ported_from: [ruff/UP015]
since: 0.5.0
---

`open(path, "r")` is written `open(path)`.

**Why:** `"r"` (text read) is the default.

```snipe
match:
  pattern: open($P, $M)
constraints:
  M: {regex: '^["''](r|rt|tr)["'']$'}
  P: {not: {any: [{kind: keyword_argument}, {kind: list_splat}]}}
message:
  what: "`$M` is the default mode of `open($P, ...)`"
  why: "`r` means text read, which `open` does when no mode is given, so the argument repeats the default and adds noise"
  after_fix: "The mode argument is removed; `open($P)` opens the file the same way"
fix: "open($P)"
```

## Examples

### Python

#### Don't

```python
f = open(path, "r")
```

#### Do

```python
f = open(path)
```
