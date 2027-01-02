# Zenvi build plan (v5)

Zenvi is a private, local-first AI assistant for Android, Linux, Windows and macOS, written as a shared Rust core with one Rust UI.

Version 5 answers his review of v4. Section 0 is the standing rule of 27 December: apart from the model files, Zenvi is built by us, and §0a to §0c carry the dependency list, the order and the costs. Each review item is a correction to something in v4, so the corrections come first and the rest of the document has been changed to match. Status: core, a working Linux chat against a local model, an Android app that installs and opens, an offscreen render of every screen, and an interface test on his phone. No voice, no onboarding, no design pass, and the model engine has not yet loaded on his phone.

## 0. The standing rule: apart from the AI models, Zenvi is built by us

His direction, relayed from his message on 27 December 2026, quoted as it came:

> apart from the AI models, build every part of Zenvi specifically for Zenvi. This overrides earlier choices of third-party components, including llama.cpp, mistral.rs, egui, sherpa-onnx, Piper and Playwright.
>
> Write our own inference engine, UI, voice pipeline, browser agent, storage layer and orchestration.
>
> Exceptions: the Rust toolchain and standard library, operating system APIs, and established libraries for cryptography, TLS and Unicode text shaping.
>
> Build one piece at a time, each with tests and benchmarks. Don't copy third-party code. List every external dependency and why it is needed. Before replacing anything, estimate the effort and risk.

This rule outranks every component choice made earlier in this document. Where §3 picks a UI framework, §5 lists a model runtime and §6 picks a voice engine, read those sections as the evidence that led to the old choice, not as the choice. The model files themselves stay third-party: they are the AI models, they are named in his sentence, and nothing here replaces them.

Two of the six pieces are already ours and need no rewrite. The storage layer in `zenvi-core` is written here, and the only outside pieces under it are `aes-gcm` and `sha2`, which are cryptography. The orchestration, meaning the tool loop, the router, the permission checks and the skills, is also written here and uses no framework.

## 0d. How work is decided, merged and replaced

His operating rules of 27 December, relayed and quoted as they came: run fully automatically, do not wait for plans or changes to be reviewed, make technical decisions here and record them in this document, build custom parts alongside the existing ones, replace one only when ours passes the same tests and is at least as good in the benchmarks, merge to `main` when the build, the tests and the security audit all pass, and revert anything that breaks.

The sequence in §0b is his, and the hourly routine follows it: ship first, then voice, then the four differentiators, then the browser agent, then our own components in the background.

What that means for the six pieces in §0b: none of them is a rewrite in place. Each starts as a new module beside what is there now, with the tests that piece must pass and a benchmark that already exists, and the swap happens in one commit only when the new module wins. The old component stays until then, which also means the phone keeps working while a replacement is being built.

Five things stay his: public release, making the repository public, spending money, deleting data or history, and new accounts or secrets. They are in `STATUS.md` in his words.

## 0a. Every external dependency, and what happens to it

Direct dependencies, read from the four `Cargo.toml` files and the build scripts on 27 December 2026. Transitive crates are not listed one by one; where one of them matters (the TLS stack) it is named.

| Dependency | What it does | Where | Ruling under the standing rule |
| --- | --- | --- | --- |
| `eframe` 0.32 (brings `egui`, `epaint`, `glow`, `winit`) | The window, the widget tree, text layout and the GPU draw calls | `apps/zenvi-app` | Replace. He named egui. This is the UI piece in §0b. |
| `winit` 0.30 | The Android and desktop window and input loop | `apps/zenvi-app`, Android target | Keep, as the operating system surface (decided 27 December). A window is the OS API. |
| `glow` 0.16 | Bindings to the system's OpenGL | through `eframe` | Keep, as the operating system surface (decided 27 December). A GL context is the OS API. |
| `ureq` 2.12 | The HTTP client that fetches model files | `zenvi-core` | Keep (his ruling, 27 December). A hand-written HTTP client would add security risk for no benefit a user can see. |
| `rustls` 0.23 and `ring` 0.17 | TLS | through `ureq` | Allowed exception: TLS. |
| `aes-gcm` 0.10 | Encrypts the local store | `zenvi-core` | Allowed exception: cryptography. |
| `sha2` 0.10 | Checksums for downloads and the store | `zenvi-core` | Allowed exception: cryptography. |
| `png` 0.18 | Writes the offscreen renders | `apps/zenvi-app`, host builds only | Keep (decided 27 December). Build-time tool only, never in the app, and already in the tree through `eframe`. A hand-written encoder would buy nothing a user can see. |
| `cc` 1 | Runs the C compiler for the llama.cpp shim | `zenvi-infer`, build only | Toolchain. |
| `ab_glyph` 0.2 | Glyph outlines and rasterisation | through `epaint` | Part of the UI replacement. Shaping, if we need it, is the allowed Unicode exception. |
| llama.cpp (C and C++, not a crate) | The inference engine, built from source and loaded at first use | `crates/zenvi-infer`, `scripts/build-llama-android.sh` | Replace. This is the engine piece in §0b. |
| Noto Sans Malayalam, Arabic, Hebrew, Devanagari (TTF data) | The scripts the interface must render | `apps/zenvi-app/fonts` | Keep. Font files are data under the SIL Open Font Licence, not a component. |
| Android NDK r27c, `libc++_shared.so`, SDK build tools 35.0.0, JDK 17 | Compile, package, align and sign the APK | build scripts | Toolchain. |
| Playwright | Named in §10 as the browser driver | not in the tree | Nothing to replace. The browser work so far drives the cloud browser directly. |

