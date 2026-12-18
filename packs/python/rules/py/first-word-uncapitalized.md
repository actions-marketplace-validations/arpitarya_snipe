---
id: py/first-word-uncapitalized
title: "A docstring's first word is capitalised"
languages: [python]
fix: auto
stability: preview
ported_from: [ruff/D403]
since: 0.5.0
---

A docstring that starts with a word of lowercase letters starts it with a capital: `"""Return the user."""`. A word with other characters in it (`iOS`, `foo_bar`, `x2`) is left alone.

**Why:** The summary is a sentence.

```snipe
utils:
  docstring:
    kind: string
    inside:
      kind: expression_statement
      nthChild: 1
      any:
        - inside: {kind: block, inside: {kind: function_definition}}
        - inside: {kind: block, inside: {kind: class_definition}}
        - inside: {kind: module}
match:
  kind: string_content
  pattern: $C
  regex: '^[a-z]+([\s.,:;!?]|$)'
  inside: {matches: docstring}
message:
  what: "This docstring starts with a lowercase word (line $$LINE)"
  why: "The summary is a sentence, and a lowercase start reads as unfinished and differs from the other docstrings in the file"
  after_fix: "The first letter is capitalised; only the docstring text changes, but `__doc__` and `help()` show the capital"
fix: "$C|upper-first"
```

## Examples

### Python

#### Don't

```python
def get(user_id):
    """return the user with this id."""
```

#### Do

```python
def get(user_id):
    """Return the user with this id."""
```
