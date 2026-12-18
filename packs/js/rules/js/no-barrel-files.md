---
id: js/no-barrel-files
title: "No barrel file"
languages: [javascript, jsx, typescript, tsx]
fix: manual
fix_reason: "every importer of the barrel must import from the real module"
fix_exception: restructure
file_wide: true
stability: preview
ported_from: [eslint-plugin-unicorn/no-barrel-files, biome/performance/noBarrelFile]
since: 0.5.0
---

A file does not consist only of re-exports (`export … from`).

**Why:** Barrel files make every importer load every module behind them and slow down tools.

```snipe

match:
  kind: program
  has: { kind: export_statement, has: { field: source, regex: "." } }
  not: { has: { not: { any: [{ kind: comment }, { kind: export_statement, has: { field: source, regex: "." } }] } } }
message:
  what: "This file consists only of re-exports and holds no code of its own (line $$LINE)"
  why: "Importing anything from a barrel loads every module behind it, which slows start-up, bundling and test runs, and makes circular imports easier to create"
  after_fix: "Each importer imports from the real module and the barrel can be deleted; you have to update every file that imports from it, and the loaded code shrinks to what each importer uses"
```

## How to fix

1. Rewrite the code as the message says.

## Examples

### JavaScript

#### Don't

```js
export * from "./a.js";
export { b } from "./b.js";
```

#### Do

```js
export const c = 1;
```

### JSX

#### Don't

```jsx
export * from "./a.js";
export { b } from "./b.js";
```

#### Do

```jsx
export const c = 1;
```

### TypeScript

#### Don't

```ts
export * from "./a.js";
export { b } from "./b.js";
```

#### Do

```ts
export const c = 1;
```

### TSX

#### Don't

```tsx
export * from "./a.js";
export { b } from "./b.js";
```

#### Do

```tsx
export const c = 1;
```
