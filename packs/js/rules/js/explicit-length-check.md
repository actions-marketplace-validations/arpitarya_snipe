---
id: js/explicit-length-check
title: "Compare length explicitly"
languages: [javascript, jsx, typescript, tsx]
fix: suggest
fix_reason: "an object whose `length` is not a number (a custom class) compares differently"
stability: preview
ported_from: [eslint-plugin-unicorn/explicit-length-check]
since: 0.5.0
---

A `.length` used as the whole condition of an `if` or `while` is compared with 0 explicitly. Upstream also covers `!x.length`, `.size` and other boolean positions; this port covers the plain condition.

**Why:** An explicit comparison says that the count is being checked, not the truthiness of some value.

```snipe

match:
  pattern: $X.length
  inside:
    kind: parenthesized_expression
    inside: { any: [{kind: if_statement}, {kind: while_statement}], field: condition }
message:
  what: "`$X.length` is used as a truthy condition on its own"
  why: "A bare `.length` relies on a number being truthy, so the reader must infer that a count is being tested; the explicit comparison says it"
  after_fix: "Writes `$X.length > 0`; same result for arrays and strings, but an object whose `length` is not a number (a custom class) can compare differently"
fix: "$X.length > 0"
```

## Examples

### JavaScript

#### Don't

```js
if (items.length) {
  render(items);
}
```

#### Do

```js
if (items.length > 0) {
  render(items);
}
```

### JSX

#### Don't

```jsx
if (items.length) {
  render(items);
}
```

#### Do

```jsx
if (items.length > 0) {
  render(items);
}
```

### TypeScript

#### Don't

```ts
if (items.length) {
  render(items);
}
```

#### Do

```ts
if (items.length > 0) {
  render(items);
}
```

### TSX

#### Don't

```tsx
if (items.length) {
  render(items);
}
```

#### Do

```tsx
if (items.length > 0) {
  render(items);
}
```
