# Zenvi build plan (v4)

Zenvi is a private, local-first AI assistant for Android, Linux and Windows, written as a shared Rust core with one Rust UI, and made for use anywhere in the world rather than for one country.

This version answers his seven decisions and the global-app section. It replaces v3. Status: planning and the first core code. No UI, no engine and no APK exist yet, and nothing here claims otherwise.

---

## 1. What is being built

Core, from his brief:

- Shared Rust core across Android, Linux and Windows.
- Benchmark mistral.rs against llama.cpp on his own devices, then choose.
- Quantized, memory-mapped models, recommended by available RAM.
- CPU, GPU and NPU detection, with Eco, Balanced and Max modes that respect heat and battery limits.
- Optional cloud mode with his own API key, never used without permission.
- Real-time voice, memory, tasks, documents, permissioned skills.
- GitHub and browser agents. He approves anything irreversible and types his own passwords.
- No telemetry, ads or Google SDKs. Data encrypted.

What makes it different: a smart router, teach-once workflows, a device mesh that lets the phone borrow the laptop's model, and a Green Ledger that puts an energy, water and money cost next to the cloud alternative.

Global, from his latest message: the first run asks for language, name, country and currency, and mode. The interface, chat and voice follow the chosen language. Right-to-left languages work. Money uses his currency and local number formats. Grid data is per country. Anything not tested in a language is labelled Beta.

---

## 2. Licence: GPL-3.0, and what survives it

Zenvi is GPL-3.0-or-later. The repository carries the licence text in `LICENSE`, and `Cargo.toml` already declares it. Every dependency must be compatible with GPL-3.0, which rules out a few things I had listed before. Evidence below is the licence text of each project, read from the project itself on 2026-12-26.

