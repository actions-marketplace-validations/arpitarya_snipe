---
id: py/in-dict-keys
title: "k in d, not k in d.keys()"
languages: [python]
fix: suggest
fix_reason: "the same for a dict; a non-dict whose `keys()` differs from its `in` would change"
stability: preview
ported_from: [ruff/SIM118, pylint/consider-iterating-dictionary]
since: 0.5.0
---

Membership in a dict is tested with `k in d`, not `k in d.keys()`.

**Why:** `in` on the dict is the same test without building a view.

```snipe
match:
  kind: comparison_operator
  all:
  - any:
    - {pattern: $K in $D.keys()}
    - {pattern: $K not in $D.keys()}
  - has: {kind: call, pattern: $CALL, regex: \.keys\(\)$}
  - has: {kind: call, pattern: $D.keys()}
message:
  what: "`$D.keys()` is called only to test whether `$K` is a key"
  why: "`in` on the dict itself performs the same membership test; asking for `keys()` first builds a view object for nothing and makes the line longer to read"
  after_fix: "`in $D` replaces `in $D.keys()`; for a dict the result is identical, but an object whose `keys()` differs from its own `in` would answer differently, so check the type"
fix:
- replace: {target: $CALL, with: $D}
```

## Examples

### Python

#### Don't

```python
if "a" in opts.keys():
    pass
```

#### Do

```python
if "a" in opts:
    pass
```
