---
id: py/unnecessary-list-cast
title: "No list() around a loop's iterable"
languages: [python]
fix: suggest
fix_reason: "without the copy, changing the iterable inside the loop affects the loop"
stability: preview
ported_from: [ruff/PERF101]
since: 0.5.0
---

`for x in list(items):` over a list, tuple or set literal or comprehension is written `for x in items:`.

**Why:** The copy costs memory and time for nothing.

```snipe
match:
  kind: call
  pattern: list($X)
  inside: {kind: for_statement, field: right}
constraints:
  X: {any: [{kind: list}, {kind: tuple}, {kind: set}, {kind: list_comprehension}]}
message:
  what: "The loop iterates a `list()` copy of `$X`"
  why: "The copy of a literal or comprehension costs memory and time, and nothing else holds that object to protect from changes"
  after_fix: "The loop iterates `$X` directly; the items are the same, but code in the loop that changes the iterable would now affect the loop"
fix: "$X"
```

## Examples

### Python

#### Don't

```python
for x in list([1, 2, 3]):
    print(x)
```

#### Do

```python
for x in [1, 2, 3]:
    print(x)
```
