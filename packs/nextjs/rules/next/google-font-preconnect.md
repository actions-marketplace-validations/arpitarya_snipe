---
id: next/google-font-preconnect
title: "fonts.gstatic.com is preconnected"
languages: [javascript, jsx, tsx]
fix: suggest
fix_reason: "the reviewer confirms the link is a preconnect hint and not, say, a stylesheet (offered only for a link with just an `href`)"
stability: preview
ported_from: ["@next/eslint-plugin-next/google-font-preconnect"]
since: 0.5.0
---

A `<link>` to `fonts.gstatic.com` has `rel="preconnect"`.

**Why:** Preconnecting opens the connection to the font host early, so the font file starts downloading sooner.

```snipe
match:
  all:
  - any:
    - {kind: jsx_opening_element}
    - {kind: jsx_self_closing_element}
  - has: {field: name, regex: ^link$}
  - has: {kind: jsx_attribute, regex: ^href=.*fonts\.gstatic\.com}
  - not:
      has: {kind: jsx_attribute, regex: '^rel=["'']preconnect["'']'}
  - any:
    - all:
      - has: {kind: jsx_attribute, regex: ^href=, pattern: $HREF}
      - not:
          has: {kind: jsx_attribute, regex: '^(rel|crossOrigin)\b'}
    - any: [{kind: jsx_opening_element}, {kind: jsx_self_closing_element}]
message:
  what: "`$$MATCH` links to fonts.gstatic.com without `rel=\"preconnect\"`"
  why: "Preconnecting opens the connection to the font host early, so the font file starts downloading sooner"
  after_fix: "`rel=\"preconnect\" crossOrigin=\"\"` is added to the link so the connection opens early; check that this link was meant as a preconnect hint and not, say, a stylesheet"
fix:
  - insert-after: { target: $HREF, text: ' rel="preconnect" crossOrigin=""' }
```

## How to fix

1. Add `rel="preconnect"` (and `crossOrigin=""`) to the link.

## Examples

### JavaScript

#### Don't

```js
const l = <link href="https://fonts.gstatic.com" />;
```

#### Do

```js
const l = <link href="https://fonts.gstatic.com" rel="preconnect" crossOrigin="" />;
```

### JSX

#### Don't

```jsx
const l = <link href="https://fonts.gstatic.com" />;
```

#### Do

```jsx
const l = <link href="https://fonts.gstatic.com" rel="preconnect" crossOrigin="" />;
```

### TSX

#### Don't

```tsx
const l = <link href="https://fonts.gstatic.com" />;
```

#### Do

```tsx
const l = <link href="https://fonts.gstatic.com" rel="preconnect" crossOrigin="" />;
```
