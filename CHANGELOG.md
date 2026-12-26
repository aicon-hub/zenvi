# Changelog

## 0.0.8 - a local model answers in the window
- The app now runs the engine: type a message, the local model streams its answer into the chat, the header shows Local, and the footer shows the engine's own tokens/s.
- Fixed while testing on a real model: llama.cpp prints a banner, a command list and the prompt echo to stdout, and all of it was landing in the chat bubble. The engine now starts streaming only after the prompt echo and skips the echo's own extra lines. Two tests cover it.

## 0.0.7 - engine trait and a first real benchmark
- `crates/zenvi-infer`: one `Engine` trait with a llama.cpp command-line backend that streams text, reads the engine's own tokens-per-second figure, and reports a missing binary, a missing model, a non-zero exit or silence as distinct errors. 10 tests pass, run against a fake engine binary so they need no model.
- `scripts/bench.sh`: runs one engine against one model, cold and three warm, and refuses to print a row when a run fails.
- First real row, from this container only: llama.cpp b13718 with Qwen2.5-0.5B Q4_K_M at 57.1 tokens/s warm. His phone and laptop are recorded as not run.

## 0.0.6 - installer stage
- `install/install.sh`: one-line Linux installer. Detects architecture, glibc and the desktop session, picks the matching build, downloads over HTTPS only, verifies the published SHA-256 before extracting, and refuses unsupported machines with the requirement it missed. 24 tests pass.
- `install/install.ps1`: the Windows equivalent, written to fail closed. Untested, no PowerShell available here.
- PLAN.md: distribution is a stage (S13) with the install rules, and the macOS app path is in the same section.

## 0.0.5 - UI shell runs on Linux
- `apps/zenvi-app`: egui/eframe shell with five pages (Chat, Memory, Tasks, Ledger, Settings) and a bottom bar. It builds and runs on Linux; the pages are empty placeholders.
- Audit gained a real licence check: every crate's declared licence must be on the allow-list, and the run fails otherwise. The list now includes BSL-1.0 and Unicode-3.0 after reading them.
- 39 tests pass. Nothing on Android or Windows yet, and no inference engine.

## 0.0.4 - plan v4 and the ledger's unknown state
- PLAN.md rewritten for the GPL-3.0 decision and the global-app answer: licence compatibility per dependency, first-run language/name/country/mode, right-to-left support, per-language Tested or Beta marks, per-country grid data, and no hardcoded tariff or number format.
- Ledger reworked: a figure is either known or unknown with a reason, money carries the user's currency and locale grouping, and negative savings keep their sign. 16 tests pass, up from 11.
- Added the GPL-3.0 licence text.

## 0.0.3 - S0 skeleton and gates
- Rust workspace created (`zenvi-core`), `scripts/test.sh` and `scripts/security-audit.sh` in place and green.
- Green Ledger arithmetic implemented as pure functions with 11 tests, including the negative-saving cases and the unit conversions. Hand-checked cases in `tests/ledger_cases.md`.
- No UI, no inference engine and no APK yet.

## 0.0.2 - plan v3 (shared Rust core)
- PLAN.md rewritten for the third brief: shared Rust core, one egui UI on Android/Linux/Windows.
- Added: mistral.rs vs llama.cpp benchmark method with a fixed decision rule and an empty results table, smart router, teach once, device mesh, Green Ledger with formulas, units, sources and negative-saving rules.
- Added: licence and source record for every option considered, and the rejected options with reasons.
- Removed: the WebView + Electron scaffolding from plan v2 (dead after the brief change). No application code has been written yet.

## 0.0.1 - plan
- Repository created. First PLAN.md (WebView + Electron plan). Superseded by 0.0.2.
