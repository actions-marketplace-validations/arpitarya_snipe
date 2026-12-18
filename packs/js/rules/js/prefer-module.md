---
id: js/prefer-module
title: "ES modules rather than CommonJS"
languages: [javascript, jsx, typescript, tsx]
fix: manual
fix_reason: "the file's importers and its package type change"
fix_exception: restructure
stability: preview
ported_from: [eslint-plugin-unicorn/prefer-module]
since: 0.5.0
---

A file does not assign to `module.exports` or `exports`, and does not read `__dirname` or `__filename`. Upstream also reports `require()`; this port leaves `require` to `node/global-require` and its kin.

**Why:** ES modules are the standard; CommonJS needs a build step for browsers and interoperates awkwardly.

```snipe

match:
  any:
    - { pattern: module.exports = $X }
    - { kind: assignment_expression, has: { field: left, kind: member_expression, has: { field: object, regex: '^(module\.)?exports$' } } }
    - { kind: identifier, regex: '^(__dirname|__filename)$' }
message:
  what: "This file uses CommonJS (`module.exports`, `exports`, `__dirname` or `__filename`) (line $$LINE)"
  why: "CommonJS is not the language standard: browsers cannot load it without a build step, and it interoperates awkwardly with ES modules, since `__dirname` and `__filename` do not exist in an ES module"
  after_fix: "Switch to `export` and `import.meta.dirname`; the file's importers must change from `require` to `import`, and the package type (`type: module` or a `.mjs` name) changes with it"
```

## How to fix

1. Rewrite the code as the message says.

## Examples

### JavaScript

#### Don't

```js
module.exports = { run };
```

#### Do

```js
export { run };
```

### JSX

#### Don't

```jsx
module.exports = { run };
```

#### Do

```jsx
export { run };
```

### TypeScript

#### Don't

```ts
module.exports = { run };
```

#### Do

```ts
export { run };
```

### TSX

#### Don't

```tsx
module.exports = { run };
```

#### Do

```tsx
export { run };
```
