---
id: py/replace-universal-newlines
title: "text=, not universal_newlines="
languages: [python]
fix: auto
stability: preview
ported_from: [ruff/UP021]
since: 0.5.0
---

`subprocess` calls pass `text=True`, not `universal_newlines=True`.

**Why:** `text` is the current name for the same option.

```snipe
match:
  kind: keyword_argument
  all:
  - has: {field: name, regex: ^universal_newlines$}
  - has: {field: value, pattern: $V}
  - inside:
      kind: argument_list
      inside:
        kind: call
        has: {field: function, regex: ^subprocess\.(run|Popen|call|check_call|check_output)$}
message:
  what: "`universal_newlines=$V` is the legacy name of the `text` option of `subprocess`"
  why: "`text` was added in Python 3.7 as the clearer name for the same option; `universal_newlines` says nothing about decoding the output to `str`"
  after_fix: "The keyword is renamed to `text=$V`; the option does the same thing, so behaviour does not change"
fix: text=$V
```

## Examples

### Python

#### Don't

```python
out = subprocess.run(cmd, universal_newlines=True)
```

#### Do

```python
out = subprocess.run(cmd, text=True)
```
