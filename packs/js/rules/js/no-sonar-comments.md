---
id: js/no-sonar-comments
title: "No NOSONAR comment"
languages: [javascript, jsx, typescript, tsx]
fix: manual
fix_reason: "what the comment silenced must be looked at"
fix_exception: value
stability: preview
ported_from: [eslint-plugin-sonarjs/no-sonar-comments]
since: 0.5.0
---

A comment does not contain `NOSONAR`.

**Why:** It hides every finding on the line, including ones nobody looked at.

```snipe

match:
  kind: comment
  regex: '(?i)\bNOSONAR\b'
message:
  what: "`$$MATCH` silences SonarQube with a NOSONAR comment"
  why: "A NOSONAR comment hides every finding on its line, including ones nobody has looked at, so a real bug on that line stays unreported"
  after_fix: "Look at what the comment silenced and fix it, or suppress only the one rule you accept; you decide, and the other checks then report on that line again"
```

## How to fix

1. Rewrite the code as the message says.

## Examples

### JavaScript

#### Don't

```js
run(x); // NOSONAR
```

#### Do

```js
run(x);
```

### JSX

#### Don't

```jsx
run(x); // NOSONAR
```

#### Do

```jsx
run(x);
```

### TypeScript

#### Don't

```ts
run(x); // NOSONAR
```

#### Do

```ts
run(x);
```

### TSX

#### Don't

```tsx
run(x); // NOSONAR
```

#### Do

```tsx
run(x);
```
