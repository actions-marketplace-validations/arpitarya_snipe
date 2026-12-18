---
id: py/utf8-encoding-declaration
title: "No coding: utf-8 comment"
languages: [python]
fix: auto
stability: preview
ported_from: [ruff/UP009]
since: 0.5.0
---

A `# -*- coding: utf-8 -*-` declaration on one of the first two lines is removed.

**Why:** UTF-8 is Python 3's default source encoding.

```snipe
match:
  kind: comment
  regex: '^#.*coding[:=]\s*(utf-?8|UTF-?8)\b'
  inside: {kind: module}
  not: {follows: {stopBy: end, not: {kind: comment}}}
message:
  what: "`$$MATCH` declares UTF-8, which is already the source encoding"
  why: "Python 3 reads source files as UTF-8 by default, so the declaration is a Python 2 leftover that says nothing new"
  after_fix: "The comment line is removed; the file is still read as UTF-8, so behaviour does not change"
fix: [remove]
```

## Examples

### Python

#### Don't

```python
# -*- coding: utf-8 -*-
import os
```

#### Do

```python
import os
```
