---
id: py/anomalous-unicode-escape-in-string
title: "A bytes literal has no `\\u`, `\\U` or `\\N` escape"
languages: [python]
fix: auto
fix_exception: value
stability: preview
ported_from: [pylint/anomalous-unicode-escape-in-string]
since: 0.5.0
---

In a bytes literal, `\u`, `\U` and `\N{…}` are not escapes: `b"\u0041"` is six bytes, a backslash and `u0041`, not `b"A"`. When the literal has no other escape, the fix makes it raw (`rb"\u0041"`), which keeps its bytes exactly and makes plain that the backslash is literal. With other escapes beside it the finding is `manual`: whether the author wanted the backslash, or a `str`, is theirs to say.

**Why:** The literal looks like it holds a character and holds the escape's spelling instead; Python warns about it and will refuse it.

```snipe
match:
  kind: string
  regex: '^[bB]["'']'
  has: {kind: string_content, regex: '(^|[^\\])(\\\\)*\\[uUN]'}
  any:
    - all:
        - not: {has: {kind: escape_sequence, regex: '^\\[^uUN]'}}
        - pattern: $RAW
    - has: {kind: escape_sequence, regex: '^\\[^uUN]'}
message:
  what: "The bytes literal `$$MATCH` holds a `\\u`, `\\U` or `\\N` that bytes do not treat as an escape"
  why: "In bytes, `b\"\\u0041\"` is six bytes (a backslash and `u0041`), not `A`; the literal looks like a character but holds the escape's spelling, and Python warns about it"
  after_fix: "A literal with no other escape becomes raw (`rb\"...\"`), keeping its bytes exactly and making the backslash plain; one with other escapes is left for you to decide between the backslash, a `str`, or the byte itself"
fix:
  - replace: { target: $RAW, with: "r$RAW" }
```

## How to fix

1. If the bytes are what you meant, make the literal raw or double the backslash.
2. If you meant the character, write a `str` and encode it, or write the byte itself (`b"\x41"`).

## Examples

### Python

#### Don't

```python
marker = b"\u00e9"
```

#### Do

```python
marker = rb"\u00e9"
```
