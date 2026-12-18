---
id: js/no-array-sort
title: "toSorted() rather than sort()"
languages: [javascript, jsx, typescript, tsx]
fix: suggest
fix_reason: "`toSorted()` leaves the original untouched, which code later reading it may rely on either way"
stability: preview
ported_from: [eslint-plugin-unicorn/no-array-sort]
since: 0.5.0
---

The result of `.sort()` is not used as a value; `.toSorted()` returns a sorted copy. A `.sort()` call on its own line is left alone.

**Why:** `.sort()` sorts the array in place and returns it, so code that uses the result also reorders the original.

```snipe

match:
  pattern: $A.sort($$$X)
  not: { inside: { kind: expression_statement } }
message:
  what: "`$A.sort(...)` is used as a value, but it sorts `$A` itself as a side effect"
  why: "`.sort()` reorders the array in place and returns that same array, so whoever reads the result also silently reorders `$A` for every other holder of it"
  after_fix: "`$A.toSorted(...)` returns a sorted copy and leaves `$A` as it was; code further on that relied on `$A` being sorted by this call will now see the original order"
fix: "$A.toSorted($$$X)"
```

## Examples

### JavaScript

#### Don't

```js
const names = users.sort(byName);
```

#### Do

```js
const names = users.toSorted(byName);
```

### JSX

#### Don't

```jsx
const names = users.sort(byName);
```

#### Do

```jsx
const names = users.toSorted(byName);
```

### TypeScript

#### Don't

```ts
const names = users.sort(byName);
```

#### Do

```ts
const names = users.toSorted(byName);
```

### TSX

#### Don't

```tsx
const names = users.sort(byName);
```

#### Do

```tsx
const names = users.toSorted(byName);
```