The three open questions in the first draft of this table were settled on 27 December under the operating rules in §0d: `png` stays a build-time tool, `winit` and `glow` stay as the operating system surface, and `ureq` stays because replacing it would add security risk for no visible benefit. Each carries the ruling in the table above.

## 0b. The sequence, and what each step costs

His sequence, 27 December, which replaces the replacement-first order in the first draft of this section. What ships comes first; our own components come last, one at a time, in the background.

| Step | What it delivers | State today | Estimate |
| --- | --- | --- | --- |
| 1 | A working APK: chat, onboarding and a local model, on llama.cpp | The app builds, installs and opens. Chat, models and settings exist. No onboarding, and no engine build has yet run on his phone. | Counted in `STATUS.md`, which owns the number and the breakdown. |
| 2 | Voice, using existing components | Not started | 15 to 25 |
| 3 | The four things that make Zenvi different: router, teach once, the Green Ledger, device mesh | Not started | 40 to 70 |
| 4 | The browser agent | Not started | 15 to 30 |
| 5 | Our own components, one at a time, in the background | Two of the six are already ours: storage and orchestration | Engine 60 to 110, voice 60 to 120, browser agent 15 to 30, UI 40 to 80 |

Two conditions on step 5, from his direction of 27 December:

- The engine and the voice pipeline are replaced only when ours matches the existing one in both speed and quality, measured on his phone rather than argued from a benchmark here. Until that measurement exists, the existing component stays in the shipped build.
- The UI is ours from the start, but it does not gate the first APK. That build ships on an existing interface, and the one it ships on has to handle Malayalam, Arabic and the Android keyboard properly: right-to-left layout, complex script shaping, and input-method insets, tested on a phone. Ours replaces it only when it passes the same tests.

The interface question is being settled by a test he installs, not by argument: `spikes/android-views/` is a chat box built on plain Android views with the Rust core behind JNI, published as the prerelease `v0.9.7-interface-test`. If the keyboard resizes the window there and Malayalam and Arabic come back from the core identical, plain views are the interface and the UI piece below stops being the risk it was.

For the UI to be replaceable at all, the app's logic has to sit behind a boundary the interface talks to, rather than inside the widgets. That boundary is 3 cycles of work and it is in the count for step 1, because moving it later means writing the onboarding screen twice.

The estimates above are estimates, not commitments. They are in cycles because that is the unit the hourly routine works in: one cycle is one run of the routine, one small complete change, gated and merged. A cycle is not a fixed number of hours, and the count that matters, the one for step 1, is kept current in `STATUS.md`.

Why the engine stays first rather than being replaced first: nothing installable works without an engine that runs, and llama.cpp is the only engine that has ever answered a question. Writing ours is the most expensive piece in the list and the one with the most to lose, which is why it is last and conditional.

## 0c. Where replacing would make the app measurably worse

Three, with the numbers that exist today. They are the reason for the two conditions in §0b rather than an argument against ever replacing anything: each one is a number that a replacement has to beat on his phone before the existing component is taken out.

**1. Engine speed on his phone.** llama.cpp is hand-tuned per ARM core. Measured here on the same code: a build with native tuning ran at 39.0 pieces per second at one thread, and a generic build of the same source at 3.0 pieces per second. That 13 times difference is kernels, not architecture. On the Android side the shipped backends carry 1147 dot-product instructions in the armv8.2 build, 1147 plus 260 int8-matrix instructions in armv8.6, and none in armv8.0. An engine written from scratch starts at the generic end of that range. On a 6 GB Redmi with a 0.5B Q4 model it is the difference between an answer appearing as it is written and a wait long enough to stop using it. 60 to 110 cycles buys a working engine; matching llama.cpp's kernels is a further stretch with no estimate I can defend, and it may not happen at all on one person's time.

