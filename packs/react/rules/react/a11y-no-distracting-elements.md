---
id: react/a11y-no-distracting-elements
title: "No marquee or blink"
languages: [javascript, jsx, tsx]
fix: auto
fix_reason: "`<blink>` is unsupported by current browsers and renders as an inline span, so `span` changes nothing; `<marquee>` still scrolls, so its `div` replacement is only suggested"
stability: preview
ported_from: [eslint-plugin-jsx-a11y/no-distracting-elements]
since: 0.5.0
---

Neither `<marquee>` nor `<blink>` is used.

**Why:** Moving and flashing content is hard to read and can trigger seizures; both elements are obsolete.

```snipe
match:
  any:
  - all:
    - any: [{kind: jsx_opening_element}, {kind: jsx_self_closing_element}]
    - has: { field: name, regex: '^blink$', pattern: $B }
    - has: { field: name, pattern: $EL }
    - any:
      - {kind: jsx_self_closing_element}
      - inside:
          kind: jsx_element
          has: {field: close_tag, has: {field: name, regex: '^blink$', pattern: $BC}}
  - all:
    - any: [{kind: jsx_opening_element}, {kind: jsx_self_closing_element}]
    - has: { field: name, regex: '^marquee$', pattern: $M }
    - has: { field: name, pattern: $EL }
    - any:
      - {kind: jsx_self_closing_element}
      - inside:
          kind: jsx_element
          has: {field: close_tag, has: {field: name, regex: '^marquee$', pattern: $MC}}
auto_when:
  has: { field: name, regex: '^blink$' }
message:
  what: "`<$EL>` is an obsolete element that moves or flashes its content"
  why: "Moving and flashing content is hard to read and can trigger seizures, and both `<marquee>` and `<blink>` are obsolete"
  after_fix: "`<blink>` becomes `<span>`, which is how current browsers already render it, so nothing changes; `<marquee>` becomes `<div>` and stops scrolling, which you confirm, since the text then sits still"
fix:
  - replace: { target: $B, with: "span" }
  - replace: { target: $BC, with: "span" }
  - replace: { target: $M, with: "div" }
  - replace: { target: $MC, with: "div" }
```

## How to fix

1. Show the content statically.

## Examples

### JavaScript

#### Don't

```js
const m = <marquee>Sale!</marquee>;
```

#### Fixed

```js
const m = <div>Sale!</div>;
```

#### Do

```js
const m = <p>Sale!</p>;
```

### JSX

#### Don't

```jsx
const m = <marquee>Sale!</marquee>;
```

#### Fixed

```jsx
const m = <div>Sale!</div>;
```

#### Do

```jsx
const m = <p>Sale!</p>;
```

### TSX

#### Don't

```tsx
const m = <marquee>Sale!</marquee>;
```

#### Fixed

```tsx
const m = <div>Sale!</div>;
```

#### Do

```tsx
const m = <p>Sale!</p>;
```
