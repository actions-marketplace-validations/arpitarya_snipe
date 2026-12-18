---
id: js/aws-sagemaker-unencrypted-notebook
title: "SageMaker notebooks are encrypted"
languages: [javascript, jsx, typescript, tsx]
fix: manual
fix_reason: "a KMS key has its own cost and policy"
fix_exception: security
stability: preview
ported_from: [eslint-plugin-sonarjs/aws-sagemaker-unencrypted-notebook]
since: 0.5.0
---

An AWS CDK `CfnNotebookInstance` is created with a `kmsKeyId`.

**Why:** Without one, the notebook's storage volume is not encrypted with a key the account controls.

```snipe
match:
  kind: new_expression
  has: { field: constructor, pattern: $C, regex: '(^|\.)CfnNotebookInstance$' }
  not:
    has:
      field: arguments
      any:
        - has: { kind: object, has: { kind: pair, has: { field: key, regex: '^["'']?kmsKeyId["'']?$' } } }
        - has: { kind: spread_element }
        - has: { kind: identifier, nthChild: 3 }
message:
  what: "`new $C(...)` creates a notebook without a `kmsKeyId`"
  why: "Without a customer KMS key the notebook's storage volume is not encrypted with a key the account controls, so you cannot restrict or revoke access to the data through the key"
  after_fix: "You must pass `kmsKeyId` with the key that should encrypt the volume; the key has its own cost and policy, and changing it on an existing notebook replaces its volume"
```

## How to fix

1. Pass `kmsKeyId` with the key that should encrypt the notebook's volume.

## Examples

### JavaScript

#### Don't

```js
new sagemaker.CfnNotebookInstance(this, "Nb", { instanceType: "ml.t3.medium", roleArn });
```

#### Do

```js
new sagemaker.CfnNotebookInstance(this, "Nb", { instanceType: "ml.t3.medium", roleArn, kmsKeyId: key.keyId });
```


### JSX

#### Don't

```jsx
new sagemaker.CfnNotebookInstance(this, "Nb", { instanceType: "ml.t3.medium", roleArn });
```

#### Do

```jsx
new sagemaker.CfnNotebookInstance(this, "Nb", { instanceType: "ml.t3.medium", roleArn, kmsKeyId: key.keyId });
```


### TypeScript

#### Don't

```ts
new sagemaker.CfnNotebookInstance(this, "Nb", { instanceType: "ml.t3.medium", roleArn });
```

#### Do

```ts
new sagemaker.CfnNotebookInstance(this, "Nb", { instanceType: "ml.t3.medium", roleArn, kmsKeyId: key.keyId });
```


### TSX

#### Don't

```tsx
new sagemaker.CfnNotebookInstance(this, "Nb", { instanceType: "ml.t3.medium", roleArn });
```

#### Do

```tsx
new sagemaker.CfnNotebookInstance(this, "Nb", { instanceType: "ml.t3.medium", roleArn, kmsKeyId: key.keyId });
```
