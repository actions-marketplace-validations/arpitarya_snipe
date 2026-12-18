---
id: airflow/airflow3-dag-dynamic-value
title: "No changing values in a DAG's arguments"
languages: [python]
fix: manual
fix_reason: "the fixed value is the author's"
fix_exception: value
stability: preview
ported_from: [ruff/AIR304]
since: 0.5.0
---

A DAG's `start_date` and similar arguments are not computed from the current time.

**Why:** The file is parsed again and again; a `start_date` of `datetime.now()` moves each time, so the DAG never runs as scheduled.

```snipe
match:
  kind: keyword_argument
  all:
  - has: {field: name, regex: ^(start_date|end_date|dag_id|schedule)$}
  - has: {field: value, regex: '(datetime\.)?(now|utcnow|today)\(\)|pendulum\.(now|today)\('}
  - inside:
      kind: call
      stopBy: end
      has: {field: function, regex: '^(airflow\.)?(DAG|dag)$'}
  - inside:
      kind: module
      stopBy: end
      has:
        any:
        - {kind: import_statement}
        - {kind: import_from_statement}
        regex: ^(import|from)\s+airflow\b
message:
  what: "The DAG argument `$$MATCH` is computed from the current time"
  why: "The scheduler parses the file again and again, so a `now()` value is different on every parse; the DAG's start moves forward each time and it never reaches the run it was meant to start"
  after_fix: "A fixed date such as `pendulum.datetime(2026, 1, 1, tz='UTC')` makes the schedule stable; you pick the date, and runs are then planned from it, which may mean catching up on earlier intervals"
```

## How to fix

1. Use a fixed date, for example `pendulum.datetime(2026, 1, 1, tz='UTC')`.

## Examples

### Python

#### Don't

```python
from airflow import DAG
from datetime import datetime
with DAG(dag_id='etl', start_date=datetime.now(), schedule='@daily'):
    pass
```

#### Do

```python
from airflow import DAG
from datetime import datetime
with DAG(dag_id='etl', start_date=datetime(2026, 1, 1), schedule='@daily'):
    pass
```
