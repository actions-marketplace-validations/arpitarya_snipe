---
id: react/jsx-props-no-spread-multi
title: "One object is not spread twice into a JSX element"
languages: [javascript, jsx, tsx]
fix: suggest
fix_reason: "the later spread wins for every key it sets, so removing it can change a prop set between the two"
stability: preview
ported_from: [eslint-plugin-react/jsx-props-no-spread-multi]
since: 0.5.0
---

An element does not spread the same expression twice (`<A {...p} {...p} />`).

**Why:** The second spread repeats the first; it's almost always a copy-paste slip.

```snipe
match:
  kind: jsx_expression
  all:
    - has: { kind: spread_element, pattern: $S }
    - follows: { stopBy: end, kind: jsx_expression, has: { kind: spread_element, pattern: $S } }
message:
  what: "`$S` is spread into the same element twice"
  why: "The second spread sets the same keys as the first, so it adds nothing unless it overrides a prop set between them, and it is almost always a copy-paste slip"
  after_fix: "The later spread is removed; the element keeps the first one, but a prop written between the two that the later spread used to override now keeps its own value"
fix:
  - remove
```

## Examples

### JavaScript

#### Don't

```js
const c = <Card {...props} title="x" {...props} />;
```

#### Do

```js
const c = <Card {...props} title="x" />;
```

#### Fixed

```js
const c = <Card {...props} title="x"  />;
```

### JSX

#### Don't

```jsx
const c = <Card {...props} title="x" {...props} />;
```

#### Do

```jsx
const c = <Card {...props} title="x" />;
```

#### Fixed

```jsx
const c = <Card {...props} title="x"  />;
```

### TSX

#### Don't

```tsx
const c = <Card {...props} title="x" {...props} />;
```

#### Do

```tsx
const c = <Card {...props} title="x" />;
```

#### Fixed

```tsx
const c = <Card {...props} title="x"  />;
```
