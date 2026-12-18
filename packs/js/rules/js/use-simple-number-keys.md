---
id: js/use-simple-number-keys
title: "Plain decimal numbers as object keys"
languages: [javascript, jsx, typescript, tsx]
fix: auto
stability: preview
ported_from: [biome/complexity/useSimpleNumberKeys]
since: 0.5.0
---

A numeric object key is written as a plain decimal: not hexadecimal, octal, binary, with an exponent, with separators or with a leading or trailing dot.

**Why:** The key becomes the decimal string anyway (`0x1` is the key `"1"`); writing it another way hides which key it is.

```snipe
match:
  kind: number
  regex: '^(0[xXoObB]|.*[eE_]|\.|.*\.$|0[0-9])'
  inside:
    kind: pair
    field: key
message:
  what: "The object key `$$MATCH` is not written as a plain decimal"
  why: "The key becomes its decimal string anyway (`0x1` is the key `\"1\"`), so another spelling hides which key it really is"
  after_fix: "The key is rewritten as its decimal value (`0x10` becomes `16`); it is the same key, so behaviour is unchanged"
fix: "$$MATCH|number(decimal)"
```

## How to fix

1. Write the key's decimal value (`0x10` → `16`, `1e2` → `100`).

## Examples

### JavaScript

#### Don't

```js
const codes = { 0x10: 'a' };
```

#### Do

```js
const codes = { 16: 'a' };
```

### JSX

#### Don't

```jsx
const codes = { 0x10: 'a' };
```

#### Do

```jsx
const codes = { 16: 'a' };
```

### TypeScript

#### Don't

```ts
const codes = { 0x10: 'a' };
```

#### Do

```ts
const codes = { 16: 'a' };
```

### TSX

#### Don't

```tsx
const codes = { 0x10: 'a' };
```

#### Do

```tsx
const codes = { 16: 'a' };
```

## Differences from the source

The source's fix computes the decimal value; this rule reports the key and leaves the rewrite to the author.
