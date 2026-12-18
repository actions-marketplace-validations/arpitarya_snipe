---
id: react/no-unescaped-entities
title: "No unescaped >, \", ' or } in JSX text"
languages: [javascript, jsx, tsx]
fix: auto
stability: preview
ported_from: [eslint-plugin-react/no-unescaped-entities]
since: 0.1.0
---

JSX text doesn't contain `>`, `"`, `'` or `}` unescaped.

**Why:** These characters are easy to misread as markup or code, and a stray `}` is usually a typo.

```snipe
match:
  kind: jsx_text
  regex: '[>"''}]'
message:
  what: "This JSX text contains an unescaped `>`, `\"`, `'` or `}` (line $$LINE)"
  why: "These characters are easy to misread as markup or code, and a stray `}` is usually a typo for an expression that was never closed"
  after_fix: "Each such character becomes an HTML entity (`&gt;`, `&quot;`, `&apos;`, `&#125;`); the page shows the same text, and only the source changes"
fix:
  - edit-text: { pattern: '>', replace: '&gt;' }
  - edit-text: { pattern: '"', replace: '&quot;' }
  - edit-text: { pattern: "'", replace: '&apos;' }
  - edit-text: { pattern: '\}', replace: '&#125;' }
```

## How to fix

1. Use an HTML entity (`&apos;`, `&quot;`, `&gt;`) or a string expression (`{"'"}`).

## Examples

### JavaScript

#### Don't

```js
const a = <p>Don't stop</p>;
```

#### Do

```js
const a = <p>Don&apos;t stop</p>;
```

### JSX

#### Don't

```jsx
const a = <p>Don't stop</p>;
```

#### Do

```jsx
const a = <p>Don&apos;t stop</p>;
```

### TSX

#### Don't

```tsx
const a = <p>Don't stop</p>;
```

#### Do

```tsx
const a = <p>Don&apos;t stop</p>;
```
