---
id: js/jsdoc-no-blank-blocks
title: "No empty JSDoc blocks"
languages: [javascript, jsx, typescript, tsx]
fix: auto
stability: preview
ported_from: [eslint-plugin-jsdoc/no-blank-blocks]
since: 0.5.0
---

A JSDoc block with nothing but whitespace and asterisks is removed.

**Why:** An empty block documents nothing, yet tells tools and readers that the code below is documented.

```snipe
match:
  kind: comment
  all:
    - regex: '^/\*\*[^*/]'
    - regex: '^/\*\*[\s*]*\*/$'
message:
  what: "A JSDoc block holds only whitespace and asterisks (line $$LINE)"
  why: "An empty block documents nothing, yet tells tools and readers that the code below it is documented"
  after_fix: "The empty block is removed; no code changes and no documentation is lost, because it held none"
fix:
  - remove
```

## Examples

### JavaScript

#### Don't

```js
/**
 *
 */
function run() {}
```

#### Do

```js
function run() {}
```

### JSX

#### Don't

```jsx
/**
 *
 */
function run() {}
```

#### Do

```jsx
function run() {}
```

### TypeScript

#### Don't

```ts
/**
 *
 */
function run() {}
```

#### Do

```ts
function run() {}
```

### TSX

#### Don't

```tsx
/**
 *
 */
function run() {}
```

#### Do

```tsx
function run() {}
```
