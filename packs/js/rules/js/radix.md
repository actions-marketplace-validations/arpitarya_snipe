---
id: js/radix
title: "parseInt gets a radix"
languages: [javascript, jsx, typescript, tsx]
fix: suggest
fix_reason: "base 10 is the usual intent, but a string with a `0x` prefix parses differently with it"
stability: preview
ported_from: [eslint/radix]
since: 0.5.0
---

`parseInt` and `Number.parseInt` are called with their second argument, the radix.

**Why:** Without it the base is guessed from the string (`0x` means 16), which surprises.

```snipe
match:
  any:
    - pattern: parseInt($S)
    - pattern: Number.parseInt($S)
message:
  what: "`parseInt($S)` is called without a radix"
  why: "With no radix the base is guessed from the string, so a value starting with `0x` is read as base 16 and the same code gives different numbers for different input"
  after_fix: "`parseInt($S, 10)` always reads base 10, which is the usual intent; a string with a `0x` prefix, which was read as hexadecimal before, now stops at the `x` and gives 0"
fix: "parseInt($S, 10)"
```

## Examples

### JavaScript

#### Don't

```js
const n = parseInt(text);
```

#### Do

```js
const n = parseInt(text, 10);
```

### JSX

#### Don't

```jsx
const n = parseInt(text);
```

#### Do

```jsx
const n = parseInt(text, 10);
```

### TypeScript

#### Don't

```ts
const n = parseInt(text);
```

#### Do

```ts
const n = parseInt(text, 10);
```

### TSX

#### Don't

```tsx
const n = parseInt(text);
```

#### Do

```tsx
const n = parseInt(text, 10);
```
