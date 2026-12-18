---
id: js/no-debug-commands-in-ui-tests
title: "No pause or debug command left in a UI test"
languages: [javascript, jsx, typescript, tsx]
fix: auto
fix_reason: "Deletes a debugging aid put there on purpose while debugging, so save and the agent hook leave it for snipe fix."
on_edit: false
stability: preview
ported_from: [eslint-plugin-sonarjs/no-debug-commands-in-ui-tests]
since: 0.5.0
---

A Cypress test does not call `cy.pause()` or `cy.debug()`, and a Playwright test does not `await page.pause()`.

**Why:** They stop the run for a person to step through, so a suite that has one hangs in CI.

```snipe
match:
  kind: expression_statement
  any:
    - pattern: "cy.pause();"
    - pattern: "cy.debug();"
    - pattern: "await page.pause();"
message:
  what: "`$$MATCH` is a pause or debug command left in a UI test"
  why: "`cy.pause()`, `cy.debug()` and `page.pause()` stop the run so a person can step through it, so a suite that still has one hangs in CI"
  after_fix: "The line is deleted, so the test runs through unattended; layout only apart from no longer pausing, and nothing else in the test changes"
fix:
  - remove
```

## Examples

### JavaScript

#### Don't

```js
cy.visit("/");
cy.pause();
cy.get("button").click();
```

#### Do

```js
cy.visit("/");
cy.get("button").click();
```


### JSX

#### Don't

```jsx
cy.visit("/");
cy.pause();
cy.get("button").click();
```

#### Do

```jsx
cy.visit("/");
cy.get("button").click();
```


### TypeScript

#### Don't

```ts
cy.visit("/");
cy.pause();
cy.get("button").click();
```

#### Do

```ts
cy.visit("/");
cy.get("button").click();
```


### TSX

#### Don't

```tsx
cy.visit("/");
cy.pause();
cy.get("button").click();
```

#### Do

```tsx
cy.visit("/");
cy.get("button").click();
```
