---
id: js/aws-opensearchservice-domain
title: "OpenSearch domains are encrypted"
languages: [javascript, jsx, typescript, tsx]
fix: manual
fix_reason: "encryption cannot be turned on for an existing domain"
fix_exception: security
stability: preview
ported_from: [eslint-plugin-sonarjs/aws-opensearchservice-domain]
since: 0.5.0
---

An AWS CDK OpenSearch `Domain` is not created with `encryptionAtRest: { enabled: false }`.

**Why:** Unencrypted index data is exposed through disks and snapshots.

```snipe
match:
  kind: pair
  has:
    field: key
    regex: ^["']?(encryptionAtRest)["']?$
  all:
  - has:
      field: value
      regex: enabled:\s*false
message:
  what: "`$$MATCH` turns off encryption at rest for this OpenSearch domain"
  why: "Unencrypted index data is readable from the underlying disks and from snapshots by anyone who obtains them"
  after_fix: "Setting it to `true`, or removing it, encrypts the domain; encryption cannot be switched on for an existing domain, so a new domain is created and the data reindexed into it"
```

## How to fix

1. Set the property to its secure value, or remove it to take the secure default, and confirm nothing relies on the open setting.

## Examples

### JavaScript

#### Don't

```js
new opensearch.Domain(this, "Search", { version, encryptionAtRest: { enabled: false } });
```

#### Do

```js
new opensearch.Domain(this, "Search", { version, encryptionAtRest: { enabled: true } });
```

### JSX

#### Don't

```jsx
new opensearch.Domain(this, "Search", { version, encryptionAtRest: { enabled: false } });
```

#### Do

```jsx
new opensearch.Domain(this, "Search", { version, encryptionAtRest: { enabled: true } });
```

### TypeScript

#### Don't

```ts
new opensearch.Domain(this, "Search", { version, encryptionAtRest: { enabled: false } });
```

#### Do

```ts
new opensearch.Domain(this, "Search", { version, encryptionAtRest: { enabled: true } });
```

### TSX

#### Don't

```tsx
new opensearch.Domain(this, "Search", { version, encryptionAtRest: { enabled: false } });
```

#### Do

```tsx
new opensearch.Domain(this, "Search", { version, encryptionAtRest: { enabled: true } });
```
