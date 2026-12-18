---
id: js/object-alt-content
title: "object elements have fallback content"
languages: [jsx, tsx]
fix: manual
fix_reason: "the text is human-written"
fix_exception: authored
stability: preview
ported_from: [eslint-plugin-sonarjs/object-alt-content]
since: 0.5.0
---

A JSX `<object>` element has content (fallback text).

**Why:** Screen readers announce the fallback content; an empty object is skipped or announced as unlabelled.

```snipe

match:
  kind: jsx_self_closing_element
  has: { field: name, regex: '^object$' }
message:
  what: "This self-closing `<object>` has no fallback content (line $$LINE)"
  why: "Screen readers announce an object's fallback content; with none, the element is skipped or announced as unlabelled, so users of assistive technology cannot tell what it embeds"
  after_fix: "Writing a short description of the embedded content between `<object>` and `</object>` gives screen readers something to read; the visible rendering is unchanged"
```

## How to fix

1. Write a short description of the embedded content between the tags.

## Examples

### JSX

#### Don't

```jsx
const v = <object data="chart.svg" />;
```

#### Do

```jsx
const v = <object data="chart.svg">Sales by month</object>;
```

### TSX

#### Don't

```tsx
const v = <object data="chart.svg" />;
```

#### Do

```tsx
const v = <object data="chart.svg">Sales by month</object>;
```
