---
id: js/arguments-usage
title: "Rest parameters rather than arguments"
languages: [javascript, jsx, typescript, tsx]
fix: manual
fix_reason: "the rest parameter needs a name and its uses change"
fix_exception: value
stability: preview
ported_from: [eslint-plugin-sonarjs/arguments-usage]
since: 0.5.0
---

`arguments` is not read inside a function.

**Why:** A rest parameter is a real array, is named, and works in arrow functions.

```snipe

match:
  kind: identifier
  regex: '^arguments$'
  inside: { stopBy: end, any: [{kind: function_declaration}, {kind: function_expression}, {kind: method_definition}] }
  not: { inside: { kind: member_expression, field: property } }
message:
  what: "`arguments` is read inside a function body (line $$LINE)"
  why: "`arguments` is an array-like object, not a real array, it is unnamed, and arrow functions do not have their own, so code using it is harder to read and breaks when moved into an arrow function"
  after_fix: "Adding a named rest parameter `...args` gives a real array under a name the reader can see; every use of `arguments` in the function must be switched to it by hand"
```

## How to fix

1. Add `...args` to the parameter list and use `args` instead of `arguments`.

## Examples

### JavaScript

#### Don't

```js
function sum() {
  return [].reduce.call(arguments, (a, b) => a + b, 0);
}
```

#### Do

```js
function sum(...nums) {
  return nums.reduce((a, b) => a + b, 0);
}
```

### JSX

#### Don't

```jsx
function sum() {
  return [].reduce.call(arguments, (a, b) => a + b, 0);
}
```

#### Do

```jsx
function sum(...nums) {
  return nums.reduce((a, b) => a + b, 0);
}
```

### TypeScript

#### Don't

```ts
function sum() {
  return [].reduce.call(arguments, (a, b) => a + b, 0);
}
```

#### Do

```ts
function sum(...nums) {
  return nums.reduce((a, b) => a + b, 0);
}
```

### TSX

#### Don't

```tsx
function sum() {
  return [].reduce.call(arguments, (a, b) => a + b, 0);
}
```

#### Do

```tsx
function sum(...nums) {
  return nums.reduce((a, b) => a + b, 0);
}
```
