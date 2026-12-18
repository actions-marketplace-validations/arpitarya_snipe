---
id: js/no-uniq-key
title: "No React key made fresh on each render"
languages: [jsx, tsx]
fix: manual
fix_reason: "a stable key comes from the data, which the author knows"
fix_exception: value
stability: preview
ported_from: [eslint-plugin-sonarjs/no-uniq-key]
since: 0.5.0
---

A JSX `key` is not computed by `Math.random()`, `Date.now()`, `crypto.randomUUID()`, `uuid…()`, `nanoid()` or `uniqueId()`: a new key each render makes React drop and rebuild the element.

**Why:** Keys tell React which element is which across renders; a key that changes every time destroys state and costs a rebuild.

```snipe
match:
  kind: jsx_attribute
  regex: '^key\s*='
  has:
    stopBy: end
    kind: call_expression
    has: { field: function, regex: '^(Math\.random|Date\.now|crypto\.randomUUID|uuid(v[1-7])?|v[1-7]|nanoid|_?\.?uniqueId)$' }
message:
  what: "`$$MATCH` creates a new key on every render"
  why: "React uses keys to tell elements apart across renders, so a key that changes each time makes React destroy and rebuild the element, losing its state and costing a remount"
  after_fix: "Use an id the item already has (a database id, a slug) or one assigned once when the item is created; you know the data, and the element then keeps its state between renders"
```

## How to fix

1. Use an id the item already has (a database id, a slug), or one assigned once when the item is created.

## Examples

### JSX

#### Don't

```jsx
const list = items.map((item) => <Row key={Math.random()} item={item} />);
```

#### Do

```jsx
const list = items.map((item) => <Row key={item.id} item={item} />);
```


### TSX

#### Don't

```tsx
const list = items.map((item) => <Row key={Math.random()} item={item} />);
```

#### Do

```tsx
const list = items.map((item) => <Row key={item.id} item={item} />);
```
