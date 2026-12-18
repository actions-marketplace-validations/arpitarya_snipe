---
id: js/no-weak-cipher
title: "No weak cipher"
languages: [javascript, jsx, typescript, tsx]
fix: manual
fix_reason: "changing the cipher changes the key size and the data format"
fix_exception: security
stability: preview
ported_from: [eslint-plugin-sonarjs/no-weak-cipher]
since: 0.5.0
---

A cipher is not created with DES, 3DES, RC2, RC4 or Blowfish.

**Why:** These ciphers have short keys or known attacks.

```snipe
match:
  kind: call_expression
  has:
    field: function
    regex: (^|\.)(createCipheriv|createDecipheriv|createCipher)$
  all:
  - has:
      field: arguments
      has:
        nthChild: 1
        kind: string
        pattern: $ALGO
        regex: ^.(?i:des|des3|des-ede|des-ede3|rc2|rc4|bf|blowfish)[-a-z0-9]*.$
message:
  what: "The cipher `$ALGO` is a weak algorithm (DES, 3DES, RC2, RC4 or Blowfish)"
  why: "These ciphers have short keys or known attacks, so data encrypted with them can be recovered by an attacker with modest resources"
  after_fix: "You switch to an authenticated cipher such as `aes-256-gcm`, which needs a different key size and changes the format of the encrypted data, so existing data has to be decrypted with the old cipher and re-encrypted"
```

## How to fix

1. Rewrite the code as the message says.

## Examples

### JavaScript

#### Don't

```js
const c = crypto.createCipheriv("des-cbc", key, iv);
```

#### Do

```js
const c = crypto.createCipheriv("aes-256-gcm", key, iv);
```

### JSX

#### Don't

```jsx
const c = crypto.createCipheriv("des-cbc", key, iv);
```

#### Do

```jsx
const c = crypto.createCipheriv("aes-256-gcm", key, iv);
```

### TypeScript

#### Don't

```ts
const c = crypto.createCipheriv("des-cbc", key, iv);
```

#### Do

```ts
const c = crypto.createCipheriv("aes-256-gcm", key, iv);
```

### TSX

#### Don't

```tsx
const c = crypto.createCipheriv("des-cbc", key, iv);
```

#### Do

```tsx
const c = crypto.createCipheriv("aes-256-gcm", key, iv);
```
