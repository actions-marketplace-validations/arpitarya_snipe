---
id: js/unverified-certificate
title: "Verify TLS certificates"
languages: [javascript, jsx, typescript, tsx]
fix: suggest
fix_reason: "the right fix is a trusted CA, which is configuration outside the code; the change closes access that something may rely on"
stability: preview
ported_from: [eslint-plugin-sonarjs/unverified-certificate]
since: 0.5.0
---

A TLS option object does not set `rejectUnauthorized: false`.

**Why:** Turning off verification accepts any certificate, so the connection is not authenticated.

```snipe
match:
  kind: pair
  has:
    field: key
    regex: ^(rejectUnauthorized|"rejectUnauthorized")$
  all:
  - has:
      field: value
      pattern: $V
      kind: 'false'
message:
  what: "`$$MATCH` turns off TLS certificate verification"
  why: "With verification off any certificate is accepted, so the connection is not authenticated and anyone on the network can impersonate the server and read or change the traffic"
  after_fix: "Removing the option brings back the default check, so the connection is refused unless the certificate is trusted; anything that relied on a self-signed or untrusted certificate stops connecting, and the real fix is a trusted CA set up outside this code"
fix:
- remove
```

## Examples

### JavaScript

#### Don't

```js
https.request({ host, rejectUnauthorized: false });
```

#### Do

```js
https.request({ host });
```

### JSX

#### Don't

```jsx
https.request({ host, rejectUnauthorized: false });
```

#### Do

```jsx
https.request({ host });
```

### TypeScript

#### Don't

```ts
https.request({ host, rejectUnauthorized: false });
```

#### Do

```ts
https.request({ host });
```

### TSX

#### Don't

```tsx
https.request({ host, rejectUnauthorized: false });
```

#### Do

```tsx
https.request({ host });
```
