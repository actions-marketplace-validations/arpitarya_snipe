---
id: js/no-prototype-builtins
title: "No calling Object.prototype methods on the object itself"
languages: [javascript, jsx, typescript, tsx]
fix: suggest
fix_reason: "an object whose own method is meant would change behaviour"
stability: preview
ported_from: [eslint/no-prototype-builtins]
since: 0.1.0
---

`hasOwnProperty`, `isPrototypeOf` and `propertyIsEnumerable` are called through `Object.prototype`,
not on the object being tested.

**Why:** An object can shadow these methods, or have no prototype at all, and then the call breaks
or lies.

```snipe
match:
  pattern: $O.$M($$$ARGS)
constraints:
  M: { regex: ^(hasOwnProperty|isPrototypeOf|propertyIsEnumerable)$ }
message:
  what: "`$O.$M(...)` calls an `Object.prototype` method on the object itself"
  why: "`$O` can define its own `$M` or have no prototype at all (`Object.create(null)`), and then the call runs the wrong code or throws, so the answer is wrong or the line crashes"
  after_fix: "`Object.prototype.$M.call($O, ...)` always runs the built-in; the result is the same unless `$O` deliberately defines its own `$M`, which this call would now bypass"
fix: "Object.prototype.$M.call($O, $$$ARGS)"
```

## Examples

### JavaScript

#### Don't

```js
if (options.hasOwnProperty("debug")) {
  enable();
}
```

#### Do

```js
if (Object.prototype.hasOwnProperty.call(options, "debug")) {
  enable();
}
```

### JSX

#### Don't

```jsx
if (options.hasOwnProperty("debug")) {
  enable();
}
```

#### Do

```jsx
if (Object.prototype.hasOwnProperty.call(options, "debug")) {
  enable();
}
```

### TypeScript

#### Don't

```ts
if (options.hasOwnProperty("debug")) {
  enable();
}
```

#### Do

```ts
if (Object.prototype.hasOwnProperty.call(options, "debug")) {
  enable();
}
```

### TSX

#### Don't

```tsx
if (options.hasOwnProperty("debug")) {
  enable();
}
```

#### Do

```tsx
if (Object.prototype.hasOwnProperty.call(options, "debug")) {
  enable();
}
```
