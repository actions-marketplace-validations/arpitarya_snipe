---
id: js/no-array-reverse
title: "toReversed() rather than reverse()"
languages: [javascript, jsx, typescript, tsx]
fix: suggest
fix_reason: "`toReversed()` leaves the original untouched, which code later reading it may rely on either way"
stability: preview
ported_from: [eslint-plugin-unicorn/no-array-reverse]
since: 0.5.0
---

The result of `.reverse()` is not used as a value; `.toReversed()` returns a reversed copy. A `.reverse()` call on its own line, used for its effect, is left alone.

**Why:** `.reverse()` reverses the array in place and returns it, so code that uses the result also changes the original.

```snipe

match:
  pattern: $A.reverse()
  not: { inside: { kind: expression_statement } }
message:
  what: "`$A.reverse()` is used as a value, but it reverses `$A` itself as a side effect"
  why: "`.reverse()` reorders the array in place and returns that same array, so whoever reads the result also silently changes `$A` for every other holder of it"
  after_fix: "`$A.toReversed()` returns a reversed copy and leaves `$A` as it was; code further on that relied on `$A` being reversed by this call will now see the original order"
fix: "$A.toReversed()"
```

## Examples

### JavaScript

#### Don't

```js
const latest = items.reverse()[0];
```

#### Do

```js
const latest = items.toReversed()[0];
```

### JSX

#### Don't

```jsx
const latest = items.reverse()[0];
```

#### Do

```jsx
const latest = items.toReversed()[0];
```

### TypeScript

#### Don't

```ts
const latest = items.reverse()[0];
```

#### Do

```ts
const latest = items.toReversed()[0];
```

### TSX

#### Don't

```tsx
const latest = items.reverse()[0];
```

#### Do

```tsx
const latest = items.toReversed()[0];
```
