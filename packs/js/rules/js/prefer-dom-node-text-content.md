---
id: js/prefer-dom-node-text-content
title: "textContent rather than innerText"
languages: [javascript, jsx, typescript, tsx]
fix: suggest
fix_reason: "`innerText` drops hidden text and applies CSS whitespace rules; `textContent` does not"
stability: preview
ported_from: [eslint-plugin-unicorn/prefer-dom-node-text-content]
since: 0.5.0
---

`innerText` is written `textContent`.

**Why:** `innerText` depends on CSS and forces layout; `textContent` reads the text directly.

```snipe
match:
  pattern: "$E.innerText"
message:
  what: "`$E.innerText` reads text through CSS-aware layout"
  why: "`innerText` depends on CSS, so it skips hidden elements, and it forces a layout reflow on every read, which is slower and can return different text from what the DOM holds"
  after_fix: "`$E.textContent` returns the raw DOM text, including hidden text and without CSS whitespace rules, so the string may differ from what the user sees; check any code that relies on the rendered text"
fix: "$E.textContent"
```

## Examples

### JavaScript

#### Don't

```js
const label = el.innerText;
```

#### Do

```js
const label = el.textContent;
```

### JSX

#### Don't

```jsx
const label = el.innerText;
```

#### Do

```jsx
const label = el.textContent;
```

### TypeScript

#### Don't

```ts
const label = el.innerText;
```

#### Do

```ts
const label = el.textContent;
```

### TSX

#### Don't

```tsx
const label = el.innerText;
```

#### Do

```tsx
const label = el.textContent;
```
