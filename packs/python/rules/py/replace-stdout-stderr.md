---
id: py/replace-stdout-stderr
title: "capture_output=True, not stdout=PIPE, stderr=PIPE"
languages: [python]
fix: suggest
fix_reason: "the same pipes; the keywords move"
stability: preview
ported_from: [ruff/UP022]
since: 0.5.0
---

`subprocess.run(..., stdout=PIPE, stderr=PIPE)` is written `subprocess.run(..., capture_output=True)`.

**Why:** `capture_output` says it directly.

```snipe
match:
  pattern: subprocess.run($C, stdout=subprocess.PIPE, stderr=subprocess.PIPE)
message:
  what: "`subprocess.run($C, ...)` sets `stdout` and `stderr` to `PIPE` by hand"
  why: "Two keywords spell out what `capture_output=True` already says, so the call is longer and the intent is less clear"
  after_fix: "`capture_output=True` replaces the two keywords and both streams are still piped; only code that relied on the `PIPE` constants being passed explicitly needs a look"
fix: "subprocess.run($C, capture_output=True)"
```

## Examples

### Python

#### Don't

```python
out = subprocess.run(cmd, stdout=subprocess.PIPE, stderr=subprocess.PIPE)
```

#### Do

```python
out = subprocess.run(cmd, capture_output=True)
```
