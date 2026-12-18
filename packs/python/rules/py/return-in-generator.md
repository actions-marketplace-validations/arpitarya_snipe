---
id: py/return-in-generator
title: "No return value in a generator"
languages: [python]
fix: manual
fix_reason: "whether the value should be yielded or the function split is the author's"
fix_exception: restructure
stability: preview
ported_from: [ruff/B901]
since: 0.5.0
---

A function that `yield`s does not also `return` a value.

**Why:** The value goes to `StopIteration.value`, which a `for` loop discards; it was usually meant to be yielded.

```snipe
match:
  kind: return_statement
  regex: '^return\s+\S'
  not: {regex: '^return\s+None$'}
  inside:
    kind: function_definition
    stopBy: {kind: function_definition}
    has: {stopBy: {any: [{kind: function_definition}, {kind: lambda}, {kind: class_definition}]}, kind: yield}
    not: {regex: '^async\s'}
    all: [{has: {field: name, pattern: $F}}]
message:
  what: "The generator `$F` returns a value"
  why: "A value returned from a generator goes into `StopIteration.value`, which a `for` loop throws away, so callers never see it; it was usually meant to be yielded"
  after_fix: "You decide whether to `yield` the value or move the non-generator part into its own function; afterwards the value reaches the caller instead of being discarded"
```

## How to fix

1. Yield the value, or move the non-generator part into its own function.

## Examples

### Python

#### Don't

```python
def gen():
    yield 1
    return 2
```

#### Do

```python
def gen():
    yield 1
    yield 2
```
