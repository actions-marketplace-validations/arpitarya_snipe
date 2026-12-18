---
id: py/open-file-with-context-handler
title: "Open files in a with statement"
languages: [python]
fix: manual
fix_reason: "the code that uses the file moves into the `with` block"
fix_exception: restructure
stability: preview
ported_from: [ruff/SIM115]
since: 0.5.0
---

A file opened with `open()` and assigned to a name is opened in a `with` statement instead.

**Why:** `with` closes the file even when an exception is raised; a bare `open` leaks it until garbage collection.

```snipe
match:
  kind: assignment
  has: {field: right, kind: call, has: {field: function, regex: '^(open|io\.open|codecs\.open|tempfile\.(TemporaryFile|NamedTemporaryFile))$'}}
  not: {inside: {kind: with_statement, stopBy: end}}
message:
  what: "A file is opened with a bare `open`-style call and bound to a name outside a `with` block (line $$LINE)"
  why: "Only `with` closes the file when an exception is raised; a bare `open` leaks the handle until garbage collection, which can exhaust file descriptors or leave buffered writes unflushed"
  after_fix: "Write `with open(...) as f:` and move the code that uses `f` into the block; the file then closes at the block's end, and `f` is no longer usable after it"
```

## How to fix

1. Write `with open(...) as f:` and move the code that uses `f` into the block.

## Examples

### Python

#### Don't

```python
f = open("data.txt")
data = f.read()
```

#### Do

```python
with open("data.txt") as f:
    data = f.read()
```
