---
id: js/no-octal
title: "No legacy octal literals"
languages: [javascript, jsx, typescript, tsx]
fix: manual
fix_reason: "whether octal or decimal was meant needs the author"
fix_exception: value
stability: preview
ported_from: [eslint/no-octal]
since: 0.1.0
---

Number literals don't start with `0` followed by a digit.

**Why:** `071` is octal (57) in sloppy code and an error in strict code; `0o71` says what it means.

```snipe
match:
  kind: number
  regex: ^0[0-9]
message:
  what: "`$$MATCH` is a legacy octal literal that reads as decimal"
  why: "`071` is octal (57) in sloppy code and a SyntaxError in strict code, so the same digits mean a different number, or fail, depending on the mode"
  after_fix: "Write `0o` plus the digits if octal was meant (the value stays the same), or drop the leading zero if decimal was meant (the value changes, `071` becomes 71); you decide which"
```

## How to fix

1. For an octal number, write `0o` and the digits.
2. For a decimal number, drop the leading zero.

## Examples

### JavaScript

#### Don't

```js
const mode = 0755;
```

#### Do

```js
const mode = 0o755;
```

### JSX

#### Don't

```jsx
const mode = 0755;
```

#### Do

```jsx
const mode = 0o755;
```

### TypeScript

#### Don't

```ts
const mode = 0755;
```

#### Do

```ts
const mode = 0o755;
```

### TSX

#### Don't

```tsx
const mode = 0755;
```

#### Do

```tsx
const mode = 0o755;
```
