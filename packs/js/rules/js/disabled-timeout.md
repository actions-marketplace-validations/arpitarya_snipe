---
id: js/disabled-timeout
title: "No timeout(0) in a test"
languages: [javascript, jsx, typescript, tsx]
fix: manual
fix_reason: "the right bound is the author's choice"
fix_exception: value
stability: preview
ported_from: [eslint-plugin-sonarjs/disabled-timeout]
since: 0.5.0
---

A Mocha test does not turn its timeout off with `this.timeout(0)`.

**Why:** A hanging test then blocks CI until the job itself is killed.

```snipe

match:
  pattern: this.timeout(0)
message:
  what: "`this.timeout(0)` turns this test's timeout off (line $$LINE)"
  why: "A test with no timeout that hangs blocks CI until the whole job is killed, and nothing says which test was stuck"
  after_fix: "You choose a finite bound that suits the test; afterwards a hung test fails with a timeout, which also means a slow test that used to pass may now fail"
```

## How to fix

1. Rewrite the code as the message says.

## Examples

### JavaScript

#### Don't

```js
it("syncs", function () {
  this.timeout(0);
});
```

#### Do

```js
it("syncs", function () {
  this.timeout(10000);
});
```

### JSX

#### Don't

```jsx
it("syncs", function () {
  this.timeout(0);
});
```

#### Do

```jsx
it("syncs", function () {
  this.timeout(10000);
});
```

### TypeScript

#### Don't

```ts
it("syncs", function () {
  this.timeout(0);
});
```

#### Do

```ts
it("syncs", function () {
  this.timeout(10000);
});
```

### TSX

#### Don't

```tsx
it("syncs", function () {
  this.timeout(0);
});
```

#### Do

```tsx
it("syncs", function () {
  this.timeout(10000);
});
```
