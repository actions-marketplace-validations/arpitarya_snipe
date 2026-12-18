---
type: Handoff
name: W-208
description: "Arpit, 2026-12-18 (voice docket): publish the four data packages — browsers, polyfills, confusables, python-deprecations — on PyPI and npm. Split from W-142."
item: W-208
filed: 2026-12-18
filed_by: "Arpit (Cowork voice, Opus 5.5)"
updated: 2026-12-18
updated_by: "Cowork (Opus 5.5)"
ball: agent
---

# W-208 — Publish the four data packages

## At a glance

| step | what we do | what it gives us | state |
|---|---|---|---|
| 1 | Agent: build each `data-packages/<name>` as a PyPI wheel (`snipelint-data-<name>`) and an npm tarball (`@snipelint/data-<name>`) in `scripts/package.py`, and upload them in `publish.yml` (a tier before the packs that read them) | a release can carry them | ⏳ |
| 2 | Arpit: add the four PyPI pending publishers (owner `arpitarya`, repository `snipe`, workflow `publish.yml`, environment `pypi`) and publish the four npm names once by hand with their trusted publishers, as [RELEASING.md](../../RELEASING.md) says for a new name | `publish.yml` may create and update them | 🔴 Arpit, after step 1 |
| 3 | The next release publishes all eight; CI creates the PyPI ones one at a time (ruled 2026-12-10) | the tables are installable | ⏳ |

**Arpit, 2026-12-18 (voice docket, Cowork):** *"go with the recommendation."* — on closing W-142 and filing the data packages separately.

**Model:** Opus for step 1; Arpit for step 2.

## Goal

The four data packages [L6](../../records/0008_LAW-6-python-and-node-packages.md) decision 15 names are live on both registries at the release's version.

## Definition of done

| DoD | what | state |
|---|---|---|
| 1 · built | `package.py` builds all eight; `publish.yml` uploads them; `actionlint` clean | ⏳ |
| 2 · names | four PyPI pending publishers and four npm trusted publishers | ⏳ |
| 3 · live | `snipelint-data-<name>` and `@snipelint/data-<name>` at the release version, for all four | ⏳ |

## Blockers

None to start step 1. Checked 2026-12-18: `data-packages/` holds `browsers`, `confusables`, `polyfills`, `python-deprecations`; neither `scripts/package.py` nor `publish.yml` names them; none is on PyPI or npm.

## Record affected

[L6](../../records/0008_LAW-6-python-and-node-packages.md) decision 15 · [SR-PACKAGES](../../records/0107_packages.md) · RELEASING.md.

## Hazards

- A pending publisher reserves nothing; bind close to the release.
- `data-airflow` is not built (BACKLOG B-081); it is not in this item.

## Reference

[W-142](../../archive/open/W-142-framework-pack-names.md) (closed; the names were filed there) · W-166, W-175, W-182, W-187 (the packages' builds)
