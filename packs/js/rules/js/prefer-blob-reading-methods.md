---
id: js/prefer-blob-reading-methods
title: "blob.text() rather than FileReader"
languages: [javascript, jsx, typescript, tsx]
fix: manual
fix_reason: "the event handlers become an `await`"
fix_exception: restructure
stability: preview
ported_from: [eslint-plugin-unicorn/prefer-blob-reading-methods]
since: 0.5.0
---

`FileReader#readAsText` and `#readAsArrayBuffer` are not used.

**Why:** The `Blob` methods return a promise directly, without the event dance.

```snipe

match:
  kind: call_expression
  has: { field: function, kind: member_expression, has: { field: property, regex: '^(readAsText|readAsArrayBuffer)$', pattern: $M } }
message:
  what: "`$M` reads a `Blob` through the event-based `FileReader`"
  why: "`FileReader` delivers its result later through `load` and `error` handlers, so the reading code is split from the code that uses the result and a failure needs its own handler"
  after_fix: "`await blob.text()` or `await blob.arrayBuffer()` returns the content directly and rejects on failure; the handlers fold into the code after the `await`, the caller must be async, and `text()` always decodes as UTF-8 where `readAsText` accepted an encoding"
```

## How to fix

1. Rewrite the code as the message says.

## Examples

### JavaScript

#### Don't

```js
reader.readAsText(file);
```

#### Do

```js
const text = await file.text();
```

### JSX

#### Don't

```jsx
reader.readAsText(file);
```

#### Do

```jsx
const text = await file.text();
```

### TypeScript

#### Don't

```ts
reader.readAsText(file);
```

#### Do

```ts
const text = await file.text();
```

### TSX

#### Don't

```tsx
reader.readAsText(file);
```

#### Do

```tsx
const text = await file.text();
```
