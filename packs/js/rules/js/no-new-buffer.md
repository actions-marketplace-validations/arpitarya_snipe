---
id: js/no-new-buffer
title: "Buffer.from rather than new Buffer"
languages: [javascript, jsx, typescript, tsx]
fix: auto
stability: preview
ported_from: [eslint-plugin-unicorn/no-new-buffer]
since: 0.5.0
---

`new Buffer(x)` is written `Buffer.from(x)` (or `Buffer.alloc(n)` for a size).

**Why:** `new Buffer` is deprecated: given a number it returns uninitialised memory.

```snipe
match:
  pattern: "new Buffer($X)"
constraints:
  X: { not: { kind: number } }
message:
  what: "`new Buffer($X)` uses a deprecated constructor"
  why: "Given a number, `new Buffer` returns uninitialised memory that can hold old data from the process, which can leak secrets; Node deprecated it for that reason"
  after_fix: "`Buffer.from($X)` copies the same string or array into a safe buffer; the contents are the same for those inputs"
fix: "Buffer.from($X)"
```

## Examples

### JavaScript

#### Don't

```js
const b = new Buffer("hi");
```

#### Do

```js
const b = Buffer.from("hi");
```

### JSX

#### Don't

```jsx
const b = new Buffer("hi");
```

#### Do

```jsx
const b = Buffer.from("hi");
```

### TypeScript

#### Don't

```ts
const b = new Buffer("hi");
```

#### Do

```ts
const b = Buffer.from("hi");
```

### TSX

#### Don't

```tsx
const b = new Buffer("hi");
```

#### Do

```tsx
const b = Buffer.from("hi");
```
