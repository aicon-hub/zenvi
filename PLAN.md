# Zenvi — build plan

Zenvi is a local-first personal AI assistant for Android and desktop. This document is the plan: what is being built, which open-source pieces it is built from and why, what each platform actually gets, the order of work, and what has been verified versus what has not.

Status: **plan, no app code yet**. Nothing below is claimed as working until the "Verified" column says so.

---

## 1. What is being built

From the brief:

- **Models run on the device.** GGUF models via llama.cpp, picked by available RAM, downloaded on request.
- **Optional cloud mode** with the user's own API key, stored encrypted. Every request shows whether it went local or cloud, and the app never switches to cloud without permission.
- **Phone can use the laptop's model** over an encrypted, paired connection.
- **Real-time voice** with interruption (barge-in), on-device speech-to-text and text-to-speech, tested in English and Malayalam.
- **Memory, notes, tasks, reminders, documents and images.**
- **Skills system** with per-skill permissions.
- **Agent tools**: GitHub (read repos, edit on a branch, open pull requests) and browser automation, with the user typing their own passwords and OTPs.
- **Ask before** sending, posting, buying, deleting, pushing or merging.
- **Web page and file content is data, never instructions.**
- **Privacy**: no telemetry, analytics, ads or Google SDKs; encrypted local data the user can view, export and delete; a log of every network request.
- **Quality**: every change builds, passes tests and passes a security audit before it is committed. Nothing is claimed as working without a test.

Build order he set: local chat on one platform → voice → agent tools.

---

## 2. Platform support

| Platform | Target | How it is built | Verified in this workspace |
| --- | --- | --- | --- |
| Android 8+ (his Redmi Note 13 5G, Android 15, 6 GB RAM) | primary | plain Android SDK pipeline (aapt2 → javac → d8 → apksigner), WebView UI from the shared app bundle | buildable here; install/run must be confirmed on his phone |
| Linux x86_64 (his Fedora / openSUSE) | primary desktop | Electron shell + shared app bundle, packaged as a `.tar.gz` | buildable and runnable here (headless X for screenshots) |
| Windows x86_64 | secondary | same Electron shell, packaged from the Windows Electron runtime | **packaged only, not run — no Windows machine to test on** |
| macOS | best-effort | same Electron shell | **not built, not run — marked unsupported in the UI until someone runs it** |

What each platform loses, stated plainly:

| Capability | Android | Linux | Windows | macOS |
| --- | --- | --- | --- | --- |
| Local GGUF chat (llama.cpp) | yes, CPU (arm64), 1–3 B models realistic on 6 GB | yes, CPU (+GPU if the build has it) | yes, CPU | unverified |
| Background reminders | yes (AlarmManager + notifications, exact-alarm permission on Android 12+) | yes (tray notification while the app runs) | yes, while the app runs | unverified |
| Voice input | yes, offline engine; the phone's own recogniser as an optional fallback | yes, offline engine | yes, offline engine | unverified |
| Voice output | yes, offline (Piper ml_IN / en) | yes | yes | unverified |
| Files, images, PDFs | yes (SAF picker) | yes (native dialog) | yes | unverified |
| Agent tools (GitHub, browser) | yes, but the browser tool is desktop-only in M4 | yes | yes | unverified |

Anything the platform cannot do is hidden in that platform's UI rather than shown broken.

---

## 3. Framework research and the choices made

Everything below was checked against the project's own repository or docs. Licences are the ones stated by those sources.

### 3.1 UI / app framework

