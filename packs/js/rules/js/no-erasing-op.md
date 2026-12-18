---
id: js/no-erasing-op
title: "Multiplying by zero erases the value"
languages: [javascript, jsx, typescript, tsx]
fix: suggest
fix_reason: "`0` is the result for finite numbers only: `NaN * 0` is `NaN`, a BigInt needs `0n`, and the other operand's side effects go"
stability: preview
ported_from: [oxlint/erasing-op]
since: 0.5.0
---

Code writes `0`, not an operation that always yields zero: `x * 0`, `0 * x`, `x & 0`, `0 & x` and `0 / x`.

**Why:** The other operand is computed and thrown away; usually the `0` is a typo or a leftover from debugging.

```snipe
match:
  any:
    - pattern: $X * 0
    - pattern: 0 * $X
    - pattern: $X & 0
    - pattern: 0 & $X
    - pattern: 0 / $X
message:
  what: "`$$MATCH` always gives zero"
  why: "Multiplying by zero, `& 0` and `0 /` throw away the other operand after computing it, so the value is a constant; the `0` is usually a typo or leftover from debugging"
  after_fix: "`0` replaces the expression; this is the same number for finite values, but `NaN * 0` was `NaN`, a BigInt needs `0n`, and the side effects of the other operand are dropped"
fix: "0"
```

## Examples

### JavaScript

#### Don't

```js
const offset = page * 0;
```

#### Do

```js
const offset = 0;
```

### JSX

#### Don't

```jsx
const offset = page * 0;
```

#### Do

```jsx
const offset = 0;
```

### TypeScript

#### Don't

```ts
const offset = page * 0;
```

#### Do

```ts
const offset = 0;
```

### TSX

#### Don't

```tsx
const offset = page * 0;
```

#### Do

```tsx
const offset = 0;
```
