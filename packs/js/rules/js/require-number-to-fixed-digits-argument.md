---
id: js/require-number-to-fixed-digits-argument
title: "toFixed() names its digits"
languages: [javascript, jsx, typescript, tsx]
fix: auto
stability: preview
ported_from: [eslint-plugin-unicorn/require-number-to-fixed-digits-argument]
since: 0.5.0
---

`.toFixed()` is called with its digits argument.

**Why:** The default 0 reads as a forgotten argument.

```snipe
match:
  pattern: "$N.toFixed()"
message:
  what: "`$N.toFixed()` is called without a digits argument"
  why: "The default of 0 digits rounds to a whole number, and with no argument it reads as a forgotten one, so a reader cannot tell whether 0 digits was meant"
  after_fix: "`$N.toFixed(0)` states the 0 digits already used; the output is identical"
fix: "$N.toFixed(0)"
```

## Examples

### JavaScript

#### Don't

```js
const s = price.toFixed();
```

#### Do

```js
const s = price.toFixed(0);
```

### JSX

#### Don't

```jsx
const s = price.toFixed();
```

#### Do

```jsx
const s = price.toFixed(0);
```

### TypeScript

#### Don't

```ts
const s = price.toFixed();
```

#### Do

```ts
const s = price.toFixed(0);
```

### TSX

#### Don't

```tsx
const s = price.toFixed();
```

#### Do

```tsx
const s = price.toFixed(0);
```
