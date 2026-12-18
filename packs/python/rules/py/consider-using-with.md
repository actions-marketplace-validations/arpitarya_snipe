---
id: py/consider-using-with
title: "A resource is opened with with"
languages: [python]
fix: manual
fix_reason: "the code that uses the resource moves into the `with` block"
fix_exception: restructure
stability: preview
ported_from: [pylint/consider-using-with]
since: 0.5.0
---

`open(...)`, `subprocess.Popen(...)` and `tempfile.TemporaryFile(...)`-style calls assigned to a name are written as a `with` statement instead.

**Why:** `with` closes the resource even when an exception is raised; a plain assignment leaks it on every error path.

```snipe
match:
  kind: assignment
  not: {inside: {kind: function_definition, has: {field: name, regex: '^__(init|enter)__$'}, stopBy: end}}
  all:
    - has: {field: left, kind: identifier, pattern: $N}
    - has: {field: right, kind: call, has: {field: function, pattern: $F, regex: '^(open|io\.open|codecs\.open|subprocess\.Popen|tempfile\.(TemporaryFile|NamedTemporaryFile|SpooledTemporaryFile|TemporaryDirectory)|zipfile\.ZipFile|tarfile\.open)$'}}
message:
  what: "`$N` holds the resource from `$F(...)` outside a `with` block"
  why: "`with` closes the resource even when an exception is raised; a plain assignment leaks the file or process on every error path until the garbage collector gets to it"
  after_fix: "You write `with $F(...) as $N:` and move the code that uses `$N` into the block; the resource is then closed on exit, and `$N` is no longer open after the block"
```

## How to fix

1. Write `with open(...) as f:` and move the code that uses it into the block.

## Examples

### Python

#### Don't

```python
f = open(path)
data = f.read()
f.close()
```

#### Do

```python
with open(path) as f:
    data = f.read()
```
