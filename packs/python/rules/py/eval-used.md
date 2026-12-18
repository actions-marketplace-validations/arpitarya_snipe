---
id: py/eval-used
title: "No eval()"
languages: [python]
fix: manual
fix_reason: "a mechanical replacement could keep the injection; what the string should be allowed to contain is the author's"
fix_exception: security
stability: preview
ported_from: [pylint/eval-used]
since: 0.5.0
---

The builtin `eval()` is not called.

**Why:** `eval` runs any expression it is given; with input from outside, that is code injection.

```snipe
match:
  kind: call
  has: {field: function, kind: identifier, regex: '^eval$', pattern: $F}
where:
  $F: builtin
message:
  what: "`$F` evaluates a string as Python code"
  why: "`eval` runs any expression it is given with the caller's scope and privileges, so input from outside becomes code injection"
  after_fix: "You choose a safe parser, such as `ast.literal_eval` for literals, `json.loads` for data or a dispatch table for names; the result accepts only the inputs you allow"
```

## How to fix

1. Parse the input instead: `ast.literal_eval` for literals, `json.loads` for data, a dispatch table for names.

## Examples

### Python

#### Don't

```python
value = eval(text)
```

#### Do

```python
value = ast.literal_eval(text)
```
