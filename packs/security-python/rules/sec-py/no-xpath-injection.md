---
id: sec-py/no-xpath-injection
title: 'XPath expressions are not built from strings'
languages: [python]
fix: manual
fix_reason: "the expression has to be rewritten around `$name` variables, and which parts are values is the author's call"
fix_exception: security
stability: preview
security: { cwe: [643], owasp: ["A05:2025"], severity: high }
since: 0.2.0
---

An XPath expression is not made with an f-string, `%`, `+` or `.format`; values go in as XPath variables.

**Why:** A quote in the value ends the string in the expression and the rest of the value is read as XPath (CWE-643).

```snipe
match:
  kind: call
  all:
    - { has: { field: function, regex: '\.(xpath|findall|find|findtext|iterfind)$', pattern: $FN } }
    - has:
        field: arguments
        has:
          nthChild: 1
          any:
            - { kind: string, has: { kind: interpolation } }
            - { kind: binary_operator, has: { field: operator, regex: '^(%|\+)$' } }
            - { kind: call, has: { field: function, regex: '\.format$' } }
          regex: '(//|/|\[@)'
message:
  what: "`$FN` is given an XPath expression built from a string"
  why: "A quote in the value ends the string in the expression and the rest of the value is read as XPath, so a login or lookup can be made to match anything (CWE-643)"
  after_fix: "Rewrite the expression with `$name` variables and pass the values separately; you decide which parts are values, and values with quotes then match literally"
```

## How to fix

1. Write the expression with variables: `tree.xpath("//user[@name=$name]", name=name)` (lxml).
2. ElementTree has no variables: select by a simple path and compare the attribute in Python.

## Examples

### Python

#### Don't

```py
nodes = tree.xpath(f"//user[@name='{name}']")
```

#### Do

```py
nodes = tree.xpath("//user[@name=$name]", name=name)
```
