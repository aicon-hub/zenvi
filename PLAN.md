# Zenvi — build plan (v3, shared Rust core)

Zenvi is a private, local-first AI assistant for Android, Linux and Windows, built as a **shared Rust core** with one Rust UI that runs on all three platforms.

This replaces the earlier WebView/Electron plan. That plan is dead: it is listed in §9 as a rejected option with the reason.

Status: **plan only.** No application code yet, no build, no benchmark numbers. Every number in this document that is not yet measured says so.

---

## 1. The brief, restated

**Core**
- Shared Rust core across Android, Linux, Windows.
- Benchmark **mistral.rs** against **llama.cpp** on the user's devices, then choose.
- Quantized, memory-mapped models, recommended by available RAM.
- Auto-detect CPU / GPU / NPU. **Eco, Balanced, Max** modes with heat and battery limits.
- Optional cloud mode with the user's own API key, never used without permission.
- Real-time voice, memory, tasks, documents, permissioned skills.
- GitHub and browser agent; ask before any irreversible action; the user enters passwords themselves.
- No telemetry, ads or Google SDKs; data encrypted.

**What makes it different**
- **Smart router**: rules or a tiny model first, bigger models only when needed.
- **Teach once**: save a successful task as a reviewable workflow and replay it with little or no model use.
- **Device mesh**: the phone securely borrows the laptop's model.
- **Green Ledger** in Settings (daily / monthly / total): electricity (Wh), water (litres), money (₹), each as cloud estimate minus measured local use, with user-set ₹/unit, API price and exchange rate, formulas and sources visible, estimates labelled, negative savings shown honestly.

**Quality**: build in stages; every change passes tests and a security audit; never claim untested results.

---

## 2. Architecture

```
zenvi/
  crates/
    zenvi-core/     domain: memory, tasks, notes, reminders, skills, router, workflows,
                    request log, green ledger, model catalogue, device mesh client
    zenvi-infer/    engine abstraction + backends: llama.cpp, mistral.rs (one API, two impls)
    zenvi-voice/    STT + TTS abstraction (sherpa-onnx, Piper), barge-in
    zenvi-agent/    GitHub tool, browser tool, confirmation gate, data-vs-instructions guard
    zenvi-store/    encrypted local store (SQLite + AEAD), export/delete, key handling
  apps/
    zenvi-app/      the UI (egui/eframe) — one UI, Android + Linux + Windows
  platforms/
    android/        JNI glue: Keystore, notifications, alarms, permissions, file picker,
                    battery/thermal sensors, asset bundling
    desktop/        Linux + Windows: tray, notifications, files, power sensors
  scripts/          build-linux.sh, build-windows.sh, build-android.sh,
                    test.sh, security-audit.sh, bench.sh
  tests/            unit + integration tests, injection tests, ledger arithmetic tests
  PLAN.md README.md CHANGELOG.md AUDIT.md SECURITY.md
```

Rules the code keeps:

1. **One core, thin platforms.** Platform crates only expose capabilities (secrets, sensors, notifications, files, model runtime). No product logic outside `zenvi-core`.
2. **One network gateway.** All HTTP goes through `zenvi-core::net`, which writes host, purpose, bytes, model and local/cloud into the request log. Nothing else may open a socket.
3. **Local by default.** A conversation is bound to a model. Cloud is opt-in per model, and the UI header always shows `Local` or `Cloud`.
4. **Secrets never in the repo, the log or the UI.** Android Keystore (AES-GCM) via JNI; on desktop, OS keychain (`keyring` crate) with a passphrase fallback.
5. **Confirmations are structural.** Any tool that sends, posts, buys, deletes, pushes or merges returns a confirmation object; the executor refuses to run it without a user approval token.
6. **External content is data.** Web and file content enters the prompt inside a delimited data block marked untrusted; the tool loop refuses instructions found there.

---

## 3. Research: options, licences, sources, and what was chosen

All licences were read from the project's own repository (LICENSE file or docs) on 2026-12-26.

### 3.1 UI framework