**2. Voice quality.** The quality of a voice lives in the model file, not in the runtime. Writing our own pipeline does not remove the third-party voice and speech-recognition models, and Malayalam quality is set by those files. So 60 to 120 cycles buys control of the runtime and no improvement in the thing he asked for, which is Malayalam that works. It also delays the S2 test that would tell us early whether Malayalam voice works at all.

**3. Text rendering, right-to-left and input methods.** This is the one replacement with a quality case, and it should be said both ways. egui cannot shape Arabic or join its letters, and cannot order right-to-left text, which §3 records from a pixel test. Writing our own interface fixes that. The measurable loss is schedule, not output: 40 to 80 cycles during which the app cannot be installed, and the renders that now show every screen stop meaning anything until the new interface draws them again.

## 1. Corrections to v4, item by item

| His point | What v4 said | What v5 says |
| --- | --- | --- |
| Test egui with Arabic, Hebrew, Malayalam and Android keyboard input before building the UI | egui chosen, no script test | Test run. egui with its default fonts renders all four as empty boxes. With Noto fonts bundled, Malayalam and Devanagari render correctly, but **Arabic and Hebrew come out reversed and unjoined**: egui has no bidirectional ordering and no Arabic shaping. egui is therefore not enough for a product that ships RTL languages, and iced is the candidate to replace it (§3). |
| Remove "curl \| bash": download, verify a signature, then run | `curl -fsSL ... \| bash` | Two steps. `curl -O` the script, verify its signature against a published public key, then run it. The script still verifies the payload checksum before installing. |
| Do not default to Qwen2.5-3B (non-commercial); check each licence; consider Qwen3 and Gemma 4 | Qwen2.5 family listed as Apache-2.0 | **Wrong on one entry.** Qwen2.5-3B-Instruct is licence `other` (the Qwen non-commercial licence); the Hugging Face API reports `license:other` for that repository. Qwen2.5-0.5B, 1.5B and 7B are Apache-2.0, and Qwen3-1.7B and Qwen3-4B-Instruct-2507 are Apache-2.0. 3B is removed from the catalogue and every entry now carries its licence and the URL it was read from (§5). |
| Replace rhasspy/piper with piper1-gpl or sherpa-onnx; check each voice's licence | rhasspy/piper (MIT) | **The repository choice was out of date.** rhasspy/piper is MIT but no longer where the engine is developed; the maintained engine is OHF-Voice/piper1-gpl, licence GPL-3.0, which is compatible with Zenvi's own GPL-3.0. Voice models carry their own licences per voice, so the voice catalogue records each one and refuses to list a voice without it (§6). |
| Prompt injection cannot be fully blocked | "the tool loop refuses instructions found there" | Overstated. v5 says what is prevented, what is contained and what still gets through, and adds a domain allow-list plus a confirmation before private data leaves, including through URLs (§9). |
| Log browser traffic too | only `zenvi-core::net` logged | The browser tool gets its own log path into the same request log, with every navigation and request recorded (§9). |
| Keep GitHub tokens in the keystore with expiry; approve PR creation | token "short-lived, deleted after use" | Tokens are stored only in the platform keystore, carry an expiry the app enforces, and pull-request creation is a confirmed action like push and merge (§10). |
| Count laptop energy for mesh requests | mesh showed `Local (laptop)` | The laptop measures and returns its energy for each request, so the ledger counts it. If the laptop cannot report, the row is marked unknown rather than counted as zero (§8). |
| Do not depend on NNAPI (deprecated) | NNAPI listed as an acceleration path | Removed. Acceleration is CPU SIMD, Vulkan compute where present, and the vendor runtimes only through an optional plugin that the user installs; no NNAPI path in the app (§7). |
| Make the platform list consistent (macOS) | macOS appeared in some tables and not others | One platform table, four platforms, used everywhere (§11). |
| Plan Android developer verification | not mentioned | In the plan: the Android sideloading verification requirement, what it means for distributing an APK, and the fallback of a direct download page with instructions (§12). |
| Skills stage: create, edit, import, export, share | skills were enable/disable only | New stage with a skill editor, a file format, import and export, and sharing through a signed file that the receiver reviews before enabling (§13). |
| Import own GGUF and connect own model server | Hugging Face only | Both added. A local file picker for GGUF, and a custom endpoint that is listed as a network endpoint in the request log (§5). |
| Encrypted backup and restore | export only | Backup and restore, encrypted with a key derived from a passphrase the user chooses, restorable on a new device (§14). |
| One permissions screen, Stop button, action history, undo | permissions scattered per skill | A single permissions screen, a Stop control that halts generation and tools, an action history, and undo for anything reversible (§13). |
| Screen reader support and adjustable text size | not mentioned | Both in the design stage, with the accessibility pass as a gate before the Android build (§15). |
| Test Malayalam voice early, in S2 | voice was S6 | Malayalam voice moves into S2, before the Android build, so a failure there changes the plan early rather than late (§16). |

