# Audit log

## 2026-12-26 — S0 audit run
- `scripts/security-audit.sh`: PASSED — no secrets in the tree, no key material committed, no socket opened outside `zenvi-core::net`, dependency metadata readable. Android manifest checks not applicable (no platform layer yet).
- `scripts/test.sh`: PASSED — 11 tests, 0 failures.
- Dependencies: none yet beyond the standard library, so there is no third-party licence to record.

One entry per audit run, including failures. Nothing is marked passing without a run.

## 2026-12-26 — plan v3
- No code, no dependencies, no APK yet. Security audit not applicable.
- Licence record started in PLAN.md §3; each crate's licence will be recorded here at the pinned version when it is added.

## 2026-12-26 — repository created
- Empty repository, no code. Not applicable.
