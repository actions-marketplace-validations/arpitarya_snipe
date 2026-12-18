---
id: js/no-unreadable-iife
title: "No arrow IIFE with a parenthesized body"
languages: [javascript, jsx, typescript, tsx]
fix: manual
fix_reason: "naming the function or the value is the author's choice"
fix_exception: restructure
stability: preview
ported_from: [eslint-plugin-unicorn/no-unreadable-iife]
since: 0.5.0
---

An arrow function that is called at once does not return a parenthesized expression: `(x => (x ? a : b))(value)` hides its argument behind two layers of parentheses.

**Why:** Reading it means pairing the parentheses before knowing what is called with what.

```snipe
match:
  kind: call_expression
  has:
    field: function
    kind: parenthesized_expression
    has: { kind: arrow_function, has: { field: body, kind: parenthesized_expression } }
message:
  what: "An arrow function with a parenthesized body is called at once, wrapped in parentheses (line $$LINE)"
  why: "The reader has to pair the parentheses around the function, the body and the call before knowing what is called with what, and the logic hides in one dense expression"
  after_fix: "You choose between a named function and a plain statement that computes the value; either reads in order, and the result of the code stays the same if you move it faithfully"
```

## How to fix

1. Assign the argument to a variable and write the expression on it, or give the function a name and call it.

## Examples

### JavaScript

#### Don't

```js
const name = ((user) => (user ? user.name : "guest"))(getUser());
```

#### Do

```js
const user = getUser();
const name = user ? user.name : "guest";
```


### JSX

#### Don't

```jsx
const name = ((user) => (user ? user.name : "guest"))(getUser());
```

#### Do

```jsx
const user = getUser();
const name = user ? user.name : "guest";
```


### TypeScript

#### Don't

```ts
const name = ((user) => (user ? user.name : "guest"))(getUser());
```

#### Do

```ts
const user = getUser();
const name = user ? user.name : "guest";
```


### TSX

#### Don't

```tsx
const name = ((user) => (user ? user.name : "guest"))(getUser());
```

#### Do

```tsx
const user = getUser();
const name = user ? user.name : "guest";
```
