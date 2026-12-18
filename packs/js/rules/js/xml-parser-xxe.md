---
id: js/xml-parser-xxe
title: "No external entities in XML parsing"
languages: [javascript, jsx, typescript, tsx]
fix: manual
fix_reason: "a document that needs entities must be trusted first"
fix_exception: security
stability: preview
ported_from: [eslint-plugin-sonarjs/xml-parser-xxe]
since: 0.5.0
---

An XML parser is not given `noent: true`.

**Why:** Entity expansion lets a document pull in files and URLs (XML external entities).

```snipe
match:
  kind: pair
  has:
    field: key
    regex: ^(noent|"noent")$
  all:
  - has:
      field: value
      kind: 'true'
message:
  what: "`$$MATCH` turns on entity expansion in this XML parser"
  why: "Entity expansion lets a document pull in local files and URLs (XML external entities), so an attacker who controls the XML can read files or reach internal services"
  after_fix: "Removing `noent: true` stops entities being expanded, so the XML can no longer read files; a document that needs entities must be trusted first, and its parse result will change"
```

## How to fix

1. Remove `noent: true`; parse only trusted documents if entities are required.

## Examples

### JavaScript

#### Don't

```js
const doc = libxmljs.parseXml(xml, { noent: true });
```

#### Do

```js
const doc = libxmljs.parseXml(xml);
```

### JSX

#### Don't

```jsx
const doc = libxmljs.parseXml(xml, { noent: true });
```

#### Do

```jsx
const doc = libxmljs.parseXml(xml);
```

### TypeScript

#### Don't

```ts
const doc = libxmljs.parseXml(xml, { noent: true });
```

#### Do

```ts
const doc = libxmljs.parseXml(xml);
```

### TSX

#### Don't

```tsx
const doc = libxmljs.parseXml(xml, { noent: true });
```

#### Do

```tsx
const doc = libxmljs.parseXml(xml);
```
