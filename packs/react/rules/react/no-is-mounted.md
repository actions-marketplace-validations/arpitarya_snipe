---
id: react/no-is-mounted
title: "No this.isMounted()"
languages: [javascript, jsx, tsx]
fix: suggest
fix_reason: "a guard with only a block of statements and no else is dropped, keeping the block (a setState after unmount is a no-op); the reviewer confirms the callback needs no cancellation instead"
stability: preview
ported_from: [eslint-plugin-react/no-is-mounted]
since: 0.1.0
---

Code doesn't call `this.isMounted()`.

**Why:** `isMounted` hides leaks: a callback that outlives the component should be cancelled
instead.

```snipe
match:
  any:
    - pattern: this.isMounted()
      inside:
        stopBy: end
        all:
          - pattern: $IF
          - pattern: 'if (this.isMounted()) { $$$B }'
    - pattern: this.isMounted()
message:
  what: "`$$MATCH` asks whether the component is still mounted"
  why: "`isMounted` hides leaks: a callback that outlives the component should be cancelled instead of guarded, and the method is gone from ES6 classes so it throws"
  after_fix: "A guard `if (this.isMounted()) { … }` is dropped and its block kept, so the update runs unconditionally (a `setState` after unmount is a no-op, but confirm the callback needs nothing else); you also cancel pending work in `componentWillUnmount`"
fix:
  - replace: {target: $IF, with: '$$$B'}
```

## How to fix

1. Cancel pending work in `componentWillUnmount`.
2. Remove the `isMounted` check.

## Examples

### JavaScript

#### Don't

```js
class A extends React.Component {
  done() {
    if (this.isMounted()) {
      this.setState({ ok: true });
    }
  }
}
```

#### Fixed

```js
class A extends React.Component {
  done() {
    this.setState({ ok: true });
  }
}
```

#### Do

```js
class A extends React.Component {
  componentWillUnmount() {
    this.request.cancel();
  }
  done() {
    this.setState({ ok: true });
  }
}
```

### JSX

#### Don't

```jsx
class A extends React.Component {
  done() {
    if (this.isMounted()) {
      this.setState({ ok: true });
    }
  }
}
```

#### Fixed

```jsx
class A extends React.Component {
  done() {
    this.setState({ ok: true });
  }
}
```

#### Do

```jsx
class A extends React.Component {
  componentWillUnmount() {
    this.request.cancel();
  }
  done() {
    this.setState({ ok: true });
  }
}
```

### TSX

#### Don't

```tsx
class A extends React.Component {
  done() {
    if (this.isMounted()) {
      this.setState({ ok: true });
    }
  }
}
```

#### Fixed

```tsx
class A extends React.Component {
  done() {
    this.setState({ ok: true });
  }
}
```

#### Do

```tsx
class A extends React.Component {
  componentWillUnmount() {
    this.request.cancel();
  }
  done() {
    this.setState({ ok: true });
  }
}
```
