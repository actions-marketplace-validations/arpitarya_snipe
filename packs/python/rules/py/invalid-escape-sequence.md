---
id: py/invalid-escape-sequence
title: "No invalid escapes in strings"
languages: [python]
fix: auto
stability: preview
ported_from: [ruff/W605, pylint/anomalous-backslash-in-string]
since: 0.5.0
---

A non-raw string with an invalid escape such as `\d` is made raw when it has no valid escapes.

**Why:** Invalid escapes are a SyntaxWarning since Python 3.12 and will become an error.

```snipe
match:
  kind: string
  regex: ^["']
  all:
  - has: {kind: string_content, regex: '\\[^\n\\''"abfnrtvx0-7NuU]'}
  - not:
      has: {kind: escape_sequence}
  - not:
      has: {kind: interpolation}
message:
  what: "This non-raw string contains an invalid escape such as `\\d` (line $$LINE)"
  why: "Python reads an unknown escape as a literal backslash but warns about it: a SyntaxWarning since 3.12, and it is slated to become a `SyntaxError`, so the file will stop loading"
  after_fix: "The string gets an `r` prefix so every backslash is kept as written; the value is unchanged because the string had no valid escapes"
fix: r$$MATCH
```

## Examples

### Python

#### Don't

```python
pat = "\d+"
```

#### Do

```python
pat = r"\d+"
```
