---
id: js/no-incorrect-template-string-interpolation
title: "No ${} in a plain string"
languages: [javascript, jsx, typescript, tsx]
fix: manual
fix_reason: "changing the quotes may need re-escaping the text"
fix_exception: value
stability: preview
ported_from: [eslint-plugin-unicorn/no-incorrect-template-string-interpolation]
since: 0.5.0
---

A single- or double-quoted string does not contain `${…}`.

**Why:** The text is printed literally; backticks were meant.

```snipe

match:
  kind: string
  regex: '\$\{[^}]+\}'
message:
  what: "The quoted string `$$MATCH` contains `${…}`"
  why: "Interpolation works only in a template literal, so this string prints the text `${…}` as it is instead of the value"
  after_fix: "Backticks replace the quotes and the value is inserted; if the text holds backticks or quotes you may need to re-escape them"
```

## How to fix

1. Rewrite the code as the message says.

## Examples

### JavaScript

#### Don't

```js
const msg = "Hello ${name}";
```

#### Do

```js
const msg = `Hello ${name}`;
```

### JSX

#### Don't

```jsx
const msg = "Hello ${name}";
```

#### Do

```jsx
const msg = `Hello ${name}`;
```

### TypeScript

#### Don't

```ts
const msg = "Hello ${name}";
```

#### Do

```ts
const msg = `Hello ${name}`;
```

### TSX

#### Don't

```tsx
const msg = "Hello ${name}";
```

#### Do

```tsx
const msg = `Hello ${name}`;
```
