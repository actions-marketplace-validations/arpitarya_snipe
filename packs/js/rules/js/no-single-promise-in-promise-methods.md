---
id: js/no-single-promise-in-promise-methods
title: "No Promise.all([single])"
languages: [javascript, jsx, typescript, tsx]
fix: manual
fix_reason: "the destructuring around the call changes too"
fix_exception: value
stability: preview
ported_from: [eslint-plugin-unicorn/no-single-promise-in-promise-methods]
since: 0.5.0
---

`Promise.all`, `Promise.any` and `Promise.race` are not given an array of one element.

**Why:** The wrapper only adds an array around one value.

```snipe
match:
  kind: call_expression
  has:
    field: function
    regex: ^Promise\.(all|any|race)$
    pattern: $PM
  all:
  - has:
      field: arguments
      has:
        kind: array
        not:
          has:
            nthChild: 2
        has:
          nthChild: 1
          not:
            kind: spread_element
message:
  what: "`$PM` is given an array holding a single promise"
  why: "With one element the wrapper only adds an array around one value, so the code carries extra syntax and a one-item result array for no gain"
  after_fix: "Await the single promise directly; the result is then the value itself, not a one-element array, so destructuring such as `const [user] = ...` must change too"
```

## How to fix

1. Rewrite the code as the message says.

## Examples

### JavaScript

#### Don't

```js
const [user] = await Promise.all([load()]);
```

#### Do

```js
const user = await load();
```

### JSX

#### Don't

```jsx
const [user] = await Promise.all([load()]);
```

#### Do

```jsx
const user = await load();
```

### TypeScript

#### Don't

```ts
const [user] = await Promise.all([load()]);
```

#### Do

```ts
const user = await load();
```

### TSX

#### Don't

```tsx
const [user] = await Promise.all([load()]);
```

#### Do

```tsx
const user = await load();
```
