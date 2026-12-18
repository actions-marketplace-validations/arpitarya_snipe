---
id: py/repeated-keyword-argument
title: "No keyword passed twice"
languages: [python]
fix: manual
fix_reason: "which value was meant is the author's"
fix_exception: value
stability: preview
ported_from: [ruff/PLE1132]
since: 0.5.0
---

A call does not pass the same keyword argument twice.

**Why:** That is a SyntaxError (or a TypeError through `**`).

```snipe
match:
  kind: keyword_argument
  has: {field: name, pattern: $N}
  follows: {stopBy: end, kind: keyword_argument, has: {field: name, pattern: $N}}
message:
  what: "The call passes the keyword `$N` more than once"
  why: "Python rejects a repeated keyword argument with a SyntaxError, and a duplicate arriving through `**` raises a TypeError, so the call never runs"
  after_fix: "Which of the two values is meant is yours to decide; once only one `$N` is left the call is valid and uses that value"
```

## How to fix

1. Keep one of the two.

## Examples

### Python

#### Don't

```python
connect(host="a", port=1, host="b")
```

#### Do

```python
connect(host="b", port=1)
```
