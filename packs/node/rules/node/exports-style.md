---
id: node/exports-style
title: "module.exports, not the exports shortcut"
languages: [javascript, jsx, typescript, tsx]
fix: auto
fix_reason: "auto only where the file never reassigns `module.exports`, so both names are the same object"
stability: preview
ported_from: [eslint-plugin-n/exports-style]
since: 0.5.0
---

A CommonJS module writes its exports through `module.exports`, not the `exports` shortcut (the upstream default, `"module.exports"`). Assigning `exports = ...` is `node/no-exports-assign`'s.

**Why:** Two names for one object invite the bug where `module.exports` is replaced and the properties set on `exports` silently go nowhere.

```snipe
match:
  pattern: $E.$P
  inside:
    stopBy: end
    kind: program
    not: { has: { stopBy: end, pattern: module.exports = $V } }
constraints:
  E: { regex: ^exports$ }
where:
  $E: undeclared
message:
  what: "`$E.$P` sets an export through the `exports` shortcut"
  why: "`exports` and `module.exports` start as one object, but if `module.exports` is ever replaced, properties set on `exports` silently go nowhere"
  after_fix: "`module.exports.$P` writes to the same object, since this file never reassigns `module.exports`; layout only, same behaviour"
fix: "module.exports.$P"
```

## Examples

### JavaScript

#### Don't

```js
exports.parse = function parse(text) {
  return text.split(",");
};
```

#### Do

```js
module.exports.parse = function parse(text) {
  return text.split(",");
};
```

### JSX

#### Don't

```jsx
exports.parse = function parse(text) {
  return text.split(",");
};
```

#### Do

```jsx
module.exports.parse = function parse(text) {
  return text.split(",");
};
```

### TypeScript

#### Don't

```ts
exports.parse = function parse(text) {
  return text.split(",");
};
```

#### Do

```ts
module.exports.parse = function parse(text) {
  return text.split(",");
};
```

### TSX

#### Don't

```tsx
exports.parse = function parse(text) {
  return text.split(",");
};
```

#### Do

```tsx
module.exports.parse = function parse(text) {
  return text.split(",");
};
```
