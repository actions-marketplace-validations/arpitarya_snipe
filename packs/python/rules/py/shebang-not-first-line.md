---
id: py/shebang-not-first-line
title: "The shebang is the first line"
languages: [python]
fix: auto
fix_reason: "a shebang not on line 1 is a plain comment; moving it is safe"
stability: preview
ported_from: [ruff/EXE005]
since: 0.5.0
---

A `#!` comment appears only on the first line.

**Why:** On any other line the kernel ignores it, so the script is not run the way it says.

```snipe
match:
  kind: comment
  regex: '^#!'
  inside: {kind: module}
  follows: {stopBy: end, regex: '.'}
message:
  what: "The shebang `$$MATCH` is not on the first line of the file"
  why: "Only a `#!` on line 1 is read by the kernel; anywhere else it is an ordinary comment, so the script is not started with the interpreter it names"
  after_fix: "The line moves to the top of the file; running the script directly then uses the named interpreter, and nothing in the Python code changes"
fix:
  - move-to: start-of-file
```

## Examples

### Python

#### Don't

```python
# helper
#!/usr/bin/env python3
print(1)
```

#### Do

```python
#!/usr/bin/env python3
# helper
print(1)
```
