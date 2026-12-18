---
id: js/prefer-math-min-max
title: "Math.min rather than a ternary"
languages: [javascript, jsx, typescript, tsx]
fix: suggest
fix_reason: "`Math.min` turns `NaN` and non-numbers into `NaN`, the ternary does not"
stability: preview
ported_from: [eslint-plugin-unicorn/prefer-math-min-max]
since: 0.5.0
---

A ternary that picks the smaller (or larger) of two values is written `Math.min`/`Math.max`. This port covers `a > b ? b : a`.

**Why:** The function names the choice.

```snipe
match:
  pattern: "$A > $B ? $B : $A"
message:
  what: "`$A > $B ? $B : $A` is a hand-written minimum"
  why: "The ternary repeats both operands, so the reader has to work out that it picks the smaller one"
  after_fix: "`Math.min($A, $B)` returns the same for numbers; it converts both arguments to numbers and gives `NaN` if either is not a number, where the ternary returned one of the operands unchanged"
fix: "Math.min($A, $B)"
```

## Examples

### JavaScript

#### Don't

```js
const lo = a > b ? b : a;
```

#### Do

```js
const lo = Math.min(a, b);
```

### JSX

#### Don't

```jsx
const lo = a > b ? b : a;
```

#### Do

```jsx
const lo = Math.min(a, b);
```

### TypeScript

#### Don't

```ts
const lo = a > b ? b : a;
```

#### Do

```ts
const lo = Math.min(a, b);
```

### TSX

#### Don't

```tsx
const lo = a > b ? b : a;
```

#### Do

```tsx
const lo = Math.min(a, b);
```
