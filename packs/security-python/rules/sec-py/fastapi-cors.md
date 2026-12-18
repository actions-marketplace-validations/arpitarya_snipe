---
id: sec-py/fastapi-cors
title: 'CORS does not allow every origin with credentials'
languages: [python]
fix: manual
fix_reason: "the list of trusted origins is the application's own"
fix_exception: value
stability: preview
security: { cwe: [942], owasp: ["A02:2025"], severity: high }
since: 0.2.0
---

`CORSMiddleware` is not given `allow_origins=["*"]` together with `allow_credentials=True`.

**Why:** Any site can then make authenticated requests as the user and read the answers (CWE-942).

```snipe
match:
  any:
    - all:
        - { kind: call }
        - { has: { field: function, regex: '^(CORSMiddleware|.*\.add_middleware)$', pattern: $FN } }
        - { has: { field: arguments, regex: 'allow_origins\s*=\s*\[\s*[''"]\*[''"]\s*\]' } }
        - { has: { field: arguments, regex: 'allow_credentials\s*=\s*True' } }
message:
  what: "`$FN` allows every origin together with credentials"
  why: "Any website can then make authenticated requests as the logged-in user from their browser and read the answers (CWE-942)"
  after_fix: "Listing the trusted origins limits cross-site calls to those sites; you choose the origins, and a front end on an unlisted origin will be refused"
```

## How to fix

1. List the origins: `allow_origins=["https://app.example.com"]`.
2. If the API needs no cookies, set `allow_credentials=False` and keep `*`.

## Examples

### Python

#### Don't

```py
app.add_middleware(CORSMiddleware, allow_origins=["*"], allow_credentials=True)
```

#### Do

```py
app.add_middleware(CORSMiddleware, allow_origins=["https://app.example.com"], allow_credentials=True)
```
