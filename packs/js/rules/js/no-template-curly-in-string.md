---
id: js/no-template-curly-in-string
title: "No template placeholder in a plain string"
languages: [javascript, jsx, typescript, tsx]
fix: suggest
fix_reason: "switching to backticks is right only if interpolation was meant, which the reviewer confirms; a string holding a backtick or an escape carries no edit"
stability: preview
ported_from: [eslint/no-template-curly-in-string]
since: 0.5.0
---

A plain string does not contain `${…}`.

**Why:** It is almost always a template literal written with the wrong quotes, so the placeholder is printed as is.

```snipe
match:
  kind: string
  regex: '\$\{[^}]*\}'
  any:
    - pattern: $M
      has: { kind: string_fragment, regex: '^[^`\\]*$', pattern: $F }
      not: { has: { kind: escape_sequence } }
    - kind: string
message:
  what: "`$$MATCH` is a plain string that holds `${...}`"
  why: "Only a backtick template interpolates, so the placeholder text is printed as written instead of being replaced by its value"
  after_fix: "Changes the quotes to backticks so `${...}` is interpolated; right only if interpolation was meant, otherwise the string now prints a value where literal text was wanted; a string with a backtick or an escape carries no edit"
fix:
  - replace: { target: $M, with: "`$F`" }
```

## How to fix

1. Use backticks if the value should be interpolated.

## Examples

### JavaScript

#### Don't

```js
const msg = 'Hello ${name}';
```

#### Do

```js
const msg = `Hello ${name}`;
```

### JSX

#### Don't

```jsx
const msg = 'Hello ${name}';
```

#### Do

```jsx
const msg = `Hello ${name}`;
```

### TypeScript

#### Don't

```ts
const msg = 'Hello ${name}';
```

#### Do

```ts
const msg = `Hello ${name}`;
```

### TSX

#### Don't

```tsx
const msg = 'Hello ${name}';
```

#### Do

```tsx
const msg = `Hello ${name}`;
```
