---
id: py/lru-cache-without-parameters
title: "@lru_cache, not @lru_cache()"
languages: [python]
fix: auto
fix_target: { python: "3.8" }
stability: preview
ported_from: [ruff/UP011]
since: 0.5.0
---

`@functools.lru_cache()` with no arguments is written `@functools.lru_cache`.

**Why:** Since Python 3.8 the decorator takes the function directly.

```snipe
match:
  kind: call
  all:
  - has: {field: function, regex: '^(functools\.)?lru_cache$', pattern: $F}
  - has: {field: arguments, regex: ^\(\s*\)$}
  - inside: {kind: decorator}
message:
  what: "`@$F()` is called with empty parentheses"
  why: "Since Python 3.8 the decorator takes the function directly, so the empty call is an extra step that older code needed and that hides the plain form"
  after_fix: "`@$F` without parentheses caches the same function the same way; behaviour does not change"
fix: $F
```

## Examples

### Python

#### Don't

```python
@functools.lru_cache()
def f():
    pass
```

#### Do

```python
@functools.lru_cache
def f():
    pass
```
