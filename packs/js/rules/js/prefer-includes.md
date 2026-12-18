---
id: js/prefer-includes
title: "includes() rather than indexOf() !== -1"
languages: [javascript, jsx, typescript, tsx]
fix: suggest
fix_reason: "`includes` finds `NaN`, which `indexOf` never does"
stability: preview
ported_from: [eslint-plugin-unicorn/prefer-includes]
since: 0.5.0
---

`.indexOf(x) !== -1` is written `.includes(x)`.

**Why:** `includes` says what is asked and also finds `NaN`.

```snipe
match:
  pattern: "$A.indexOf($X) !== -1"
message:
  what: "`$A.indexOf($X) !== -1` asks for a position when it only needs presence"
  why: "The `-1` sentinel is easy to get wrong, and `indexOf` never finds `NaN`, so the test is false for an array that holds `NaN`"
  after_fix: "`$A.includes($X)` returns true or false directly; it also finds `NaN`, which `indexOf` never did, so a search for `NaN` now answers differently"
fix: "$A.includes($X)"
```

## Examples

### JavaScript

#### Don't

```js
if (list.indexOf(id) !== -1) {
  keep();
}
```

#### Do

```js
if (list.includes(id)) {
  keep();
}
```

### JSX

#### Don't

```jsx
if (list.indexOf(id) !== -1) {
  keep();
}
```

#### Do

```jsx
if (list.includes(id)) {
  keep();
}
```

### TypeScript

#### Don't

```ts
if (list.indexOf(id) !== -1) {
  keep();
}
```

#### Do

```ts
if (list.includes(id)) {
  keep();
}
```

### TSX

#### Don't

```tsx
if (list.indexOf(id) !== -1) {
  keep();
}
```

#### Do

```tsx
if (list.includes(id)) {
  keep();
}
```