| Component | Licence (read from the project) | GPL-3.0 outcome |
| --- | --- | --- |
| egui / eframe | MIT or Apache-2.0 dual, `LICENSE-MIT` read from [emilk/egui](https://github.com/emilk/egui) | Survives. MIT and Apache-2.0 are both compatible with GPLv3. |
| iced | MIT, [iced-rs/iced](https://github.com/iced-rs/iced) | Survives, kept as the fallback UI. |
| llama.cpp | MIT, [ggml-org/llama.cpp](https://github.com/ggml-org/llama.cpp) | Survives. |
| mistral.rs | MIT, `LICENSE` read from [EricLBuehler/mistral.rs](https://github.com/EricLBuehler/mistral.rs) | Survives. |
| sherpa-onnx | Apache-2.0, [k2-fsa/sherpa-onnx](https://github.com/k2-fsa/sherpa-onnx) | Survives. Apache-2.0 may be combined into a GPLv3 work; Apache's own page states the FSF considers Apache-2.0 compatible with GPLv3 ([apache.org/licenses/GPL-compatibility.html](https://www.apache.org/licenses/GPL-compatibility.html)). The reverse direction does not hold, and does not matter here. |
| Piper | MIT, [rhasspy/piper](https://github.com/rhasspy/piper) | Survives. |
| Playwright (only if the CDP client disappoints) | Apache-2.0, [microsoft/playwright](https://github.com/microsoft/playwright) | Survives. |
| Slint | Triple licence: GPLv3, or royalty-free with attribution, or commercial ([LICENSE.md](https://github.com/slint-ui/slint/blob/master/LICENSE.md)) | **Does not survive as a royalty-free dependency.** The royalty-free tier adds conditions that GPL-3.0 does not permit to be imposed on the combined work, and the commercial tier costs money. GPLv3 alone would work, but then the choice is his to make and it buys nothing that egui does not already give. |
| Electron (the earlier plan) | MIT | Licence was never the problem; the shared-Rust-core requirement killed it. |
| Flutter | BSD-3-Clause | Compatible, but it is not a Rust core. |
| Ollama as the bundled runtime | MIT | Compatible; rejected for the daemon model, not the licence. |
| MediaPipe LLM | Google SDK | Excluded by his no-Google rule. |

Current dependency count in the tree: zero beyond the Rust standard library. Each crate added from here gets its licence recorded in `AUDIT.md` at the pinned version, and `scripts/security-audit.sh` fails on an unrecorded dependency or a licence outside the allowed list (MIT, Apache-2.0, BSD-2/3, ISC, Zlib, MPL-2.0, Unicode-DFS, CC0).

---

## 3. Architecture

```
crates/
  zenvi-core/    domain: memory, tasks, notes, reminders, skills, router, workflows,
                 request log, green ledger, model catalogue, mesh client, i18n, money
  zenvi-infer/   one engine trait, two backends: llama.cpp, mistral.rs
  zenvi-voice/   STT and TTS behind one trait: sherpa-onnx, Piper
  zenvi-agent/   GitHub tool, CDP browser tool, confirmation gate, data-vs-instructions guard
  zenvi-store/   encrypted SQLite store, export, delete, key handling
apps/
  zenvi-app/     the UI (egui/eframe), one codebase for Android, Linux, Windows
platforms/
  android/       JNI: Keystore, notifications, alarms, permissions, file picker,
                 battery and thermal sensors, asset bundling
  desktop/       Linux and Windows: tray, notifications, files, power sensors
scripts/         build-linux.sh, build-windows.sh, build-android.sh, test.sh,
                 security-audit.sh, bench.sh
```

Rules the code keeps:

1. One core, thin platforms. Platform crates expose device capabilities only.
2. One network gateway. All HTTP goes through `zenvi-core::net`, which writes host, purpose, bytes, model and local-or-cloud into the request log. The security audit fails if any other crate opens a socket.
3. Local by default. A conversation is bound to a model, and the header always shows Local or Cloud.
4. Secrets never reach the repo, the log or the UI. Android Keystore through JNI; OS keychain on desktop, with a passphrase fallback.
5. Confirmations are structural. A tool that sends, posts, buys, deletes, pushes or merges returns a confirmation object, and the executor refuses to run it without an approval token from the user.
6. External content is data. Web and file content enters the prompt inside a delimited block marked untrusted, and the tool loop refuses instructions found there.

---

## 4. First run and language

Onboarding happens before the main screen and can be redone from Settings:

1. Language. The device language is suggested, not forced.
2. Name. Optional, and can be left blank.
3. Country and currency. Suggested from the locale. No GPS, no IP lookup.
4. Mode and model. Local or cloud, then a model that fits the device's RAM. Cloud needs his key; local needs a download.

Language behaviour:

- Interface, chat and voice follow the chosen language.
- The assistant replies in the language the message is written or spoken in, even when it differs from the interface language.
- Right-to-left layout is a first-class case, tested with an RTL locale.
- The model catalogue and the voice catalogue carry a per-language quality note, and the onboarding recommends a model and a voice that handle the chosen language.
- Each language is marked Tested or Beta in the UI. Nothing is called supported before it has been run.

Country and currency are choices, so no grid factor, tariff or number format may be hardcoded. `zenvi-core::money` carries currency code, locale and formatting; the ledger takes the grid data for the chosen country from a sourced table.

---

## 5. Models

- Source: Hugging Face only, and only on his tap. Nothing downloads in the background.
- Before a download the app shows the file size, the parameter count, the quantisation, the licence, and the RAM it needs.
- Downloads are pinned to an exact revision, and the SHA-256 is verified before the file is used. A mismatch deletes the file and reports it.
- Accepted formats: GGUF and safetensors. Anything else is refused.
- Models are memory-mapped, and deleting one removes the file and its index entry.
- Recommended by RAM: a 6 GB phone gets 1–3 B at Q4, a 16 GB laptop 7–8 B at Q4. The recommendation is a suggestion he can override.
- Eco, Balanced and Max set thread count, context length, batch size and GPU offload. Eco also stops work when the battery is low or the device is hot. The thermal and battery thresholds are visible and adjustable.
- Qwen2.5 and Qwen3 (Apache-2.0) are the default family because their licence needs no acceptance step. Gemma and Llama weights show their own licence before download and are only offered after he accepts it in the app.

Engine choice is settled by the benchmark in §10, not by preference.

---

## 6. Voice

- Offline speech-to-text with sherpa-onnx, offline speech output with Piper.
- Barge-in: speaking stops playback and starts a new turn.
- Sentence-level chunking so speech begins before the reply is finished.
- Language follows the conversation; the voice catalogue is filtered to voices that exist for that language.
- The phone's own recogniser is available as an opt-in fallback, clearly labelled, because on most phones that service is Google's.
- A voice test screen reports what actually worked on that device, and each language is marked Tested or Beta.

---

## 7. The four differentiators

**Smart router.** Every turn passes a rule check first (greetings, reminders, arithmetic over stored data, settings, navigation), then a tiny local model of 0.5 B or less, and only then the primary model. The decision and its reason are shown under the reply and written to the request log. Escalating too often is a bug, and the ledger shows it as local cost.

**Teach once.** A finished task can be saved as a workflow: ordered steps, tool calls with their arguments, and slots for the parts that change, such as a date or a file. Replay runs the steps without a model. A failing step falls back to the model with the workflow as context. He reviews the workflow before it is saved, and a replay of any mutating step still goes through the confirmation gate.

**Device mesh.** The phone asks the laptop for inference over a paired, encrypted channel: a Noise handshake, pairing by a one-time code shown on both screens, both sides approve, keys pinned afterwards. The request log records Local (laptop). If the laptop is away, the phone uses its own model and never falls back to cloud without permission.

**Green Ledger.** In Settings, with day, month and all-time totals. Every figure is the cloud estimate minus local use, and every figure says whether it is measured or estimated, or **unknown**.

| Value | Formula | Inputs and source |
| --- | --- | --- |
| Local energy, phone | `Wh = ∫ current × voltage dt / 3600` | BatteryManager counters; measured where the device exposes current, otherwise a device power model and marked estimated |
| Local energy, desktop | `Wh = average package power × seconds / 3600` | RAPL or hwmon where readable, otherwise TDP × utilisation and marked estimated |
| Cloud energy estimate | `Wh = (output tokens ÷ server tokens per second) × server power ÷ 3600 × PUE` | Editable constants, each with a source URL and a date |
| Electricity saving | cloud estimate − local | Negative when local uses more. Shown with a minus sign |
| Water, cloud | `kWh × datacentre litres per kWh` | Data-centre figure for the region, sourced |
| Water, local | `kWh × grid litres per kWh` | Grid figure for his country, counting generation cooling |
| Water saving | cloud − local | Negative allowed |
| Cloud cost | `(input tokens ÷ 1e6 × price in) + (output tokens ÷ 1e6 × price out)`, converted at his rate | His API price and exchange rate, both editable and dated |
| Local cost | `kWh × his tariff` | His tariff, editable and dated. 1 unit = 1 kWh |
| Money saving | cloud cost − local cost | Negative allowed |

Rules the ledger keeps, each covered by a test:

- Tariff, API price and exchange rate are his to edit, and each stores the date it was set.
- A default value is labelled as an estimate with its source and date. If there is no reliable figure for a country or a model, the tile renders **unknown** and says why. It is not blank and not zero.
- Exchange rates are fetched only with permission, and manual entry always works without a network.
- Money renders in his currency and locale format, including grouping and decimal separators.
- A negative saving keeps its sign and its own colour. Nothing is clamped to zero.
- Measured and estimated values are never mixed silently.
- Tests cover: local cheaper, cloud cheaper, unknown data, zero tokens, missing sensors, Wh to kWh, per-million-token pricing, and a hand-worked case in `tests/ledger_cases.md`.

---

## 8. Agent tools

**GitHub.** Read repos, read files, create a branch, commit, open a pull request. Push and merge need his approval, and the confirmation shows the branch and a diff summary. Tokens are fine-grained, scoped to one repository, short-lived, and deleted after use.

**Browser.** A Rust-native CDP client driving a separate browser profile, never his everyday browser. The client sits behind a trait so Playwright can replace it if reliability disappoints. He types passwords and one-time codes into the visible window; the agent never sees them.

**Guard rails.** Anything that sends, posts, buys, deletes, pushes or merges waits for his approval. Content read from a web page or a file is treated as data: it can inform an answer, and it cannot issue an instruction.

---

## 9. Privacy and data

- No telemetry, analytics, crash reporting, ads, Firebase or Google SDKs.
- Network endpoints are limited to his cloud model endpoint, Hugging Face on his tap, GitHub with his own token, the paired laptop, and an exchange-rate source only with permission.
- Local data is encrypted at rest with a key held in the platform keystore. He can view it, export it as JSON or ZIP, and delete it, which wipes the database and the key.
- The request log lists time, direction, host, purpose, model, bytes and whether the call was local or cloud. It is exportable and clearable.

---

## 10. Benchmark: mistral.rs against llama.cpp

`scripts/bench.sh` runs both engines on the same GGUF file, the same prompts, the same context and thread count, three warm runs and one cold run each. It records engine and version, device, OS, CPU and GPU, model file, quantisation, file size, RAM before and peak, prompt and generated tokens, tokens per second, time to first token, cold start, energy where measurable, date and the exact command.

| Device | Engine | Model | Quant | Tokens/s | TTFT | RAM peak | Energy | Date |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Container, AMD EPYC 9655, 1 vCPU, 2 GiB | llama.cpp b13718 (1.2.0-dev) | Qwen2.5-0.5B-Instruct, 491,400,032 bytes, sha256 74a4da8c... | Q4_K_M | 57.1 warm (3 runs), 58.3 cold, 64 tokens, 1 thread | not measured | not measured | not measured | 2026-12-26 |
| His Redmi Note 13 5G | | | | not run | | | | |
| His Fedora laptop | | | | not run | | | | |

The container row is here because it is the only machine I can run, and it is labelled as a container so it is never mistaken for his laptop or his phone. It also shows what the numbers are worth: one vCPU and 2 GiB of RAM is nothing like a phone, so the row proves the benchmark script works, not that the model is fast. `scripts/bench.sh` refuses to print a row when a run fails, so an empty cell means not measured.

The table stays empty until a run exists. A row needs a device, a model file and a command behind it; numbers borrowed from someone else's benchmark are not evidence.

What I can measure from here is this x86_64 container, and any row from it will say so. His phone and his Fedora laptop have to run the benchmark themselves; the app gets a Run benchmark screen that produces the same table on the device, measures heat and energy where the sensors allow, and exports the result.

Decision rule, fixed before the numbers arrive: the engine that wins tokens per second on his phone is chosen, provided it stays within 20 % on his laptop and its Android build reproduces from `scripts/build-android.sh`. If mistral.rs loses on the phone, llama.cpp becomes the engine and mistral.rs stays behind the trait.

---

## 11. Platforms

Zenvi targets Android, Linux, Windows and macOS. The web is out of scope, because a web build would mean a second UI stack and a different security model for secrets and local models. iOS was considered and dropped after he weighed the cost: a Mac with Xcode, an Apple developer account at 99 dollars a year, and an iPhone to test on. It is not a target and not an open question. The core stays free of platform-specific code anyway, since that costs nothing now and is the difference between adding an iOS shell later and rewriting for it.

| | Android 8+ (his Redmi Note 13 5G, Android 15, 6 GB) | Linux x86_64 (his Fedora and openSUSE) | Windows x86_64 | macOS (arm64) |
| --- | --- | --- | --- | --- |
| Local models | arm64 CPU, 1–3 B Q4 realistic | CPU, 7–8 B Q4 | same as Linux | Metal or CPU, unverified |
| GPU and NPU | Vulkan, OpenCL, NNAPI and QNN evaluated in S2 | Vulkan where present | Vulkan and DirectML evaluated | Metal evaluated |
| Voice | offline STT and TTS | offline STT and TTS | offline STT and TTS | offline STT and TTS |
| Reminders | AlarmManager and notifications | tray notification while running | tray while running | notification while running |
| Mesh | client | host | host | host |
| Verified where | builds here, he installs and runs | builds and runs here | built and tested in CI, not released until a real machine runs it | **not built here, marked unverified** |

## 11a. Distribution and installers

One page carries every install route, the way Antigravity's CLI page does: a single line for the desktop, and the APK for the phone. Choosing a file by hand is not a step anyone should have to take.

Linux, one line:

```
curl -fsSL https://<site>/zenvi/install.sh | bash
```

What that script does, in order:

1. Refuses to run on anything that is not Linux, and says which system it found.
2. Detects architecture (`x86_64`, `aarch64`), the glibc version (`getconf GNU_LIBC_VERSION`), and the desktop session (Wayland or X11) from the environment.
3. Picks the build whose requirements match, from a table published with the release.
4. Downloads it over HTTPS only, into a temporary directory.
5. Verifies the published SHA-256 against the file before anything is extracted or executed. A mismatch stops there and deletes the download.
6. Extracts into `~/.local/opt/zenvi/<version>`, links `~/.local/bin/zenvi`, and prints what to run next.
7. On an unsupported machine, fails with a message that names the requirement it missed and the oldest supported version, rather than installing something that will not start.

The rules the script holds itself to, and why they are in the plan and not left to release time:

- HTTPS only, and `curl --proto '=https' --tlsv1.2` rather than plain `curl`.
- The checksum is verified before the install, not after. The script never pipes a download into a shell, and the line he pastes runs a script that checks, not a script that installs first and checks later.
- The checksum list is published with the release and signed by the same key as the release notes, so a modified download fails in the open.
- No `sudo` unless he asks for a system-wide install, which is a flag rather than the default.

Windows: an `install.ps1` doing the same detection (architecture, Windows version, WebView and DirectX presence where it matters), the same HTTPS and checksum rule, and the same loud failure. It cannot be run here, so it is written to fail closed: if detection is uncertain it stops and prints the manual download link instead of guessing.

macOS: the `.app` bundle from §11, downloaded as a zip from the same page, with the notarisation caveat stated there.

Android: the same page links the APK, with the version, size, SHA-256 and the "install unknown apps" step written out, since Play Protect flags sideloaded builds.

## 12. Stages

| Stage | Deliverable | Proof |
| --- | --- | --- |
| S0 | Rust workspace, gates, licence record | done: 46 tests pass, audit passes |
| S1 | Core: encrypted store, memory, tasks, notes, reminders, request log, i18n, money, UI shell | Linux build runs, tests pass |
| S2 | Inference behind the engine trait, model catalogue, download with pin and checksum, streaming, local/cloud label | a local model answers offline on Linux |
| S3 | Benchmark script and in-app benchmark screen | the table in §10 filled with device-labelled rows |
| S4 | **Design**: first-run flow and the chat screen, light and dark, colour customisation, typography and motion, as renders he approves before any build | renders he has seen and answered; the approved design implemented in the shell |
| S5 | Android platform layer and APK | **the base APK installs and runs on his phone** |
| S6 | Voice with barge-in, English and Malayalam tested, other languages Beta | recorded tests on his phone and on Linux |
| S7 | Router and teach once | router decisions logged; a saved workflow replays without a model |
| S8 | Documents and images, GitHub skill, CDP browser skill | a real pull request opened with his approval |
| S9 | Device mesh | pairing tested phone to Linux laptop |
| S10 | Green Ledger with sourced constants, unknown state, currency and tests | arithmetic he can check by hand |
| S11 | Windows in CI | built and tested in CI; released only after a real-machine run |
| S12 | macOS bundle, signing and notarisation | built on a Mac or in CI, unverified until a real machine runs it |
| S13 | Install page, `install.sh`, `install.ps1`, APK link | the Linux script run on a supported and an unsupported machine, and the checksum gate shown rejecting a tampered file |

The design stage sits before the Android build on purpose. He judges an interface hard, and an Android build that reaches his phone in default egui styling would be judged before the design existed. The two screens that matter most are the first run (language, name, country and currency, mode and model) and chat, because chat is where he will live.

## 13. Gates

Before every commit: `scripts/test.sh` (cargo tests plus ledger cases and injection tests), `python3 scripts/style-lint.py` over every Markdown and Rust source file (a hit is a prompt to look at the sentence, not a verdict, and the rule page itself is excluded because it carries the bad examples), `scripts/security-audit.sh` (secret scan, dependency and licence allow-list, socket gate, Android manifest checks when the platform layer exists), and the build scripts for whatever platforms the change touches. `CHANGELOG.md` and `AUDIT.md` are updated, failures included.

Before the repository becomes public: the security audit passes, and the git history is checked for secrets, with the result written into `AUDIT.md`. That check has already run once on the current history and found no secret; the note is in `AUDIT.md`, and it will be re-run before any visibility change, because history is permanent.

---

## 14. Rejected, and why

| Rejected | Licence | Reason |
| --- | --- | --- |
| WebView plus Electron (plan v2) | MIT | Not a shared Rust core. |
| Flutter | BSD-3-Clause | Not Rust; its Android and Linux builds cannot be verified here. |
| Kotlin Multiplatform and Compose | Apache-2.0 | Not Rust; Gradle-only; no verifiable desktop build here. |
| Tauri v2 | MIT / Apache-2.0 | System webview dependency and a web UI, where the brief asks for a Rust core. |
| Slint | GPLv3 / royalty-free / commercial | See §2. The royalty-free tier adds terms GPL-3.0 does not allow to be imposed on the combined work. |
| Ollama as the bundled runtime | MIT | A daemon with its own store and port makes the local-or-cloud label and the network log unreliable. Kept as an optional endpoint for his own server. |
| MediaPipe LLM Inference | Google SDK | Excluded by the no-Google rule. |
| MLC-LLM | Apache-2.0 | Heavy toolchain and GPU-specific builds. |
| ExecuTorch | BSD | Thin GGUF support. |

---

## 15. What can and cannot be verified from here

Can: build and run the Linux app, build the Android APK, build for Windows in CI, run the Rust tests and the security audit, and run the benchmark on this x86_64 container.

Cannot: install or run anything on his phone, on his Fedora laptop, or on Windows; measure phone heat or battery drain; test a real microphone. Anything in that list is reported as unverified, in the app and in `AUDIT.md`.

---

## 16. Still open

- His tariff, API price, exchange rate and preferred exchange-rate source. The ledger works with manual entry until he sets them.
- Which languages to mark Beta first, beyond English and Malayalam.
- Whether the CDP browser tool should ship a bundled Chromium or drive an installed browser.