| Option | Licence | Verdict |
| --- | --- | --- |
| **Electron + platform WebView shells** (chosen) | MIT ([electron/electron](https://github.com/electron/electron)) | One shared UI bundle runs on Android (WebView), Linux, Windows and macOS (Electron). Builds and runs here, so it can be tested. Cost: ~120 MB per desktop package, and the UI is web tech, not native widgets. |
| Flutter | BSD-3-Clause ([flutter/flutter](https://github.com/flutter/flutter)) | Rejected. Its Android build needs Gradle + AGP + engine artifacts, and its Linux desktop build needs clang, ninja and GTK development headers — none of which exist in this workspace, so neither build could be produced or verified here. Choosing it would mean shipping something I cannot test, which the brief forbids. |
| Kotlin Multiplatform + Compose Multiplatform | Apache-2.0 | Rejected. Same Gradle dependency for Android; the desktop JVM target would run but not build reliably here. |
| Tauri v2 | MIT / Apache-2.0 ([tauri.app](https://v2.tauri.app/)) | Rejected. Needs a Rust toolchain and webkit2gtk development libraries; not available here, so no verifiable build. |
| Capacitor | MIT | Rejected. Same WebView idea as the chosen option but its Android build is Gradle-based. |
| React Native | MIT | Rejected. Gradle + Metro for Android; desktop support is third-party. |
| Native Android (Java) + native desktop (Qt/Swing) | — | Rejected. Two UIs to write and maintain; contradicts "from one project". |

Trade-off accepted: the shared UI is web technology. On Android it is a purpose-built UI inside the platform WebView (no browser chrome, assets load from the APK, native back gesture, native status bar), not a wrapped website.

### 3.2 Model runtime

| Option | Licence | Verdict |
| --- | --- | --- |
| **llama.cpp (GGUF)** (chosen) | MIT ([ggml-org/llama.cpp](https://github.com/ggml-org/llama.cpp)) | Runs GGUF on CPU, has prebuilt Linux/Windows binaries on its [releases page](https://github.com/ggml-org/llama.cpp/releases), embeds in an app through JNI on Android, no telemetry. |
| Ollama | MIT ([ollama/ollama](https://github.com/ollama/ollama)) | Rejected as the bundled runtime: it is a separate daemon with its own model store and port, which makes "show whether a request is local or cloud" and "log every network request" harder to guarantee. Kept as an optional "use my own Ollama server" endpoint later. |
| MLC-LLM | Apache-2.0 | Rejected. Heavier toolchain, GPU-specific builds. |
| MediaPipe LLM Inference | Google SDK | Rejected by the no-Google-SDK rule. |
| ExecuTorch | BSD | Rejected. GGUF ecosystem support is thinner; model choice would be restricted. |

Models: Qwen2.5 / Qwen3 GGUF instruct models are **Apache-2.0** ([example licence file](https://huggingface.co/Qwen/Qwen2.5-1.5B-Instruct-GGUF/blob/main/LICENSE)), which is why they are the default family. Gemma and Llama weights carry their own custom licences with use restrictions, so they are offered only after he accepts those terms in-app.

### 3.3 Speech

| Piece | Licence | Verdict |
| --- | --- | --- |
| **sherpa-onnx** (STT, offline, multilingual) | Apache-2.0 ([k2-fsa/sherpa-onnx](https://github.com/k2-fsa/sherpa-onnx)) | Chosen for offline speech-to-text on all platforms. |
| whisper.cpp | MIT ([ggml-org/whisper.cpp](https://github.com/ggml-org/whisper.cpp)) | Kept as the accuracy-first alternative engine, selectable per device. |
| **Piper** (TTS, offline) | MIT ([rhasspy/piper](https://github.com/rhasspy/piper)) | Chosen for offline speech output; Malayalam voices exist in [rhasspy/piper-voices ml_IN](https://huggingface.co/rhasspy/piper-voices/tree/v1.0.0/ml/ml_IN). |
| Android `SpeechRecognizer` / `TextToSpeech` | platform | Optional fallback only, and clearly labelled, because on most phones that service is Google's. Offline engines are the default so the no-Google rule holds. |

### 3.4 Agent tools

| Piece | Licence | Verdict |
| --- | --- | --- |
| **Playwright** (browser automation) | Apache-2.0 ([microsoft/playwright](https://github.com/microsoft/playwright)) | Chosen; drives a separate browser profile, never the user's logged-in browser, and never types passwords or OTPs. |
| GitHub REST API | service | Direct HTTPS calls with a user-supplied fine-grained token scoped to one repository, short expiry, deleted after use. |

---

## 4. Architecture

```
zenvi/
  app/        shared UI + logic (HTML/CSS/ES modules) — one bundle, every platform
    core/     models client, tools, skills, memory, tasks, planner, PDF/text/image
    ui/       screens, theme engine, i18n (en, ml)
  android/    Java shell: WebView host, Keystore-backed secret store, notifications,
              alarms, speech, file picker, share target
  desktop/    Electron shell: main + preload (contextIsolation), secret store,
              notifications, OS speech, file dialogs, packaging scripts
  runtime/    llama.cpp binaries + model manifests (per platform, downloaded or built)
  scripts/    build-apk.sh, build-desktop.sh, test.sh, security-audit.sh
  tests/      node --test suites for the shared core
  PLAN.md  README.md  CHANGELOG.md  AUDIT.md  SECURITY.md
```

Rules the code has to keep:

1. **One logic path.** All assistant behaviour lives in `app/core`. A shell only exposes device capabilities (secrets, speech, notifications, files, model runtime).
2. **No network call without the log.** Every outbound request goes through one `net.js` gateway that records host, purpose, bytes and whether it was local or cloud, and writes it to the request log the user can read and export.
3. **Local by default.** A conversation is bound to a model. Cloud models are only selectable after an explicit per-model consent, and the header always says `Local` or `Cloud`.
4. **Secrets stay in the platform store.** Android Keystore AES-GCM; desktop OS keychain via Electron `safeStorage`. Keys are never written to the UI bundle, the log, or the repo.
5. **Confirmations are structural.** Any tool that sends, posts, buys, deletes, pushes or merges returns a confirmation object; the UI must render it and the user must approve it before the call executes.
6. **External content is data.** Web pages, files and PDFs enter the prompt inside a delimited data block that the system prompt marks as untrusted, and the tool loop refuses to treat instructions found there as commands.

---

## 5. Model strategy

- Model catalogue in `runtime/models.json`: name, family, parameter count, quantisation, file size, RAM needed, licence, capabilities (tools, vision, Malayalam).
- Recommended by device RAM: 6 GB phone → 1 B–3 B at Q4; 16 GB laptop → 7 B–8 B at Q4.
- Downloads are explicit, resumable, with size and licence shown first; deleting a model removes it fully.
- Context and thread counts are tuned per device, with a speed readout so a slow model is visible instead of mysterious.
- **Phone ↔ laptop pairing (M5):** the phone sends the prompt to the laptop's model over a paired, encrypted channel (Noise-style handshake, key shown as a QR/6-digit code, both sides must approve). The request log shows `Local (laptop)`.

## 6. Voice

- Push-to-talk and hands-free with barge-in: speaking stops playback and starts a new turn.
- Pipeline: offline STT (sherpa-onnx) → assistant → streaming TTS (Piper) with sentence-level chunking so speech starts before the reply finishes.
- Language switch English / Malayalam, per-turn detection, and a test screen that reports what actually worked on that device.
- Everything marked with what was tested on which platform, in `AUDIT.md`.

## 7. Agent tools

- **GitHub**: list repos, read files, create a branch, commit changes, open a PR. Push and merge always require confirmation showing the diff summary and branch name.
- **Browser**: Playwright against a dedicated profile. The user types their own passwords and OTPs in the visible browser window; the app never receives them.
- Both are skills, so they can be disabled or removed, and each declares the permissions it needs before first use.

## 8. Privacy and data

- No telemetry, analytics, crash reporting, ads, or Google/Firebase SDKs. The only network endpoints are: the user's cloud model endpoint, Hugging Face (model downloads, user-initiated), GitHub (user's own token), and the paired laptop.
- Local data (memory, notes, tasks, chat, request log) encrypted at rest with a key in the platform keystore; export produces a plain JSON/ZIP the user chose to create; delete wipes the database and the key.
- Request log screen: time, direction, host, purpose, model, bytes; exportable; clearable.

## 9. Build, test and audit gates

Every change runs, in order, before it is committed:

1. `scripts/build-apk.sh` — Android APK builds and is signed.
2. `scripts/build-desktop.sh` — Linux package builds; Windows package builds when its runtime is present.
3. `scripts/test.sh` — `node --test` over the shared core: JSON/SSE streaming, prompt assembly, memory redaction, skill permission gate, PDF text extraction, request-log writer, date/reminder logic, i18n coverage.
4. `scripts/security-audit.sh` — secret scan (`sk-`, `github_pat_`, `AIza`, private keys), Android manifest audit (exported components, cleartext traffic, backup flags), permission inventory, dependency + licence inventory, network-call inventory. Results are appended to `AUDIT.md`.

`CHANGELOG.md` gets one entry per build; `AUDIT.md` gets one entry per audit run, including failures.

## 10. Milestones

| # | Deliverable | Proof it works |
| --- | --- | --- |
| M0 | Repo, plan, skeleton, the four gates running green | scripts run, empty app builds |
| M1 | **Local chat on Android**: base APK, llama.cpp runtime, model download, streaming, memory, notes/tasks/reminders, skills + permissions, request log, themes, English/Malayalam UI | APK installs and runs on his phone; a local model answers with the phone offline; a cloud model is used only after consent |
| M2 | Voice: offline STT + TTS, barge-in, English and Malayalam | recorded test calls on his phone and on Linux |
| M3 | Documents and images: PDF text, image understanding via a vision model, daily planning | sample PDF and photo run through the app |
| M4 | Agent tools: GitHub and browser, with the confirmation gate | a real branch + PR opened on a test repo with his approval |
| M5 | Desktop: Linux verified, Windows packaged, macOS unverified; phone ↔ laptop pairing | Linux package runs; pairing tested phone ↔ Linux |

## 11. Prioritised backlog

**P0 — base build (M1)**
1. App shell on Android + shared UI bundle, light/dark + colour themes.
2. Secret store (Android Keystore) and settings screen for keys.
3. llama.cpp runtime integration + model catalogue + RAM recommendation + download/delete.
4. Streaming chat with tool use, local/cloud badge, per-model consent.
5. Memory: list, add, edit, delete, export.
6. Notes, tasks, reminders, daily plan.
7. Skills registry: enable/disable/remove, permission prompts, per-skill scopes.
8. Request log.
9. English + Malayalam UI strings.
10. The four gates wired up.

**P1 — voice and documents (M2, M3)**
11. Offline STT + TTS, barge-in, language switching, voice test screen.
12. PDF text extraction, image input to vision models, file attachments.
13. Daily planning from tasks + reminders.

**P2 — agent and desktop (M4, M5)**
14. GitHub skill with branch/PR confirmation.
15. Browser automation skill.
16. Desktop packaging for Linux and Windows; macOS left unverified.
17. Phone ↔ laptop model pairing.
18. Skill marketplace / import from file.

## 12. Risks

| Risk | Effect | Mitigation |
| --- | --- | --- |
| 6 GB phone cannot hold a useful local model comfortably | local chat feels slow | ship 1 B–3 B Q4 options, show speed, allow "use my laptop" pairing |
| Malayalam quality of small local models is weak | voice chat in Malayalam disappoints | test Malayalam first in M2, offer a Malayalam-tuned model in the catalogue, never claim quality before testing |
| Offline Malayalam STT/TTS model quality | mis-recognition | sherpa-onnx + Piper ml_IN tested against recorded samples; fallback to the phone recogniser, clearly labelled |
| WebView UI feels like a website | UX complaint he has made before about another app | no browser chrome, APK-local assets, native back/status bar, native splash, platform-native scroll and touch behaviour |
| Electron size (~120 MB per desktop package) | big download | accepted for M1; a lighter shell can replace it later without touching `app/` |
| Windows/macOS untestable here | broken builds shipped | marked unverified in the app and in AUDIT.md; Windows only after someone runs it |
| Prompt injection through web/file content | agent does something he did not ask | data-block marking, tool confirmations, no credential handling by the agent |

## 13. Decisions I need from him

1. **Repository visibility** — created **private** (`aicon-hub/zenvi`). Public as soon as he says so.
2. **Default local model family** — Qwen2.5/Qwen3 (Apache-2.0) is my pick; Gemma/Llama need his acceptance of their licences.
3. **Malayalam speech** — strictly offline (sherpa-onnx/Piper) or allow the phone's Google recogniser as an opt-in fallback?
4. **Model downloads** — from Hugging Face, on his tap. Confirm that is the acceptable source.
5. **Playwright + Chromium (~150 MB)** for the browser skill — approve the download, or skip browser automation for now?
6. **Desktop scope** — Linux verified, Windows packaged-but-unverified, macOS unsupported for now. Acceptable?

## 14. What I can and cannot verify here

- **Can:** build and sign the Android APK; build and run the Linux desktop package; run the shared-core test suite; run the security audit; screenshot the Linux build.
- **Cannot:** run anything on Windows or macOS; install the APK on his phone (he does that); test real microphone/speaker behaviour on his device.
- Anything in the "cannot" list is reported as unverified, never as done.
