---
id: js/encryption-secure-mode
title: "No ECB or unauthenticated CBC"
languages: [javascript, jsx, typescript, tsx]
fix: manual
fix_reason: "changing the mode changes the data format"
fix_exception: security
stability: preview
ported_from: [eslint-plugin-sonarjs/encryption-secure-mode]
since: 0.5.0
---

AES is not used in ECB or CBC mode.

**Why:** ECB encrypts equal blocks to equal output; CBC without a MAC can be tampered with.

```snipe
match:
  kind: call_expression
  has:
    field: function
    regex: (^|\.)(createCipheriv|createDecipheriv)$
  all:
  - has:
      field: arguments
      has:
        nthChild: 1
        kind: string
        pattern: $MODE
        regex: ^.(?i:aes-\d+-(ecb|cbc)|aes\d+).$
message:
  what: "`$MODE` picks an AES mode that is ECB or CBC without authentication"
  why: "ECB encrypts equal plaintext blocks to equal ciphertext and leaks patterns; CBC has no integrity check, so ciphertext can be altered undetected (bit flipping, padding oracles)"
  after_fix: "AES-GCM adds an authentication tag that is checked on decryption; the ciphertext format changes, so stored data must be re-encrypted and the tag stored and passed back"
```

## How to fix

1. Rewrite the code as the message says.

## Examples

### JavaScript

#### Don't

```js
const c = crypto.createCipheriv("aes-128-ecb", key, null);
```

#### Do

```js
const c = crypto.createCipheriv("aes-128-gcm", key, iv);
```

### JSX

#### Don't

```jsx
const c = crypto.createCipheriv("aes-128-ecb", key, null);
```

#### Do

```jsx
const c = crypto.createCipheriv("aes-128-gcm", key, iv);
```

### TypeScript

#### Don't

```ts
const c = crypto.createCipheriv("aes-128-ecb", key, null);
```

#### Do

```ts
const c = crypto.createCipheriv("aes-128-gcm", key, iv);
```

### TSX

#### Don't

```tsx
const c = crypto.createCipheriv("aes-128-ecb", key, null);
```

#### Do

```tsx
const c = crypto.createCipheriv("aes-128-gcm", key, iv);
```
