---
id: py/pointless-string-statement
title: "No string as a statement"
languages: [python]
fix: suggest
fix_reason: "the string is removed; turn it into a comment instead if it carried a note"
stability: preview
ported_from: [pylint/pointless-string-statement]
since: 0.5.0
---

A string literal that is not a docstring (not the first statement of a module, class or function, nor right after an assignment as an attribute docstring) is removed.

**Why:** It does nothing; a comment says it.

```snipe
match:
  kind: expression_statement
  has:
    kind: string
    nthChild: 1
    not: {regex: '^[rRuU]?[fF]'}
  not:
    has: {nthChild: 2}
  follows:
    kind: expression_statement
    all:
    - not:
        has: {kind: assignment}
    - not:
        has: {kind: string}
message:
  what: "A string literal stands alone as a statement and is not a docstring (line $$LINE)"
  why: "It is evaluated and thrown away, so it does nothing; the reader may take it for documentation or a note that is not actually attached to anything"
  after_fix: "The string is removed; if it carried a note, turn it into a comment instead, or the note is lost"
fix: [remove]
```

## Examples

### Python

#### Don't

```python
print(1)
"a note"
print(2)
```

#### Do

```python
print(1)
print(2)
```
