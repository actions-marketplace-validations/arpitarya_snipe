---
id: py/assert-on-string-literal
title: "No assert on a string"
languages: [python]
fix: manual
fix_reason: "the condition that was meant is the author's"
fix_exception: value
stability: preview
ported_from: [ruff/PLW0129]
since: 0.5.0
---

An `assert` tests a condition, not a string literal.

**Why:** A non-empty string is always true and an empty one always false; the assert decides nothing.

```snipe
match:
  kind: assert_statement
  has: {kind: string, nthChild: 1}
message:
  what: "This `assert` tests a string literal, which is always the same truth value (line $$LINE)"
  why: "A non-empty string is always true and an empty one always false, so the assert never decides anything and hides the check the author meant"
  after_fix: "You write the real condition and pass the string as the message (`assert cond, \"...\"`); the assert then fails exactly when that condition does"
```

## How to fix

1. Write the condition, and pass the string as the message: `assert cond, "..."`.

## Examples

### Python

#### Don't

```python
assert "never empty"
```

#### Do

```python
assert items, "never empty"
```
