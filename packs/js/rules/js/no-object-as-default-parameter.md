---
id: js/no-object-as-default-parameter
title: "No object literal as a parameter default"
languages: [javascript, jsx, typescript, tsx]
fix: manual
fix_reason: "destructuring the parameter changes its name inside the function"
fix_exception: restructure
stability: preview
ported_from: [eslint-plugin-unicorn/no-object-as-default-parameter]
since: 0.5.0
---

A parameter default is not an object literal with properties.

**Why:** Passing `{ size: 2 }` drops the `color` default too, which is rarely meant.

```snipe

match:
  any:
    - { kind: assignment_pattern, has: { field: right, kind: object, has: { kind: pair } }, all: [{ has: { field: left, pattern: $P } }] }
    - { kind: required_parameter, has: { field: value, kind: object, has: { kind: pair } }, all: [{ has: { field: pattern, pattern: $P } }] }
  inside: { kind: formal_parameters }
message:
  what: "`$P` defaults to an object literal with properties"
  why: "A caller who passes `{ size: 2 }` replaces the whole default object, so the other defaulted properties (such as `color`) are lost and become `undefined`, which is rarely meant"
  after_fix: "Destructure the parameter and give each property its own default; callers get the missing ones filled in, but `$P` is no longer one object inside the function, so its uses need updating"
```

## How to fix

1. Rewrite the code as the message says.

## Examples

### JavaScript

#### Don't

```js
function draw(opts = { size: 1, color: "red" }) {}
```

#### Do

```js
function draw({ size = 1, color = "red" } = {}) {}
```

### JSX

#### Don't

```jsx
function draw(opts = { size: 1, color: "red" }) {}
```

#### Do

```jsx
function draw({ size = 1, color = "red" } = {}) {}
```

### TypeScript

#### Don't

```ts
function draw(opts = { size: 1, color: "red" }) {}
```

#### Do

```ts
function draw({ size = 1, color = "red" } = {}) {}
```

### TSX

#### Don't

```tsx
function draw(opts = { size: 1, color: "red" }) {}
```

#### Do

```tsx
function draw({ size = 1, color = "red" } = {}) {}
```
