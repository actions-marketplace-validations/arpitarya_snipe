---
id: js/prefer-negative-index
title: "slice(-n) rather than slice(a.length - n)"
languages: [javascript, jsx, typescript, tsx]
fix: auto
stability: preview
ported_from: [eslint-plugin-unicorn/prefer-negative-index]
since: 0.5.0
---

`a.slice(a.length - n)` is written `a.slice(-n)`.

**Why:** Negative indexes count from the end already.

```snipe
match:
  pattern: "$A.slice($A.length - $N)"
message:
  what: "`$A.slice($A.length - $N)` counts from the start to reach the end of `$A`"
  why: "It repeats the array and the length arithmetic, while a negative index already counts from the end, so the two copies of `$A` can drift apart or be misread"
  after_fix: "`$A.slice(-$N)` returns the same tail for any positive `$N`; if `$N` is `0` it returns the whole array instead of an empty one"
fix: "$A.slice(-$N)"
```

## Examples

### JavaScript

#### Don't

```js
const tail = list.slice(list.length - 2);
```

#### Do

```js
const tail = list.slice(-2);
```

### JSX

#### Don't

```jsx
const tail = list.slice(list.length - 2);
```

#### Do

```jsx
const tail = list.slice(-2);
```

### TypeScript

#### Don't

```ts
const tail = list.slice(list.length - 2);
```

#### Do

```ts
const tail = list.slice(-2);
```

### TSX

#### Don't

```tsx
const tail = list.slice(list.length - 2);
```

#### Do

```tsx
const tail = list.slice(-2);
```
