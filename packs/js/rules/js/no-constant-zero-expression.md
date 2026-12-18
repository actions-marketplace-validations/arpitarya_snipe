---
id: js/no-constant-zero-expression
title: "No multiply by zero"
languages: [javascript, jsx, typescript, tsx]
fix: manual
fix_reason: "whether 0 or another factor was meant is the author's call"
fix_exception: value
stability: preview
ported_from: [eslint-plugin-unicorn/no-constant-zero-expression]
since: 0.5.0
---

A value is not multiplied by the literal `0`.

**Why:** The result is always 0 (or `NaN`), so the expression is a leftover or a typo.

```snipe

match:
  kind: binary_expression
  any: [{ pattern: $X * 0 }, { pattern: 0 * $X }]
message:
  what: "`$$MATCH` multiplies by the literal `0`"
  why: "Anything multiplied by `0` is `0` (or `NaN` for `Infinity` and `NaN`), so the other operand never matters and the line is a leftover or a typo"
  after_fix: "You write the constant `0`, or the factor that was meant; the value is then either a plain `0` or what the author intended"
```

## How to fix

1. Write the constant, or the factor that was meant.

## Examples

### JavaScript

#### Don't

```js
const offset = width * 0;
```

#### Do

```js
const offset = 0;
```

### JSX

#### Don't

```jsx
const offset = width * 0;
```

#### Do

```jsx
const offset = 0;
```

### TypeScript

#### Don't

```ts
const offset = width * 0;
```

#### Do

```ts
const offset = 0;
```

### TSX

#### Don't

```tsx
const offset = width * 0;
```

#### Do

```tsx
const offset = 0;
```