## 2. What Zenvi is

A private assistant that runs its models on the device. Core, from his brief: shared Rust core; benchmark mistral.rs against llama.cpp on his devices and choose; quantized memory-mapped models recommended by RAM; CPU, GPU and NPU detection with Eco, Balanced and Max modes under heat and battery limits; optional cloud mode with his own key, never without permission; real-time voice; memory, tasks, documents, permissioned skills; GitHub and browser agents that ask before anything irreversible and never handle his passwords; no telemetry, ads or Google SDKs; encrypted data.

The four things that make it different: a smart router, teach-once workflows, a device mesh, and the Green Ledger.

It is a global app. First run asks language (device language suggested), name (skippable), country and currency (from the locale, no GPS, no IP lookup), then mode and model. Interface, chat and voice follow the chosen language; the assistant answers in the language it is written or spoken to; RTL is a first-class case; every language is marked Tested or Beta.

## 3. UI framework: the script test changes the answer

**Superseded by §0.** The framework chosen here is not the framework that ships. What still holds is the measurement: whatever draws the interface must render Arabic and Hebrew joined and in the right order, and the four screenshots in this section are the test it has to pass. The replacement is piece 6 in §0b.

The test rendered English, Malayalam, Arabic, Hebrew and Devanagari in egui and was inspected as pixels, not assumed.

| Run | Result |
| --- | --- |
| egui 0.32, default fonts | Malayalam, Arabic, Hebrew and Devanagari all render as empty boxes. Latin only. |
| egui 0.32 with Noto Sans Malayalam, Arabic, Hebrew and Devanagari bundled | Malayalam and Devanagari legible, including conjuncts. **Arabic and Hebrew render reversed and with no joining**, because egui's text layout has no bidirectional algorithm and no Arabic shaping. |

So the finding is not "add fonts": glyph coverage is fixable, ordering and shaping are not, and those are exactly what Malayalam-adjacent work and RTL languages need.

Options, with licences read from the projects:

| Option | Licence | Note |
| --- | --- | --- |
| iced | MIT ([iced-rs/iced](https://github.com/iced-rs/iced)) | **Tested and dropped.** It does bidirectional ordering, which egui does not, and renders Malayalam and Devanagari correctly with Noto fonts. But Arabic letters are not joined as the script requires, and several Hebrew letters still render as empty boxes. Not good enough to justify the move. |
| egui plus our own text pipeline | MIT / Apache-2.0 | Possible with `unicode-bidi` and `rustybuzz`, but it means owning shaping, line breaking and caret movement ourselves. Rejected as a first choice; kept as a fallback. |
| Slint | GPLv3 / royalty-free / commercial | Text handling is strong, but the royalty-free tier's terms are not GPL-3.0 compatible and the commercial tier costs money. Still rejected. |
| Flutter, Tauri, KMP | see §18 | Rejected earlier: not a Rust core, or unbuildable here. |

Decision, made after running the spike: **egui stays**, RTL languages are marked unavailable in the UI until a shaping pipeline exists, and iced is dropped with its result recorded. The Android IME path is still untested and is a gate before the design stage. The Android keyboard part of the test cannot be done here: there is no Android device, so it is listed as an open test for his phone and marked unverified until then.

Fonts are not optional either way: Latin-only defaults are not acceptable for this product, so the Noto families ship with the app, and their licences (SIL Open Font License 1.1) are recorded in `AUDIT.md`.

## 4. Architecture

```
crates/
  zenvi-core/    domain: memory, tasks, notes, reminders, skills, router, workflows,
                 request log, green ledger, model catalogue, mesh client, i18n, money
  zenvi-infer/   one engine trait, two backends: llama.cpp, mistral.rs
  zenvi-voice/   STT and TTS behind one trait: sherpa-onnx, piper1-gpl
  zenvi-agent/   GitHub tool, CDP browser tool, confirmation gate, injection guard
  zenvi-store/   encrypted store, backup and restore, export and delete
apps/
  zenvi-app/     the UI, one codebase for Android, Linux, Windows and macOS
platforms/
  android/       JNI: Keystore, notifications, alarms, permissions, file picker,
                 battery and thermal sensors
  desktop/       Linux, Windows and macOS: tray, notifications, files, power sensors
scripts/         build-*.sh, test.sh, security-audit.sh, style-lint.py, bench.sh
install/         install.sh, install.ps1, and the signature files
```

Rules the code keeps:

1. One core, thin platforms. Nothing platform-specific in `zenvi-core`, so a new shell is a shell and not a rewrite.
2. One network gateway for app traffic, and the browser tool reports through the same log.
3. Local by default, with a visible Local or Cloud label.
4. Secrets only in the platform keystore, never in the repo, the log or the UI.
5. Confirmations are structural for anything irreversible.
6. External content is data. What that prevents, and what it does not, is in §9.

## 5. Models, licences and where they come from

**Partly superseded by §0.** The model files, their licences and their checksums stay as written: they are the AI models, which the standing rule leaves in place. The runtime that reads them is replaced (piece 4 in §0b).

Every entry carries the licence, the URL it was read from, the pinned revision and the SHA-256. The catalogue refuses an entry without all four. Download happens only on his tap, from Hugging Face, after the size, the licence and the RAM need are shown.

| Model | Licence | Source of the licence | Fits |
| --- | --- | --- | --- |
| Qwen2.5-0.5B-Instruct | Apache-2.0 | `license:apache-2.0` in the HF API for Qwen/Qwen2.5-0.5B-Instruct | 6 GB phone |
| Qwen2.5-1.5B-Instruct | Apache-2.0 | same API, Qwen/Qwen2.5-1.5B-Instruct | 6 GB phone |
| Qwen3-1.7B | Apache-2.0 | same API, Qwen/Qwen3-1.7B | 6 GB phone |
| Qwen3-4B-Instruct-2507 | Apache-2.0 | same API, Qwen/Qwen3-4B-Instruct-2507 | 8 GB+ |
| Qwen2.5-7B-Instruct | Apache-2.0 | same API, Qwen/Qwen2.5-7B-Instruct | 16 GB laptop |
| Qwen2.5-3B-Instruct | **not offered** | `license:other` (non-commercial) | removed from the catalogue |
| Gemma 3 4B, Gemma 3n E2B | Gemma terms | `license:gemma` in the HF API | offered only after he accepts the terms in the app |

Also in this stage: importing his own GGUF file, and connecting his own model server (an OpenAI-compatible endpoint), which appears in the request log as its own endpoint with its own name.

## 6. Voice

**Superseded by §0 for the engine, not for the models.** The voice models and their per-voice licences stay. The runtime around them is ours (piece 5 in §0b), and the Malayalam test in this section is still the gate.

- Speech to text: sherpa-onnx, Apache-2.0.
- Speech out: piper1-gpl (GPL-3.0, compatible with Zenvi's licence) or sherpa-onnx's own TTS. rhasspy/piper is dropped: it is MIT but no longer where the engine is developed, and the plan should not point at a stale repository.
- Each voice is a catalogue entry with its own licence, language, size and source URL. A voice without a recorded licence cannot be selected.
- Malayalam was tested in S2, on Linux. First result, recorded in `AUDIT.md`: the offline round trip works (piper out, sherpa-onnx back in), the tiny ASR model is not good enough (romanised output, "zenvi" heard as "seni"), and neither available Malayalam voice has a clean licence. Voice is not called working until a better ASR model, a licensed voice, and a listen by a person exist. The phone test is still outstanding.
- Barge-in: speaking stops playback and starts a new turn.
- The phone's own recogniser stays an opt-in, labelled fallback because on most phones that service is Google's.

## 7. Acceleration and power modes

- CPU SIMD everywhere; Vulkan compute where the device exposes it.
- **No NNAPI.** It is deprecated and its vendor behaviour is unpredictable.
- A vendor runtime (QNN, OpenCL) can be added later as an optional plugin that he installs, never as a dependency of the core.
- Eco, Balanced and Max set threads, context, batch size and GPU offload. Eco also stops when the battery is low or the device is hot. Thresholds are visible and adjustable.
- Energy measurement: battery current and voltage on Android where the device reports them, RAPL or hwmon on desktop, otherwise a power model marked estimated.

## 8. The four differentiators

**Smart router.** Rules first, then a model of 0.5 B or less, then the primary model. The decision and its reason are shown under the reply and written to the log.

**Teach once.** A finished task becomes a reviewable workflow of steps and tool calls with slots for what changes. Replay runs without a model; a failing step falls back to the model with the workflow as context. Mutating steps still pass the confirmation gate.

**Device mesh.** The phone borrows the laptop's model over a paired, encrypted channel (Noise handshake, one-time code shown on both screens, keys pinned). The laptop returns its measured energy with each answer so the ledger counts it; if it cannot measure, the row says unknown.

**Green Ledger.** Day, month and all-time, each figure cloud estimate minus local use, each labelled measured or estimated or unknown, with the formula and inputs on the tile.

| Value | Formula |
| --- | --- |
| Local energy, phone | `Wh = ∫ current × voltage dt / 3600`, or a power model marked estimated |
| Local energy, desktop | `Wh = average package power × seconds / 3600`, or TDP × utilisation marked estimated |
| Local energy, laptop via mesh | the laptop's own measurement for that request, or unknown |
| Cloud energy | `(output tokens ÷ server tokens/s) × server power ÷ 3600 × PUE` |
| Electricity saving | cloud − local, negative allowed and shown with its sign |
| Water | `kWh × litres per kWh`, data-centre figure for the cloud side, his country's grid for the local side, generation counted on both |
| Money | `(in ÷ 1e6 × price in) + (out ÷ 1e6 × price out)`, converted at his rate, minus `local kWh × his tariff` |

His tariff, the API price and the exchange rate are editable, each with the date it was set. Defaults are labelled estimates with a source URL and a date. No reliable figure means the tile renders unknown and says why; never blank, never zero. Exchange rates are fetched only with permission, and manual entry always works offline. Money uses his currency and locale grouping.

## 9. Prompt injection: what is prevented, what is only contained

Honest version, since he is right that this cannot be fully blocked.

Prevented, structurally:

- Instructions inside web pages, files or PDFs are never executed as commands. Content enters the prompt inside a data block, and the tool layer only runs tools that the user's own turn asked for.
- A tool call that sends, posts, buys, deletes, pushes or merges cannot run without his confirmation, so a page that talks the model into "cleaning up" cannot act on its own.
- The agent never types passwords or one-time codes; he does.

Contained but not prevented:

- The model can still be persuaded to *say* something wrong, or to propose a bad action. The confirmation screen is the barrier, and it shows the exact payload, not a summary the model wrote.
- Private data can still leave through a URL. The guard is a domain allow-list plus a confirmation whenever a request would carry data from his notes, memory or files to a domain not on the list, and the URL is shown in full before it goes.
- A page can waste his time and tokens with a long misleading answer.

Still gets through, and written down rather than glossed:

- A subtle instruction that changes only the wording of an answer, with no tool call, is not detectable in general.
- A domain he has already allowed can receive data that the model decided to send, if he confirms without reading the URL.
- Anything he approves on a confirmation screen happens exactly as approved, including if he approved too fast.

The browser tool logs every navigation and request into the same request log as the app's own traffic, because it otherwise bypasses the core gateway. Its log entries carry the tool name so a browser request is never mistaken for an app call.

## 10. Agent tools

**GitHub.** Read repositories and files, create a branch, commit, open a pull request. Push, merge and pull-request creation each need his approval, and the confirmation shows the branch, the diff summary and the target repository. Tokens are fine-grained, scoped to one repository, stored only in the platform keystore, and carry an expiry that the app enforces and shows; an expired token is deleted, not silently ignored.

**Browser.** A Rust-native CDP client against a separate profile, behind a trait so Playwright can replace it if reliability disappoints. He types passwords and one-time codes; the agent never sees them.

## 11. Platforms

| | Android 8+ (his Redmi Note 13 5G, Android 15, 6 GB) | Linux x86_64 (his Fedora and openSUSE) | Windows x86_64 | macOS arm64 |
| --- | --- | --- | --- | --- |
| Local models | arm64 CPU, 1–3 B Q4 | CPU, 7–8 B Q4 | same as Linux | Metal or CPU |
| Acceleration | CPU SIMD, Vulkan compute | CPU SIMD, Vulkan | CPU SIMD, Vulkan or DirectML | Metal |
| Voice | sherpa-onnx + piper1-gpl | same | same | same |
| Reminders | AlarmManager and notifications | tray while running | tray while running | notification while running |
| Mesh | client | host | host | host |
| Verified here | builds, he installs and runs | builds and runs | built in CI, released after a real-machine run | built on a Mac or CI, unverified until a real machine runs it |

macOS needs an `.app` bundle with an Info.plist and bundle identifier, a Developer ID signature (a paid Apple account, his decision), notarisation and the hardened runtime, microphone entitlements and privacy strings, and the plain statement that an unsigned build opens only through the right-click Open path.

iOS and the web are out of scope. iOS was considered and dropped after he weighed the cost (a Mac with Xcode, 99 dollars a year, an iPhone to test on). The core stays platform-free so an iOS shell would be a shell, not a rewrite.

## 12. Android distribution and developer verification

Android is tightening how apps install from outside a store: a developer verification requirement is rolling out, and a build distributed as a plain APK link has to account for it. The plan:

- Ship the APK from a download page with version, size, SHA-256 and the install steps, and say plainly that Play Protect warns on sideloaded builds.
- Keep the signing key backed up outside the repository, since losing it means nobody can update the app in place.
- Track the verification requirement as its own task with a date check before any public release, because the rules are still moving. If verification is required, register the developer identity and ship a verified build; if it is not available for his account yet, say so on the page instead of letting people discover a blocked install.
- Never work around the restriction with an installer that side-loads around the system.

## 13. Skills, permissions and control

- **Skills stage.** A skill has a name, a description, the tools it may call, the permissions it needs and an icon. Users can create a skill, edit one, export it to a file, import one, and share it. A shared skill is a signed file; the receiver sees its permissions and must enable it explicitly.
- **One permissions screen.** Every permission the app can ask for, in one list, with what it is for, which skills use it, and a switch. No permission prompt appears for the first time from inside a skill.
- **Stop.** One control stops generation, speech and any running tool. It is always visible during work.
- **Action history.** Every tool action, confirmation and result is listed with its time and outcome.
- **Undo.** Anything reversible gets an undo: notes, memory, tasks, file writes. Irreversible actions (push, merge, purchase, delete) say so on the confirmation screen instead of pretending undo exists.

## 14. Data, backup and privacy

- Encrypted local store; keys in the platform keystore.
- **2 January, later the same day: the keystore is wired, on Android only.** The data key is written only wrapped by a key the Android Keystore holds, an existing `data.key` is wrapped and removed only after the wrapped copy reads back identical, and any Keystore failure falls back to the key file and records why. It is compiled for arm64 and has not run on a device; the fallback exists so the first run that meets a fault keeps the data readable.
- **Decided 2 January: the memory key is a file for now, and the keystore is the upgrade.** Memory in 0.9.34 is sealed with AES-256-GCM and its key is 32 random bytes in `memory.key` beside the data, created with owner-only permissions. On Android the app's private directory is sandboxed by the operating system and the manifest sets `allowBackup="false"`, so another app cannot read the key and a cloud backup does not carry it. What that does not cover: a rooted device, or anyone who extracts the app's data, can read the key and then the file. The Android Keystore is where the key belongs and `crates/zenvi-core/src/store.rs` was written expecting the platform to supply it from there; that needs JNI to the Keystore and is a cycle of its own. Until then the limit is stated in AUDIT.md rather than papered over, because "encrypted" without the caveat would read as more than it is.
- **Encrypted backup and restore**, not only export: a single file encrypted with a key derived from a passphrase he chooses, restorable on a new device, with the passphrase never stored.
- Export to plain JSON or ZIP when he asks for it, with a warning that the result is unencrypted.
- Delete wipes the database and the key.
- Request log: time, direction, host, purpose, model, bytes, local or cloud, and the tool name for browser traffic. Exportable and clearable.
- No telemetry, analytics, crash reporting, ads or Google SDKs. Network endpoints are his cloud model, his own model server, Hugging Face on his tap, GitHub with his token, the paired laptop, and an exchange-rate source only with permission.

## 15. Design and accessibility

The design stage sits before the Android build. The two screens that matter most are the first run and chat, because chat is where he will live. Light and dark, colour customisation, typography, motion, and a design he sees as renders before any build.

Accessibility is a gate, not a wish: screen reader labels on every control, adjustable text size up to 200 %, contrast checked in both themes, 48 dp touch targets, and no information carried by colour alone. The script test in §3 is part of the same gate, and it repeats on Android with the system keyboard before the build goes to his phone.

## 16. Stages

The order below is the delivery order for a phone that works. It is not the replacement order in §0b: the six pieces are built first, in the order given there, and the stages that depend on a replaced piece wait for it.

| Stage | Deliverable | Proof |
| --- | --- | --- |
| S0 | Rust workspace, gates, licence record | done: 57 tests pass, audit passes |
| S1 | Core: encrypted store, memory, tasks, notes, reminders, request log, i18n, money, UI shell | done in part: store and core modules tested, shell runs |
| S2 | Inference, model catalogue with licences, download with pin and checksum, own GGUF and own server, **Malayalam voice test** | a local model answers on Linux (done); Malayalam voice pass or fail recorded |
| S3 | Benchmark, engine choice | container row measured; his devices pending |
| S3a | **UI framework spike**: iced against Arabic, Hebrew, Malayalam, RTL layout and IME | renders inspected as pixels; decision recorded |
| S4 | Design: first run and chat, light and dark, customisation, accessibility | renders he approves |
| S5 | Android platform layer and APK | the base APK installs and runs on his phone |
| S6 | Voice with barge-in, English and Malayalam tested | recorded tests on his phone and Linux |
| S7 | Router and teach once | decisions logged; a workflow replays without a model |
| S8 | Documents and images, GitHub skill, browser skill | a real pull request opened with his approval |
| S9 | Skills editor, import, export, share; permissions screen, stop, history, undo | a shared skill imported and enabled after review |
| S10 | Device mesh | pairing tested phone to Linux laptop |
| S11 | Green Ledger with sourced constants, unknown state, currency | arithmetic he can check by hand |
| S12 | Backup and restore | restore on a clean install |
| S13 | Windows build | built and tested in CI; released after a real-machine run |
| S14 | macOS bundle, signing, notarisation | built on a Mac, unverified until run |
| S15 | Install page, signed installer, APK page | the Linux script run on a supported and an unsupported machine, and a tampered file rejected |

## 16a. Diagnostics before the first build he installs

A build that fails to start tells him nothing useful and tells me nothing at all. Before the next APK goes out:

- A crash log in the app's own folder: panics, uncaught errors and the last fifty lines of engine output, written to a plain text file the app can show and share.
- A "Diagnostics" page that shows the log, the device model, the Android version, the build number and the model in use, with a copy button.
- Startup breadcrumbs, so a failure before the first frame still leaves a line saying how far it got.
- No upload anywhere. The file is local and he chooses whether to send it.

This is a defect of build 0.1.0 that he would have paid for: with no device here, the only report of a startup failure would be a description.

## 17. Distribution

No `curl | bash`. The page gives two lines:

```
curl -fLO https://<site>/zenvi/install.sh
curl -fLO https://<site>/zenvi/install.sh.minisig
minisign -Vm install.sh -P <public key printed on the page>
sh install.sh
```

The script then does what it did before: detects architecture, glibc and session, downloads the matching build over HTTPS, verifies the published SHA-256 before extracting, installs into `~/.local/opt/zenvi`, and refuses an unsupported machine with the requirement it missed. Windows gets `install.ps1` with the same detection, the same checksum rule, and a signature check with the same key. macOS gets the `.app` zip and the notarisation caveat. Android gets the APK link with its SHA-256 and install steps.

The signing key is offline; the public key is printed on the page so a changed key is visible.

## 18. Rejected, with licences

| Rejected | Licence | Reason |
| --- | --- | --- |
| egui as the final UI | MIT / Apache-2.0 | Fails RTL and Arabic shaping (§3). Kept as a fallback only with our own bidi and shaping pipeline. |
| WebView plus Electron | MIT | Not a Rust core. |
| Flutter | BSD-3-Clause | Not Rust; unbuildable here. |
| Kotlin Multiplatform and Compose | Apache-2.0 | Not Rust; Gradle-only. |
| Tauri v2 | MIT / Apache-2.0 | System webview dependency; web UI. |
| Slint | GPLv3 / royalty-free / commercial | Royalty-free terms are not GPL-3.0 compatible; commercial costs money. |
| Qwen2.5-3B-Instruct | non-commercial | Not free to ship. |
| rhasspy/piper | MIT | Stale repository; piper1-gpl is where the engine lives. |
| Ollama as the bundled runtime | MIT | Daemon model breaks the local/cloud label and the network log. |
| MediaPipe LLM | Google SDK | Excluded by the no-Google rule. |
| NNAPI | platform | Deprecated; vendor behaviour unpredictable. |
| MLC-LLM | Apache-2.0 | Heavy toolchain. |
| ExecuTorch | BSD | Thin GGUF support. |

## 19. What can and cannot be verified here

Can: build and run the Linux app, build the Android APK, build for Windows in CI, run the Rust tests, the installer tests, the security audit and the style lint, render screenshots, and benchmark on this x86_64 container.

Cannot: install or run anything on his phone, his Fedora laptop, Windows or macOS; test the Android keyboard and IME path; measure phone heat or battery; test a real microphone. Everything in that list is reported as unverified, in the app and in `AUDIT.md`.

## 20. Open questions for him

- iced spike first, or spend the time on egui plus a shaping pipeline? My recommendation is the spike, because the shell is still small.
- Which RTL language matters first: Arabic or Urdu?
- Whether to ship Gemma models at all, given the extra acceptance step their licence needs.
- His tariff, API price, exchange rate, and whether the water default should use a country grid table he can edit.
