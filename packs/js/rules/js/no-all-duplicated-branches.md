---
id: js/no-all-duplicated-branches
title: "Not every branch the same"
languages: [javascript, jsx, typescript, tsx]
fix: manual
fix_reason: "which branch is wrong is the author's call"
fix_exception: value
stability: preview
ported_from: [eslint-plugin-sonarjs/no-all-duplicated-branches]
since: 0.5.0
---

A ternary or an `if … else` does not have the same code in both branches.

**Why:** The condition is evaluated for nothing, which usually means one branch was copied and not changed.

```snipe
match:
  any:
  - kind: ternary_expression
    pattern: '$C ? $X : $X'
  - kind: if_statement
    has:
      field: consequence
      pattern: $B
    all:
    - has:
        field: alternative
        kind: else_clause
        has:
          pattern: $B
          kind: statement_block
message:
  what: "Both branches of this ternary or `if … else` hold the same code (line $$LINE)"
  why: "The condition is evaluated for nothing, which usually means one branch was copied and never changed, so the intended behaviour for one case is missing"
  after_fix: "You change the branch that was meant to differ, which alters behaviour for that case, or drop the condition and keep one copy. Which branch is wrong is yours to say"
```

## How to fix

1. Change the branch that was meant to differ, or drop the condition.

## Examples

### JavaScript

#### Don't

```js
const fee = vip ? 0 : 0;
```

#### Do

```js
const fee = vip ? 0 : 5;
```

### JSX

#### Don't

```jsx
const fee = vip ? 0 : 0;
```

#### Do

```jsx
const fee = vip ? 0 : 5;
```

### TypeScript

#### Don't

```ts
const fee = vip ? 0 : 0;
```

#### Do

```ts
const fee = vip ? 0 : 5;
```

### TSX

#### Don't

```tsx
const fee = vip ? 0 : 0;
```

#### Do

```tsx
const fee = vip ? 0 : 5;
```
