---
id: js/no-useless-constructor
title: "No constructor that only calls super"
languages: [javascript, jsx]
fix: suggest
fix_reason: "an empty constructor in a derived class is not equivalent: removing it starts calling the parent constructor"
stability: preview
ported_from: [eslint/no-useless-constructor]
since: 0.5.0
---

A constructor does not only pass its parameters on to `super`; the TypeScript forms (parameter properties, overloads) are left to a TypeScript rule.

**Why:** The language supplies exactly that constructor, so writing it out adds lines and nothing else.

```snipe

match:
  kind: method_definition
  has: { field: name, regex: '^constructor$' }
  any:
    - all:
        - has: { field: parameters, regex: '^\(\s*\)$' }
        - has: { field: body, kind: statement_block, has: { kind: expression_statement, pattern: "super();" }, not: { has: { nthChild: 2 } } }
    - all:
        - has: { field: parameters, has: { nthChild: 1, kind: identifier, pattern: $P }, not: { has: { nthChild: 2 } } }
        - has: { field: body, kind: statement_block, has: { kind: expression_statement, pattern: "super($P);" }, not: { has: { nthChild: 2 } } }
  inside: { kind: class_body, inside: { has: { kind: class_heritage, pattern: $HERIT } } }
message:
  what: "This constructor only passes its parameters on to the parent (`$HERIT`)"
  why: "The language supplies exactly that constructor, so writing it out adds lines and nothing else, and it has to be updated whenever the parent's signature changes"
  after_fix: "The constructor is removed and the default one takes over; an empty constructor in a derived class is not the same as no constructor, so check the parent's constructor before accepting"
fix:
  - remove
```

## Examples

### JavaScript

#### Don't

```js
class Admin extends User {
  constructor(name) {
    super(name);
  }
  ban() {}
}
```

#### Do

```js
class Admin extends User {
  ban() {}
}
```

### JSX

#### Don't

```jsx
class Admin extends User {
  constructor(name) {
    super(name);
  }
  ban() {}
}
```

#### Do

```jsx
class Admin extends User {
  ban() {}
}
```
