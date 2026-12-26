# Changelog

## 0.0.3 — S0 skeleton and gates
- Rust workspace created (`zenvi-core`), `scripts/test.sh` and `scripts/security-audit.sh` in place and green.
- Green Ledger arithmetic implemented as pure functions with 11 tests, including the negative-saving cases and the unit conversions. Hand-checked cases in `tests/ledger_cases.md`.
- No UI, no inference engine and no APK yet.

## 0.0.2 — plan v3 (shared Rust core)
- PLAN.md rewritten for the third brief: shared Rust core, one egui UI on Android/Linux/Windows.
- Added: mistral.rs vs llama.cpp benchmark method with a fixed decision rule and an empty results table, smart router, teach once, device mesh, Green Ledger with formulas, units, sources and negative-saving rules.
- Added: licence and source record for every option considered, and the rejected options with reasons.
- Removed: the WebView + Electron scaffolding from plan v2 (dead after the brief change). No application code has been written yet.

## 0.0.1 — plan
- Repository created. First PLAN.md (WebView + Electron plan). Superseded by 0.0.2.
