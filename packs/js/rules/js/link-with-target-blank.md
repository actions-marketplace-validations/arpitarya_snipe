---
id: js/link-with-target-blank
title: "target=\"_blank\" with rel=\"noopener\""
languages: [jsx, tsx]
fix: suggest
fix_reason: "`noreferrer` also drops the Referer header, which an analytics setup may expect"
stability: preview
ported_from: [eslint-plugin-sonarjs/link-with-target-blank]
since: 0.5.0
---

A JSX link to an external URL with `target="_blank"` has `rel="noopener"`.

**Why:** Without it, the new page can navigate the opener with `window.opener.location`, a phishing vector.

```snipe

match:
  kind: jsx_attribute
  regex: '^target=\{?["'']_blank["'']\}?$'
  inside: { any: [{kind: jsx_opening_element}, {kind: jsx_self_closing_element}], not: { has: { kind: jsx_attribute, regex: '^rel=.*noopener' } }, has: { kind: jsx_attribute, regex: '^href=\{?["''](https?:)?//' } }
message:
  what: "`$$MATCH` opens an external link in a new tab without `rel=\"noopener\"`"
  why: "Without `noopener` the new page can navigate the opener through `window.opener.location`, which a hostile page can use for phishing"
  after_fix: "The link gains `rel=\"noopener noreferrer\"`, so the new page cannot reach the opener; `noreferrer` also stops the Referer header being sent, which an analytics setup may expect, so use `noopener` alone if it does"
fix:
  - insert-after: ' rel="noopener noreferrer"'
```

## Examples

### JSX

#### Don't

```jsx
<a href="https://example.com" target="_blank">site</a>;
```

#### Do

```jsx
<a href="https://example.com" target="_blank" rel="noopener noreferrer">site</a>;
```

### TSX

#### Don't

```tsx
<a href="https://example.com" target="_blank">site</a>;
```

#### Do

```tsx
<a href="https://example.com" target="_blank" rel="noopener noreferrer">site</a>;
```
