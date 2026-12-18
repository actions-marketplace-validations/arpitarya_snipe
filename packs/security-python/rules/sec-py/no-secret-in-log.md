---
id: sec-py/no-secret-in-log
title: 'Secrets are not logged'
languages: [python]
fix: suggest
fix_reason: "the reviewer confirms a redacted argument loses nothing the log needs; a keyword argument (`password=...`) gets no edit"
stability: preview
security: { cwe: [532], owasp: ["A09:2025"], severity: medium }
since: 0.2.0
---

A value named `password`, `token` or `secret` is not written to a log.

**Why:** Logs are kept longer and read by more people than the secret was meant for (CWE-532).

```snipe
match:
  all:
    - { kind: call }
    - has:
        field: function
        regex: '^((logger|logging|log|self\.logger|self\.log|app\.logger)\.(debug|info|warning|warn|error|exception|critical|log)|print)$'
        pattern: $FN
    - has:
        field: arguments
        has:
          regex: '(?i)(pass(word|wd)?|secret|token|api_?key|auth|otp|nonce|salt|session_?id|csrf|reset_?code|verification_?code)'
          any:
            - { kind: identifier, pattern: $S }
            - { kind: attribute, pattern: $S }
            - { kind: subscript, pattern: $S }
            - { kind: string, has: { kind: interpolation }, pattern: $S }
            - { kind: keyword_argument }
message:
  what: "`$FN` writes a value named like a secret to the log"
  why: "Logs are kept longer and read by more people than the secret was meant for, so a password or token in one is exposed to all of them (CWE-532)"
  after_fix: "The argument is replaced with `\"[REDACTED]\"`, so the log loses the value; a keyword argument such as `password=...` gets no edit and must be removed by hand"
fix:
  - replace: { target: $S, with: '"[REDACTED]"' }
```

## How to fix

1. Remove the value from the message.
2. Log an id or `"set"/"missing"`, or a masked form such as the last four characters.

## Examples

### Python

#### Don't

```py
logger.info("login with password %s", password)
```

#### Fixed

```py
logger.info("login with password %s", "[REDACTED]")
```

#### Do

```py
logger.info("login for user %s", username)
```
