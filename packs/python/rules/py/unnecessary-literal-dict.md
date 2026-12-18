---
id: py/unnecessary-literal-dict
title: "A dict literal, not dict([(k, v)])"
languages: [python]
fix: auto
fix_reason: "auto for one pair; longer lists are reported without a fix"
stability: preview
ported_from: [ruff/C406]
since: 0.5.0
---

`dict([(k, v)])` is written `{k: v}`.

**Why:** The literal builds the dict directly.

```snipe
match:
  any:
    - pattern: dict([($K, $V)])
    - pattern: dict((($K, $V),))
message:
  what: "`dict()` is given a list or tuple holding the single pair `($K, $V)`"
  why: "A sequence with one tuple is built just so `dict` can unpack it; the dict literal says the same directly"
  after_fix: "It becomes `{$K: $V}`, the same one-item dict, built without the temporary sequence"
fix: "{$K: $V}"
```

## Examples

### Python

#### Don't

```python
cfg = dict([("debug", True)])
```

#### Do

```python
cfg = {"debug": True}
```
