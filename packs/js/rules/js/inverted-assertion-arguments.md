---
id: js/inverted-assertion-arguments
title: "Actual first, expected second"
languages: [javascript, jsx, typescript, tsx]
fix: suggest
fix_reason: "the operands swap evaluation order"
stability: preview
ported_from: [eslint-plugin-sonarjs/inverted-assertion-arguments]
since: 0.5.0
---

An `assert.equal`-style call does not put a literal (the expected value) first.

**Why:** The failure message labels the arguments "actual" and "expected", so swapped ones mislead.

```snipe
match:
  kind: call_expression
  has:
    field: function
    regex: ^assert\.(equal|strictEqual|deepEqual|deepStrictEqual|notEqual|notStrictEqual)$
  all:
  - has:
      field: arguments
      has:
        nthChild: 1
        any:
        - kind: string
        - kind: number
        - kind: 'true'
        - kind: 'false'
        - kind: 'null'
        pattern: $E
      all:
      - has:
          nthChild: 2
          not:
            any:
            - kind: string
            - kind: number
            - kind: 'true'
            - kind: 'false'
            - kind: 'null'
          pattern: $A
message:
  what: "The assertion has the expected value `$E` first and the actual value `$A` second"
  why: "The failure message labels the arguments actual and expected, so swapped ones make a failing test blame the wrong value"
  after_fix: "Swaps the two arguments; equality is symmetric so the result is the same, and only the failure message changes to name each value correctly"
fix:
- replace:
    target: $E
    with: $A
- replace:
    target: $A
    with: $E
```

## Examples

### JavaScript

#### Don't

```js
assert.equal(3, sum(1, 2));
```

#### Do

```js
assert.equal(sum(1, 2), 3);
```

### JSX

#### Don't

```jsx
assert.equal(3, sum(1, 2));
```

#### Do

```jsx
assert.equal(sum(1, 2), 3);
```

### TypeScript

#### Don't

```ts
assert.equal(3, sum(1, 2));
```

#### Do

```ts
assert.equal(sum(1, 2), 3);
```

### TSX

#### Don't

```tsx
assert.equal(3, sum(1, 2));
```

#### Do

```tsx
assert.equal(sum(1, 2), 3);
```
