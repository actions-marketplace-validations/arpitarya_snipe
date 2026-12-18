---
id: react/a11y-no-autofocus
title: "No autoFocus"
languages: [javascript, jsx, tsx]
fix: suggest
fix_reason: "removing autoFocus drops initial focus, so the reviewer confirms the element needs none or moves focus from the open handler"
stability: preview
ported_from: [eslint-plugin-jsx-a11y/no-autofocus]
since: 0.5.0
---

No element carries `autoFocus`.

**Why:** Moving focus on load skips content for screen-reader users and scrolls the page from under everyone else.

```snipe
match:
  kind: jsx_attribute
  regex: '^autoFocus\b'
  not: { regex: '^autoFocus=\{\s*false\s*\}$' }
message:
  what: "`$$MATCH` moves focus on page load"
  why: "Moving focus on load skips content for screen-reader users and scrolls the page from under everyone else"
  after_fix: "Removes `autoFocus`, so the element no longer takes focus on load; check the user still lands somewhere sensible, or focus a dialog's first field from its open handler"
fix: [remove]
```

## How to fix

1. Remove the attribute; focus a dialog's first field from its open handler instead.

## Examples

### JavaScript

#### Don't

```js
const q = <input autoFocus />;
```

#### Fixed

```js
const q = <input  />;
```

#### Do

```js
const q = <input />;
```

### JSX

#### Don't

```jsx
const q = <input autoFocus />;
```

#### Fixed

```jsx
const q = <input  />;
```

#### Do

```jsx
const q = <input />;
```

### TSX

#### Don't

```tsx
const q = <input autoFocus />;
```

#### Fixed

```tsx
const q = <input  />;
```

#### Do

```tsx
const q = <input />;
```
