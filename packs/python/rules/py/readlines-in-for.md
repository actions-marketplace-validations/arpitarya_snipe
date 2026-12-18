---
id: py/readlines-in-for
title: "Iterate the file, not readlines()"
languages: [python]
fix: auto
stability: preview
ported_from: [ruff/FURB129]
since: 0.5.0
---

`for line in f.readlines():` is written `for line in f:`.

**Why:** The file yields its lines without reading them all into a list first.

```snipe
match:
  kind: call
  pattern: $F.readlines()
  inside: {kind: for_statement, field: right}
message:
  what: "`$F.readlines()` loads every line of `$F` into a list before the loop starts"
  why: "The file object yields its lines one at a time, so the list holds the whole file in memory for nothing, which costs memory and start-up time on a large file"
  after_fix: "The loop iterates `$F` directly; it sees the same lines in the same order, read as the loop goes"
fix: "$F"
```

## Examples

### Python

#### Don't

```python
for line in f.readlines():
    print(line)
```

#### Do

```python
for line in f:
    print(line)
```
