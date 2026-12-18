---
id: react/button-has-type
title: "A <button> says its type"
languages: [javascript, jsx, tsx]
fix: suggest
fix_reason: "a button with no type submits its form; `type=\"button\"` stops that, which is usually the intent but changes behaviour"
stability: preview
ported_from: [eslint-plugin-react/button-has-type]
since: 0.5.0
---

A `<button>` has an explicit `type` of `button`, `submit` or `reset`. A `type` written as a string with any other value (`type="buton"`) is reported too, and the suggestion replaces it with `"button"`; a `type` whose value is an expression is left to the DOM types.

**Why:** A button's default type is `submit`, so a button meant only for a click handler submits the form around it, and a misspelt `type` is dropped by the browser and falls back to the same default.

```snipe
match:
  any: [{ kind: jsx_opening_element }, { kind: jsx_self_closing_element }]
  all:
    - has: { field: name, regex: '^button$' }
    - not: { has: { kind: jsx_expression, has: { kind: spread_element } } }
    - any:
        - has: { field: name, pattern: $N }
          not: { has: { kind: jsx_attribute, regex: '^type\b' } }
        - has:
            kind: jsx_attribute
            all:
              - has: { nthChild: 1, regex: '^type$' }
              - has:
                  any:
                    - { kind: string, pattern: $V }
                    - { kind: jsx_expression, has: { kind: string, pattern: $V } }
                  not: { regex: '^=?\{?\s*["''](button|submit|reset)["'']\s*\}?$' }
message:
  what: "This `<button>` has no `type`, or one that is not `button`, `submit` or `reset` (line $$LINE)"
  why: "A button's default type is `submit`, so a button meant only for a click handler submits the form around it, and a misspelt `type` is dropped by the browser and falls back to the same default"
  after_fix: "Adds `type=\"button\"`, or replaces the bad value with `\"button\"`, so the button no longer submits its form; that is usually the intent, but code that relied on the submit needs `type=\"submit\"`"
fix:
  - insert-after: { target: $N, text: ' type="button"' }
  - replace: { target: $V, with: '"button"' }
```

## Examples

### JavaScript

#### Don't

```js
const b = <button onClick={save}>Save</button>;
```

#### Do

```js
const b = <button type="button" onClick={save}>Save</button>;
```

### JSX

#### Don't

```jsx
const b = <button onClick={save}>Save</button>;
```

#### Do

```jsx
const b = <button type="button" onClick={save}>Save</button>;
```

### TSX

#### Don't

```tsx
const b = <button onClick={save}>Save</button>;
```

#### Do

```tsx
const b = <button type="button" onClick={save}>Save</button>;
```
