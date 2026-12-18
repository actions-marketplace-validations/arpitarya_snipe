---
id: js/no-double-comparison
title: "x > a || x === a is x >= a"
languages: [javascript, jsx, typescript, tsx]
fix: suggest
fix_reason: "`x >= y` and `x > y || x === y` differ when the operands have different types (`\"1\" >= 1` is true, the pair is false); the author confirms they match"
stability: preview
ported_from: [eslint-plugin-unicorn/no-double-comparison]
since: 0.5.0
---

A strict comparison and an equality test of the same two operands, joined by `||`, are written as one `>=` or `<=`.

**Why:** One operator says the same with half the reading.

```snipe

match:
  kind: binary_expression
  any:
    - pattern: $X > $Y || $X === $Y
    - pattern: $X < $Y || $X === $Y
    - pattern: $X === $Y || $X > $Y
    - pattern: $X === $Y || $X < $Y
  has: { kind: binary_expression, has: { field: operator, regex: '^[<>]$', pattern: $$OP } }
message:
  what: "`$$MATCH` tests the same two operands twice and can be one `>=` or `<=`"
  why: "A strict comparison joined by `||` to an equality test of the same operands says what a single operator says, and the reader has to check that both halves really use the same operands"
  after_fix: "One `>=` or `<=` replaces the pair; the result is the same for operands of one type, but it can differ when their types differ (`\"1\" >= 1` is true while the pair is false), so confirm that"
fix: "$X $OP= $Y"
```

## How to fix

1. Write `x >= y` or `x <= y`.

## Examples

### JavaScript

#### Don't

```js
if (n > limit || n === limit) {
  stop();
}
```

#### Do

```js
if (n >= limit) {
  stop();
}
```

### JSX

#### Don't

```jsx
if (n > limit || n === limit) {
  stop();
}
```

#### Do

```jsx
if (n >= limit) {
  stop();
}
```

### TypeScript

#### Don't

```ts
if (n > limit || n === limit) {
  stop();
}
```

#### Do

```ts
if (n >= limit) {
  stop();
}
```

### TSX

#### Don't

```tsx
if (n > limit || n === limit) {
  stop();
}
```

#### Do

```tsx
if (n >= limit) {
  stop();
}
```
