---
id: js/prefer-group-by
title: "Object.groupBy() rather than reducing into arrays"
languages: [javascript, jsx, typescript, tsx]
fix: suggest
fix_reason: "`Object.groupBy` returns an object with no prototype; code that calls `hasOwnProperty` on the result needs review"
stability: preview
ported_from: [eslint-plugin-unicorn/prefer-group-by]
since: 0.5.0
---

Grouping elements by a key is `Object.groupBy(items, (item) => key)`, not a `reduce` that pushes each element into `acc[key] ??= []` (or `||=`).

**Why:** The built-in names the operation; the reduce makes the reader work it out.

```snipe
match:
  any:
    - pattern: "$A.reduce(($ACC, $X) => { ($ACC[$K] ??= []).push($X); return $ACC; }, {})"
    - pattern: "$A.reduce(($ACC, $X) => { ($ACC[$K] ||= []).push($X); return $ACC; }, {})"
message:
  what: "`$A.reduce(...)` groups items into arrays under a key by hand"
  why: "The reduce spells out the mechanics (create the array if missing, push, return the accumulator), so the reader has to decode it to see that it is a group-by"
  after_fix: "`Object.groupBy($A, ($X) => $K)` returns the same groups, but as an object with no prototype, so code that calls `hasOwnProperty` or other `Object.prototype` methods on the result needs review"
fix: "Object.groupBy($A, ($X) => $K)"
```

## Examples

### JavaScript

#### Don't

```js
const byRole = users.reduce((acc, user) => { (acc[user.role] ??= []).push(user); return acc; }, {});
```

#### Do

```js
const byRole = Object.groupBy(users, (user) => user.role);
```


### JSX

#### Don't

```jsx
const byRole = users.reduce((acc, user) => { (acc[user.role] ??= []).push(user); return acc; }, {});
```

#### Do

```jsx
const byRole = Object.groupBy(users, (user) => user.role);
```


### TypeScript

#### Don't

```ts
const byRole = users.reduce((acc, user) => { (acc[user.role] ??= []).push(user); return acc; }, {});
```

#### Do

```ts
const byRole = Object.groupBy(users, (user) => user.role);
```


### TSX

#### Don't

```tsx
const byRole = users.reduce((acc, user) => { (acc[user.role] ??= []).push(user); return acc; }, {});
```

#### Do

```tsx
const byRole = Object.groupBy(users, (user) => user.role);
```
