---
id: js/no-new-native-nonconstructor
title: "No new on Symbol or BigInt"
languages: [javascript, jsx]
fix: suggest
fix_reason: "the call throws today, so removing `new` changes what the code does"
stability: preview
ported_from: [eslint/no-new-native-nonconstructor]
since: 0.1.0
---

`Symbol` and `BigInt` are called as functions, never with `new`.

**Why:** `new Symbol()` and `new BigInt()` throw a TypeError.

```snipe
match:
  pattern: new $C($$$ARGS)
constraints:
  C: { regex: ^(Symbol|BigInt)$ }
where:
  $C: builtin
message:
  what: "`new $C(...)` treats `$C` as a constructor, which it is not"
  why: "`Symbol` and `BigInt` are plain functions that return primitives, so calling them with `new` throws a TypeError at run time"
  after_fix: "`$C(...)` without `new` returns the primitive; the line throws today, so this turns an error into a working value"
fix: "$C($$$ARGS)"
```

## Examples

### JavaScript

#### Don't

```js
const id = new Symbol("id");
```

#### Do

```js
const id = Symbol("id");
```

### JSX

#### Don't

```jsx
const id = new Symbol("id");
```

#### Do

```jsx
const id = Symbol("id");
```
