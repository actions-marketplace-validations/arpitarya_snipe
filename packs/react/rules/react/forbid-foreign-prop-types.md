---
id: react/forbid-foreign-prop-types
title: "No reading another component's propTypes"
languages: [javascript, jsx, tsx]
fix: manual
fix_reason: "restructure: the shape is exported from where it's defined and imported here"
fix_exception: restructure
stability: preview
ported_from: [eslint-plugin-react/forbid-foreign-prop-types]
since: 0.5.0
---

Code does not read another component's `propTypes` (`Other.propTypes.size`); assigning a component's own `propTypes` is fine.

**Why:** Production builds strip `propTypes`, so code that reads them breaks only in production.

```snipe
match:
  kind: member_expression
  regex: '\.propTypes$'
  not: { inside: { kind: assignment_expression, field: left } }
message:
  what: "`$$MATCH` reads another component's `propTypes`"
  why: "Production builds strip `propTypes`, so code that reads them works in development and breaks only in production"
  after_fix: "You export the shape from the module that defines it and import it here; the value is the same but now survives a production build"
```

## How to fix

1. Export the prop shape from the component's module and import it where it's needed.

## Examples

### JavaScript

#### Don't

```js
Card.propTypes = { size: Button.propTypes.size };
```

#### Do

```js
Card.propTypes = { size: sizeShape };
```

### JSX

#### Don't

```jsx
Card.propTypes = { size: Button.propTypes.size };
```

#### Do

```jsx
Card.propTypes = { size: sizeShape };
```

### TSX

#### Don't

```tsx
Card.propTypes = { size: Button.propTypes.size };
```

#### Do

```tsx
Card.propTypes = { size: sizeShape };
```
