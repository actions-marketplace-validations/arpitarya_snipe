---
id: js/unverified-hostname
title: "Verify the TLS host name"
languages: [javascript, jsx, typescript, tsx]
fix: manual
fix_reason: "the right check is the default one, or a pinned identity the author chooses"
fix_exception: security
stability: preview
ported_from: [eslint-plugin-sonarjs/unverified-hostname]
since: 0.5.0
---

A TLS option object does not override `checkServerIdentity` with a function that returns nothing.

**Why:** Such a function accepts a certificate for any host name.

```snipe
match:
  kind: pair
  has:
    field: key
    regex: ^checkServerIdentity$
  all:
  - has:
      field: value
      any:
      - kind: arrow_function
      - kind: function_expression
      not:
        has:
          stopBy: end
          kind: return_statement
          has:
            regex: .
      regex: =>\s*(\{\s*\}|undefined|null)|\{\s*\}$
message:
  what: "This `checkServerIdentity` override returns nothing, so it accepts a certificate for any host name (line $$LINE)"
  why: "A function that returns no error tells Node the host name matched, so a certificate issued for another site passes and the server can be impersonated"
  after_fix: "Removing the override restores Node's default host name check, or you write one that compares against an identity you pin; connections to a server whose certificate does not match will now fail"
```

## How to fix

1. Rewrite the code as the message says.

## Examples

### JavaScript

#### Don't

```js
tls.connect({ host, checkServerIdentity: () => {} });
```

#### Do

```js
tls.connect({ host });
```

### JSX

#### Don't

```jsx
tls.connect({ host, checkServerIdentity: () => {} });
```

#### Do

```jsx
tls.connect({ host });
```

### TypeScript

#### Don't

```ts
tls.connect({ host, checkServerIdentity: () => {} });
```

#### Do

```ts
tls.connect({ host });
```

### TSX

#### Don't

```tsx
tls.connect({ host, checkServerIdentity: () => {} });
```

#### Do

```tsx
tls.connect({ host });
```
