---
id: sec-py/flask-settings
title: 'Flask configuration is safe'
languages: [python]
exclude: ["**/tests/**", "**/test/**", "**/test_*.py", "**/*_test.py", "**/*_tests.py", "**/tests.py", "**/conftest.py"]
fix: suggest
fix_reason: "the reviewer confirms each flag turned on suits the deployment; a literal SECRET_KEY gets no edit (the value comes from the deployment)"
stability: preview
security: { cwe: [798, 352, 614], owasp: ["A02:2025"], severity: high }
since: 0.2.0
---

`SECRET_KEY` is not a literal, and `WTF_CSRF_ENABLED` and `SESSION_COOKIE_SECURE` are not switched off in the app configuration.

**Why:** A literal key is in the repository (CWE-798), turning off CSRF protection lets other sites submit forms as the user (CWE-352), and a cookie without `Secure` travels over plain HTTP (CWE-614).

```snipe
match:
  any:
    - all:
        - { kind: assignment }
        - { has: { field: left, regex: 'config\[\s*[''"]SECRET_KEY[''"]\s*\]$', pattern: $NAME } }
        - has:
            field: right
            kind: string
            regex: '^[rb]?("[^"]{4,}"|''[^'']{4,}'')$'
            not: { has: { kind: interpolation } }
    - all:
        - { kind: assignment }
        - has:
            field: left
            regex: 'config\[\s*[''"](WTF_CSRF_ENABLED|WTF_CSRF_CHECK_DEFAULT|SESSION_COOKIE_SECURE|SESSION_COOKIE_HTTPONLY)[''"]\s*\]$'
            pattern: $NAME
        - { has: { field: right, kind: 'false', pattern: $B } }
    - kind: call
      all:
        - { has: { field: function, regex: '\.config\.(update|from_mapping)$' } }
        - any:
            - has:
                field: arguments
                has:
                  kind: keyword_argument
                  all:
                    - { has: { field: name, regex: '^SECRET_KEY$', pattern: $NAME } }
                    - { has: { field: value, kind: string, not: { has: { kind: interpolation } } } }
            - has:
                field: arguments
                has:
                  kind: keyword_argument
                  all:
                    - { has: { field: name, regex: '^WTF_CSRF_ENABLED$', pattern: $NAME } }
                    - { has: { field: value, kind: 'false', pattern: $B } }
            - has:
                field: arguments
                has:
                  kind: keyword_argument
                  all:
                    - { has: { field: name, regex: '^SESSION_COOKIE_SECURE$', pattern: $NAME } }
                    - { has: { field: value, kind: 'false', pattern: $B } }
message:
  what: "`$NAME` is a literal key or a protection switched off"
  why: "A literal `SECRET_KEY` is in the repository and lets anyone forge sessions, turning off CSRF protection lets other sites submit forms as the user, and a cookie without `Secure` travels over plain HTTP"
  after_fix: "A switched-off flag is set to `True`, which can break local HTTP testing or forms without a token; a literal `SECRET_KEY` gets no edit because the value comes from the deployment, and the committed one must be rotated"
fix:
  - replace: { target: $B, with: 'True' }
```

## How to fix

1. `app.config["SECRET_KEY"] = os.environ["FLASK_SECRET_KEY"]`, and rotate the key that was committed.
2. Leave `WTF_CSRF_ENABLED` on; send the token with `{{ csrf_token() }}`.
3. Set `SESSION_COOKIE_SECURE`, `SESSION_COOKIE_HTTPONLY` and `SESSION_COOKIE_SAMESITE` to safe values.

## Examples

### Python

#### Don't

```py
app.config["SESSION_COOKIE_SECURE"] = False
```

#### Do

```py
app.config["SESSION_COOKIE_SECURE"] = True
```
