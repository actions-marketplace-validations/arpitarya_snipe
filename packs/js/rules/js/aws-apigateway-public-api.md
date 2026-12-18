---
id: js/aws-apigateway-public-api
title: "API Gateway methods require authorisation"
languages: [javascript, jsx, typescript, tsx]
fix: manual
fix_reason: "whether the endpoint is meant to be public is the owner's call"
fix_exception: security
stability: preview
ported_from: [eslint-plugin-sonarjs/aws-apigateway-public-api]
since: 0.5.0
---

An AWS CDK API Gateway method is not given `AuthorizationType.NONE`.

**Why:** An unauthenticated endpoint is callable by anyone who finds it.

```snipe
match:
  kind: pair
  has:
    field: key
    regex: ^["']?(authorizationType)["']?$
  all:
  - has:
      field: value
      regex: AuthorizationType\.NONE$|^.NONE.$
message:
  what: "`$$MATCH` leaves this API Gateway method open to anyone"
  why: "With `AuthorizationType.NONE` the method needs no credentials, so anyone who finds the URL can call it and reach whatever sits behind it"
  after_fix: "You must choose an authorizer (IAM, Cognito, a Lambda authorizer) or confirm the endpoint is meant to be public; after that, unauthenticated calls are rejected"
```

## How to fix

1. Set the property to its secure value, or remove it to take the secure default, and confirm nothing relies on the open setting.

## Examples

### JavaScript

#### Don't

```js
api.root.addMethod("GET", integration, { authorizationType: apigateway.AuthorizationType.NONE });
```

#### Do

```js
api.root.addMethod("GET", integration, { authorizationType: apigateway.AuthorizationType.IAM });
```

### JSX

#### Don't

```jsx
api.root.addMethod("GET", integration, { authorizationType: apigateway.AuthorizationType.NONE });
```

#### Do

```jsx
api.root.addMethod("GET", integration, { authorizationType: apigateway.AuthorizationType.IAM });
```

### TypeScript

#### Don't

```ts
api.root.addMethod("GET", integration, { authorizationType: apigateway.AuthorizationType.NONE });
```

#### Do

```ts
api.root.addMethod("GET", integration, { authorizationType: apigateway.AuthorizationType.IAM });
```

### TSX

#### Don't

```tsx
api.root.addMethod("GET", integration, { authorizationType: apigateway.AuthorizationType.NONE });
```

#### Do

```tsx
api.root.addMethod("GET", integration, { authorizationType: apigateway.AuthorizationType.IAM });
```
