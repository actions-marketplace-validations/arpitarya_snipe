---
id: js/no-array-callback-reference
title: "Wrap function references passed to array methods"
languages: [javascript, jsx]
fix: suggest
fix_reason: "the wrapped function no longer receives the index and the array, which it may have used"
stability: preview
ported_from: [eslint-plugin-unicorn/no-array-callback-reference]
since: 0.5.0
---

A bare function name is not passed as the callback of an array method (built-in converters like `Boolean` are allowed).

**Why:** Array methods pass `(element, index, array)`; a function with optional parameters, like `parseInt`, silently takes the index too.

```snipe
match:
  kind: call_expression
  has:
    field: function
    kind: member_expression
    has:
      field: property
      regex: ^(every|filter|find|findLast|findIndex|findLastIndex|flatMap|forEach|map|reduce|reduceRight|some)$
  all:
  - has:
      field: arguments
      has:
        nthChild: 1
        kind: identifier
        pattern: $F
        not:
          regex: ^(Boolean|String|Number|BigInt|Array|Object|Symbol)$
message:
  what: "`$F` is passed by name as an array method's callback"
  why: "Array methods call the callback with `(element, index, array)`, so a function with optional parameters, like `parseInt`, silently takes the index as an argument and gives wrong results"
  after_fix: "`(x) => $F(x)` is passed instead, so `$F` receives only the element; if `$F` used the index or the array, it no longer gets them and that code needs a change"
fix:
- replace:
    target: $F
    with: (x) => $F(x)
```

## Examples

### JavaScript

#### Don't

```js
const n = inputs.map(parseInt);
```

#### Do

```js
const n = inputs.map((x) => parseInt(x));
```

### JSX

#### Don't

```jsx
const n = inputs.map(parseInt);
```

#### Do

```jsx
const n = inputs.map((x) => parseInt(x));
```
