---
id: js/no-subtraction-comparison
title: "a > b rather than a - b > 0"
languages: [javascript, jsx, typescript, tsx]
fix: suggest
fix_reason: "for non-numbers the subtraction converts and the comparison does not"
stability: preview
ported_from: [eslint-plugin-unicorn/no-subtraction-comparison]
since: 0.5.0
---

`a - b > 0` is written `a > b`. This port covers `> 0`.

**Why:** The direct comparison says the same and avoids overflow and NaN surprises.

```snipe
match:
  pattern: "$A - $B > 0"
message:
  what: "`$A - $B > 0` is a roundabout `$A > $B`"
  why: "The subtraction can overflow or produce `NaN` (for example `Infinity - Infinity`), so the test can be false where the direct comparison is true, and it hides what is being compared"
  after_fix: "`$A > $B` says the same for numbers; for non-numbers the subtraction converts them to numbers while the comparison may compare strings, so the result can differ"
fix: "$A > $B"
```

## Examples

### JavaScript

#### Don't

```js
if (a - b > 0) {
  swap();
}
```

#### Do

```js
if (a > b) {
  swap();
}
```

### JSX

#### Don't

```jsx
if (a - b > 0) {
  swap();
}
```

#### Do

```jsx
if (a > b) {
  swap();
}
```

### TypeScript

#### Don't

```ts
if (a - b > 0) {
  swap();
}
```

#### Do

```ts
if (a > b) {
  swap();
}
```

### TSX

#### Don't

```tsx
if (a - b > 0) {
  swap();
}
```

#### Do

```tsx
if (a > b) {
  swap();
}
```
