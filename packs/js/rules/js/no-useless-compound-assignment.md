---
id: js/no-useless-compound-assignment
title: "No x += 0 or x *= 1"
languages: [javascript, jsx, typescript, tsx]
fix: suggest
fix_reason: "`+= 0` turns a string into itself and `undefined` into `NaN`, which the removal no longer does"
stability: preview
ported_from: [eslint-plugin-unicorn/no-useless-compound-assignment]
since: 0.5.0
---

A compound assignment with the identity value of its operator (`+= 0`, `*= 1`, …) is removed.

**Why:** It changes nothing and is usually a leftover.

```snipe

match:
  kind: expression_statement
  has:
    kind: augmented_assignment_expression
    any:
      - all: [{ has: { field: operator, regex: '^(\+=|-=|\|=|\^=|<<=|>>=|>>>=)$' } }, { has: { field: right, regex: '^0$' } }]
      - all: [{ has: { field: operator, regex: '^(\*=|/=|\*\*=)$' } }, { has: { field: right, regex: '^1$' } }]
message:
  what: "`$$MATCH` combines a variable with the identity value of its operator"
  why: "Adding 0 or multiplying by 1 leaves the value as it was, so the statement does nothing and is usually a leftover from an earlier edit"
  after_fix: "The statement is removed; for numbers nothing changes, but `+= 0` also turns a string into the same string and `undefined` into `NaN`, which the removal no longer does, so check the type before accepting"
fix:
  - remove
```

## Examples

### JavaScript

#### Don't

```js
total += 0;
send(total);
```

#### Do

```js
send(total);
```

### JSX

#### Don't

```jsx
total += 0;
send(total);
```

#### Do

```jsx
send(total);
```

### TypeScript

#### Don't

```ts
total += 0;
send(total);
```

#### Do

```ts
send(total);
```

### TSX

#### Don't

```tsx
total += 0;
send(total);
```

#### Do

```tsx
send(total);
```