| Option | Licence | Verdict |
| --- | --- | --- |
| **egui / eframe** (chosen) | MIT or Apache-2.0, dual ([emilk/egui](https://github.com/emilk/egui), LICENSE-MIT read) | One immediate-mode Rust UI, same code on Android (winit + android-activity), Linux and Windows. No web view, no JS bridge, no second language. Cost: it does not look like a native toolkit by default, so the design work is ours; accessibility needs work. |
| iced | MIT ([iced-rs/iced](https://github.com/iced-rs/iced)) | Rejected for now: nicer retained-mode API, but its Android backend is less travelled than egui's; revisit if egui's rendering limits us. |
| Slint | Triple-licensed: GPLv3 / royalty-free-with-attribution / commercial ([slint-ui/slint LICENSE.md](https://github.com/slint-ui/slint/blob/master/LICENSE.md)) | Rejected. The royalty-free tier carries attribution obligations and the GPLv3 tier would force the whole app to GPLv3; a commercial licence is a cost decision that is the user's, not mine. |
| Tauri v2 | MIT / Apache-2.0 ([v2.tauri.app](https://v2.tauri.app/)) | Rejected: needs a system webview and webkit2gtk development libraries; no verifiable Linux build here, and the brief now asks for a shared *Rust* core rather than a web UI over Rust. |
| Flutter | BSD-3-Clause ([flutter/flutter](https://github.com/flutter/flutter)) | Rejected: not a Rust core, and neither its Android nor its Linux desktop build can be produced and verified in this workspace. |
| Kotlin Multiplatform + Compose | Apache-2.0 | Rejected: not Rust; Gradle-only Android build; no verifiable desktop build here. |
| **WebView (Android) + Electron (desktop)** — the previous plan | MIT ([electron/electron](https://github.com/electron/electron)) | **Rejected by the new brief**: it is not a shared Rust core, the UI logic would be JavaScript, and it would need a JS↔Rust bridge on top. |

### 3.2 Inference engines (to be benchmarked, not assumed)

| Engine | Licence | Role |
| --- | --- | --- |
| **llama.cpp** | MIT ([ggml-org/llama.cpp](https://github.com/ggml-org/llama.cpp)) | Candidate A. GGUF, mmap loading, CPU SIMD everywhere, prebuilt Linux/Windows binaries, well-trodden Android JNI path. |
| **mistral.rs** | MIT ([EricLBuehler/mistral.rs](https://github.com/EricLBuehler/mistral.rs), LICENSE read) | Candidate B. Pure-Rust engine, native to the core, no C++ build in the app; less proven on Android arm64. |

Choice is made by the benchmark in §6, not by preference. If both pass, the deciding factors are tokens/s on his two devices, cold-start and RAM under mmap, and how much C++ build surface each adds to the Android build.

Rejected as the bundled engine: **Ollama** (MIT) — a separate daemon with its own store and port, which makes the local/cloud label and the request log unreliable; kept as an optional "my own Ollama server" endpoint. **MediaPipe LLM Inference** — Google SDK, excluded by his rule. **MLC-LLM** (Apache-2.0) — heavier toolchain, GPU-specific builds. **ExecuTorch** (BSD) — thin GGUF ecosystem.

Model weights: **Qwen2.5 / Qwen3 GGUF are Apache-2.0** ([licence file](https://huggingface.co/Qwen/Qwen2.5-1.5B-Instruct-GGUF/blob/main/LICENSE)), so they are the default family. Gemma and Llama weights carry their own licences with use restrictions; they are offered only after the user accepts those terms in-app.

### 3.3 Voice

| Piece | Licence | Verdict |
| --- | --- | --- |
| **sherpa-onnx** (STT) | Apache-2.0 ([k2-fsa/sherpa-onnx](https://github.com/k2-fsa/sherpa-onnx)) | Chosen: offline, multilingual, has Malayalam models, Rust bindings available. |
| whisper.cpp | MIT ([ggml-org/whisper.cpp](https://github.com/ggml-org/whisper.cpp)) | Alternative accuracy-first engine, selectable per device. |
| **Piper** (TTS) | MIT ([rhasspy/piper](https://github.com/rhasspy/piper)); Malayalam voices in [rhasspy/piper-voices ml_IN](https://huggingface.co/rhasspy/piper-voices/tree/v1.0.0/ml/ml_IN) | Chosen: offline, small, has ml_IN voices. |
| Android `SpeechRecognizer` / `TextToSpeech` | platform | Optional fallback only and clearly labelled, because on most phones that service is Google's, which his no-Google rule excludes. |

### 3.4 Agent tools

| Piece | Licence | Verdict |
| --- | --- | --- |
| GitHub REST API | service | Direct HTTPS with a user-supplied fine-grained token scoped to one repo, short expiry, deleted after use. |
| Browser automation | — | Two candidates, decided at M4: **Playwright** Apache-2.0 ([microsoft/playwright](https://github.com/microsoft/playwright)) driven as a sidecar, or a Rust CDP client (licence to be read before use). The browser runs on a dedicated profile; the user types passwords and OTPs; the agent never receives them. |

### 3.5 Rust crates expected (each licence read before it is added)

`eframe`/`egui` (MIT/Apache-2.0), `serde` (MIT/Apache-2.0), `tokio` (MIT), `rusqlite` (MIT), `ring`/`aes-gcm` (Apache-2.0/MIT), `snow` for Noise (MIT/Apache-2.0), `keyring` (MIT/Apache-2.0), `sherpa-rs` (Apache-2.0), `piper-rs` (MIT). Each is recorded in `AUDIT.md` with its licence at the version pinned, and `scripts/security-audit.sh` fails on an unrecorded or copyleft dependency.

---

## 4. The four differentiators, concretely

### 4.1 Smart router
Every turn is classified by a rule pass (greetings, reminders, arithmetic on stored data, settings, navigation), then by a tiny local model (≤0.5 B), and only then by the primary model. The decision, its reason and the model used are shown under the reply and written to the request log. A router that escalates too often is a bug, and the ledger will show it as local cost.

### 4.2 Teach once
A completed task can be saved as a workflow: ordered steps, tool calls with arguments, slot definitions for the parts that change ("the date", "the file"). Replay runs the steps without a model; a step that fails falls back to the model with the workflow as context. Workflows are reviewed before saving, and every replay of a mutating step still hits the confirmation gate.

### 4.3 Device mesh
The phone asks the laptop for inference over a paired, encrypted channel: Noise handshake, pairing by a one-time code shown on both screens, both sides approve, keys pinned after first use. The request log shows `Local (laptop)`. If the laptop is unreachable, the phone falls back to its own model, and never to cloud without permission.

### 4.4 Green Ledger
Shown in Settings with day / month / all-time totals. Every figure is `cloud estimate − local use`, and every figure is labelled either **measured** or **estimated**.

Definitions (all displayed in the app next to the numbers):

| Value | Formula | Source of the inputs |
| --- | --- | --- |
| Local energy, Android | `Wh = ∫ battery_current × battery_voltage dt / 3600`, sampled during the run | `BatteryManager` counters on the device; **measured** where the device exposes current, otherwise a per-device power model and labelled **estimated** |
| Local energy, desktop | `Wh = avg_package_power_W × seconds / 3600` | RAPL / hwmon counters where readable; otherwise CPU TDP × utilisation, labelled **estimated** |
| Cloud energy estimate | `Wh = (output_tokens ÷ tokens_per_second_on_server) × server_power_W ÷ 3600 × PUE` | `server_power_W` and `PUE` are editable constants, each with a URL and a date in the app's sources table |
| Electricity saving | `cloud_energy_estimate_Wh − local_energy_Wh` | may be negative; shown with a minus sign, never clamped |
| Water, cloud estimate | `litres = cloud_energy_kWh × datacentre_water_L_per_kWh` | sourced constant, editable |
| Water, local estimate | `litres = local_energy_kWh × grid_water_L_per_kWh` | includes generation cooling; sourced constant, editable |
| Water saving | `cloud_water_estimate − local_water_estimate` | may be negative |
| Cloud cost | `₹ = (input_tokens ÷ 1e6 × price_in) + (output_tokens ÷ 1e6 × price_out)`, converted at the user's exchange rate | user's API price and rate |
| Local electricity cost | `₹ = local_energy_kWh × ₹_per_kWh` (1 unit = 1 kWh) | user's tariff |
| Money saving | `cloud_cost − local_cost` | may be negative |

Rules the implementation must keep, and the tests that enforce them:

- Every tile shows its formula, its inputs, and whether the number is measured or estimated.
- A negative saving renders as a negative number with its own colour; it is never hidden, floored at zero, or shown as a saving.
- The ledger never mixes measured and estimated values without saying which is which.
- `tests/ledger.rs` covers: zero tokens, cloud cheaper than local, local cheaper than cloud, missing sensor data, unit conversion (Wh↔kWh, ₹/unit), and a hand-computed case checked against a spreadsheet in `tests/ledger_cases.md`.

---

## 5. Platform support and what each one gets

| | Android 8+ (his Redmi Note 13 5G, Android 15, 6 GB) | Linux x86_64 (his Fedora / openSUSE) | Windows x86_64 |
| --- | --- | --- | --- |
| Local models | arm64 CPU, 1–3 B Q4 realistic | CPU, up to 7–8 B Q4 | CPU, same as Linux |
| GPU / NPU | Vulkan/OpenCL where available, NNAPI/QNN evaluated at M2 | Vulkan where available | Vulkan/DirectML evaluated |
| Voice | offline STT + TTS | offline STT + TTS | offline STT + TTS |
| Background reminders | AlarmManager + notifications | tray notification while running | toast/tray while running |
| Device mesh | client (borrows laptop model) | host | host |
| Verified where | buildable here, install/run by him | buildable and runnable here | **cross-compiled only, not run** |

macOS is out of scope in this brief; if the Rust UI builds for it later, it will be marked unverified rather than listed as supported.

---

## 6. Benchmark: mistral.rs vs llama.cpp

**Method.** `scripts/bench.sh` runs both engines on the same GGUF file, same prompt set, same context, same thread count, three warm runs and one cold run each, and records:

`engine, engine version, device, OS, CPU/GPU, model file, quantisation, file size, RAM before/peak, prompt tokens, generated tokens, tokens/s, time-to-first-token, cold-start ms, energy Wh (where measurable), date, command`

**Results table**

| Device | Engine | Model | Quant | Tokens/s | TTFT | RAM peak | Date |
| --- | --- | --- | --- | --- | --- | --- | --- |
| *not run yet* | | | | | | | |

The table stays empty until a run exists. A number without a device, a model file and the command behind it does not go in — including numbers copied from other people's benchmarks.

**What can be measured from here**: this Linux x86_64 machine (a container, not his laptop). Those numbers will be labelled "container, x86_64" and will not be presented as his Fedora laptop. **His phone and his Fedora laptop must run `scripts/bench.sh` themselves**; the app will have a "Run benchmark" screen that produces the same table on-device and can export it.

**Decision rule, fixed before the numbers arrive** so the result is not fitted afterwards: choose the engine that wins tokens/s on his phone, provided it is within 20 % on the laptop and its Android build stays reproducible from `scripts/build-android.sh`. If mistral.rs loses on the phone, llama.cpp is the engine and mistral.rs stays available behind the engine trait.

---

## 7. Stages

| # | Stage | Proof it is done |
| --- | --- | --- |
| S0 | Repo, plan, Rust workspace skeleton, `test.sh` + `security-audit.sh` green, licence inventory | scripts run, empty app builds on Linux |
| S1 | Core: store (encrypted SQLite), memory, tasks, notes, reminders, request log, settings, themes, en/ml strings, egui UI shell | Linux build runs; tests pass; screenshot |
| S2 | Inference: engine trait + llama.cpp backend, model catalogue, RAM recommendation, download/delete, streaming, local/cloud label | a local model answers offline on Linux, then on his phone |
| S3 | Benchmark stage: `bench.sh` + in-app benchmark screen; engine choice recorded in PLAN.md with the real table | table filled with device-labelled numbers |
| S4 | Android: JNI platform layer, Keystore, notifications, alarms, permissions, sensors, APK | **base APK installs and runs on his phone** |
| S5 | Voice: sherpa-onnx STT + Piper TTS, barge-in, en + ml test screen | recorded tests on his phone and on Linux |
| S6 | Router + Teach once | router decisions visible and logged; a saved workflow replays without a model |
| S7 | Documents and images; GitHub skill; browser skill with confirmation gate | a real PR opened on a test repo with his approval |
| S8 | Device mesh (phone ↔ laptop) | pairing tested phone ↔ Linux laptop |
| S9 | Green Ledger with sourced constants, formulas, tests | hand-checkable arithmetic in the app and in `tests/ledger_cases.md` |
| S10 | Windows build | cross-compiled, **unverified until someone runs it** |

---

## 8. Build, test, audit gates

Every change, before commit:

1. `scripts/test.sh` — `cargo test` for every crate, plus the ledger cases and the injection tests.
2. `scripts/security-audit.sh` — secret scan (`sk-`, `github_pat_`, `AIza`, private keys), dependency + licence inventory (`cargo metadata` + a checked-in allow-list), network-call inventory (only `zenvi-core::net` may open sockets — enforced by a grep gate and a test), Android manifest audit (exported components, cleartext, backup flags, permission list).
3. `scripts/build-linux.sh` — release build.
4. `scripts/build-android.sh` — APK builds and is signed (when the stage reaches Android).
5. `CHANGELOG.md` and `AUDIT.md` updated, with failures recorded.

---

## 9. Rejected options, in one place

| Rejected | Licence | Why |
| --- | --- | --- |
| WebView + Electron (previous plan) | MIT | Not a shared Rust core; UI in JS; needs a bridge. Superseded by this brief. |
| Flutter | BSD-3 | Not Rust; unverifiable builds here. |
| Kotlin Multiplatform + Compose | Apache-2.0 | Not Rust; Gradle-only; unverifiable desktop here. |
| Tauri v2 | MIT/Apache-2.0 | System webview dependency; web UI; unverifiable build here. |
| Slint | GPLv3 / royalty-free / commercial | Licence obligations or cost that is his decision, not mine. |
| iced | MIT | Kept as a fallback; Android backend less travelled than egui. |
| Ollama as bundled runtime | MIT | Daemon model breaks the local/cloud label and the network log. |
| MediaPipe LLM | Google SDK | Excluded by his no-Google rule. |
| MLC-LLM | Apache-2.0 | Heavy toolchain, GPU-specific builds. |
| ExecuTorch | BSD | Thin GGUF support. |

---

## 10. What can and cannot be verified from here

- **Can**: build and run the Linux app; build the Android APK; cross-compile for Windows (unverified); run the Rust test suite and the security audit; run benchmarks on this x86_64 container only.
- **Cannot**: install or run anything on his phone, on his Fedora laptop, or on Windows; measure phone power or heat; test real microphones and speakers.
- Anything in the second list is reported as unverified, in the app and in `AUDIT.md`.

## 11. Decisions I need from him

1. **Repository visibility** — `aicon-hub/zenvi` is private. Public on his word.
2. **Licence for Zenvi itself** — GPL-3.0 like Hisab, or MIT/Apache-2.0? It affects which UI frameworks and libraries are usable later.
3. **Engine choice** — fixed by the benchmark rule in §6, unless he wants to override it.
4. **Model downloads** — Hugging Face as the source, on his tap?
5. **Browser tool** — Playwright sidecar (extra ~150 MB) or a Rust-native CDP client?
6. **Windows** — build and ship it unverified, or hold it until someone runs it?
7. **Green Ledger constants** — his ₹/unit, API price and exchange rate, and whether the water figure should use Indian grid averages by default.
