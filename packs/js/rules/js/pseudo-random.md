---
id: js/pseudo-random
title: "Math.random() in security code"
languages: [javascript, jsx, typescript, tsx]
fix: manual
fix_reason: "whether the value needs to be unpredictable is the author's call"
fix_exception: security
stability: preview
ported_from: [eslint-plugin-sonarjs/pseudo-random]
since: 0.5.0
---

`Math.random()` is reviewed: it must not produce tokens, ids or keys.

**Why:** Its output can be predicted from earlier values, so a token made from it can be guessed.

```snipe

match:
  pattern: Math.random()
message:
  what: "This `Math.random()` call is a predictable number source and may be feeding a token, id or key (line $$LINE)"
  why: "Its output can be reconstructed from earlier values, so a token, id or key made from it can be guessed by an attacker"
  after_fix: "`crypto.getRandomValues()` or `crypto.randomUUID()` give values that cannot be predicted, so the secret is safe to hand out; you decide whether this value is secret at all, and if not it can stay as it is"
```

## How to fix

1. Rewrite the code as the message says.

## Examples

### JavaScript

#### Don't

```js
const token = Math.random().toString(36);
```

#### Do

```js
const token = crypto.randomUUID();
```

### JSX

#### Don't

```jsx
const token = Math.random().toString(36);
```

#### Do

```jsx
const token = crypto.randomUUID();
```

### TypeScript

#### Don't

```ts
const token = Math.random().toString(36);
```

#### Do

```ts
const token = crypto.randomUUID();
```

### TSX

#### Don't

```tsx
const token = Math.random().toString(36);
```

#### Do

```tsx
const token = crypto.randomUUID();
```
