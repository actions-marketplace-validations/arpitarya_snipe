---
id: js/insecure-jwt-token
title: "No unsigned JWTs"
languages: [javascript, jsx, typescript, tsx]
fix: manual
fix_reason: "the algorithm must match how tokens are issued"
fix_exception: security
stability: preview
ported_from: [eslint-plugin-sonarjs/insecure-jwt-token]
since: 0.5.0
---

A JWT sign or verify option does not name the `none` algorithm.

**Why:** An unsigned token can be forged by anyone.

```snipe
match:
  kind: pair
  has:
    field: key
    regex: ^["']?(algorithm|algorithms)["']?$
  all:
  - has:
      field: value
      regex: .none.
message:
  what: "`$$MATCH` lets the JWT library use the `none` algorithm"
  why: "A token with the `none` algorithm carries no signature, so anyone can forge one and have it accepted"
  after_fix: "You name the real signing algorithm, or remove the option to take the library's secure default; unsigned tokens are then rejected, so confirm nothing issues them"
```

## How to fix

1. Set the property to its secure value, or remove it to take the secure default, and confirm nothing relies on the open setting.

## Examples

### JavaScript

#### Don't

```js
jwt.verify(token, key, { algorithms: ["none"] });
```

#### Do

```js
jwt.verify(token, key, { algorithms: ["RS256"] });
```

### JSX

#### Don't

```jsx
jwt.verify(token, key, { algorithms: ["none"] });
```

#### Do

```jsx
jwt.verify(token, key, { algorithms: ["RS256"] });
```

### TypeScript

#### Don't

```ts
jwt.verify(token, key, { algorithms: ["none"] });
```

#### Do

```ts
jwt.verify(token, key, { algorithms: ["RS256"] });
```

### TSX

#### Don't

```tsx
jwt.verify(token, key, { algorithms: ["none"] });
```

#### Do

```tsx
jwt.verify(token, key, { algorithms: ["RS256"] });
```
