---
id: js/no-await-expression-member
title: "No member access on an await expression"
languages: [javascript, jsx, typescript, tsx]
fix: manual
fix_reason: "the destructuring depends on how the value is used next"
fix_exception: value
stability: preview
ported_from: [eslint-plugin-unicorn/no-await-expression-member]
since: 0.5.0
---

A property is not read off a parenthesized `await` (`(await x).y`).

**Why:** The parentheses are easy to misplace and hard to read; a destructuring or a variable says the same plainly.

```snipe

match:
  kind: member_expression
  has: { field: object, kind: parenthesized_expression, has: { kind: await_expression } }
message:
  what: "`$$MATCH` reads a property straight off a parenthesized `await`"
  why: "The parentheses around `await` are easy to misplace or drop, and dropping them makes the `await` bind to the member access with a different result"
  after_fix: "Assigning the awaited value to a variable, or destructuring it, makes the order of the steps plain; the value read is the same"
```

## How to fix

1. Destructure the awaited value (`const { name } = await getUser()`) or assign it to a variable first.

## Examples

### JavaScript

#### Don't

```js
const name = (await getUser()).name;
```

#### Do

```js
const { name } = await getUser();
```

### JSX

#### Don't

```jsx
const name = (await getUser()).name;
```

#### Do

```jsx
const { name } = await getUser();
```

### TypeScript

#### Don't

```ts
const name = (await getUser()).name;
```

#### Do

```ts
const { name } = await getUser();
```

### TSX

#### Don't

```tsx
const name = (await getUser()).name;
```

#### Do

```tsx
const { name } = await getUser();
```
