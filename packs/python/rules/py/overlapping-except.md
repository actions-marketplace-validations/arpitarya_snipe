---
id: py/overlapping-except
title: "An except tuple does not list an exception twice over"
languages: [python]
fix: manual
fix_reason: "whether the broad or the narrow name was meant is the author's"
fix_exception: value
stability: preview
ported_from: [pylint/overlapping-except]
since: 0.5.0
---

An `except (A, B)` tuple does not list `Exception` (or `BaseException`) beside another exception it already covers.

**Why:** The narrower name is dead; the tuple reads as if it were handled separately.

```snipe
match:
  kind: tuple
  inside: {kind: except_clause}
  all:
    - has: {kind: identifier, regex: '^(Exception|BaseException)$'}
    - has: {kind: identifier, regex: '(Error|Exception|Warning|Exit|Interrupt|Iteration)$', not: {regex: '^(Exception|BaseException)$'}}
message:
  what: "The `except` tuple `$$MATCH` lists `Exception` beside an exception it already covers"
  why: "`Exception` (or `BaseException`) catches every narrower name in the tuple, so those names are dead and the tuple reads as if they were handled separately"
  after_fix: "Keep the exceptions the handler is really meant for and drop the ones another already covers; you decide whether the broad or the narrow name was meant, and the handler then catches exactly that"
```

## How to fix

1. Keep the exceptions the handler is meant for, and drop the ones another already covers.

## Examples

### Python

#### Don't

```python
try:
    run()
except (ValueError, Exception):
    pass
```

#### Do

```python
try:
    run()
except Exception:
    pass
```
