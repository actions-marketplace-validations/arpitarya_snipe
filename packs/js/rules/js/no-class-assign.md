---
id: js/no-class-assign
title: "A class name is not reassigned"
languages: [javascript, jsx]
fix: manual
fix_reason: "what the assignment was for is the author's call"
fix_exception: value
stability: preview
ported_from: [eslint/no-class-assign]
since: 0.1.0
---

Code doesn't assign a new value to the name a class declaration binds.

**Why:** Reassigning a class name is almost always a mistake, and makes every later use mean
something else.

```snipe
match:
  kind: identifier
where:
  $$MATCH: [write, { binding: class }]
message:
  what: "`$$MATCH` is the name of a class, and a new value is assigned to it"
  why: "After the assignment the name no longer means the class, so every later use of `$$MATCH` silently refers to something else, and `new $$MATCH()` may fail"
  after_fix: "You assign to a new variable instead; the class name keeps its meaning and the later code that used the new value must be pointed at the new name"
```

## How to fix

1. Assign to a new variable instead of the class name.

## Examples

### JavaScript

#### Don't

```js
class Point {}
Point = null;
```

#### Do

```js
class Point {}
const origin = null;
```

### JSX

#### Don't

```jsx
class Point {}
Point = null;
```

#### Do

```jsx
class Point {}
const origin = null;
```
