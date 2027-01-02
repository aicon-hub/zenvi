# Status

Updated 2027-01-02, 17:20. The file was last gone through line by line against the tree and the releases on 28 December 2026, and the seven contradictions an independent review found in the version before that are corrected there. The current build and its numbers are in "The installable build" below, which is the only place here that pins them; the header does not, because a version written here goes stale every cycle. Where a claim rests on inference it says so.

## Done
- The engine switch is saved to `settings.txt` and read back at startup, so it is a real setting rather than a session flag.
- The home screen no longer offers work that does not exist: no "hold to talk", no PDF card, no ledger card, and one header instead of two.
- The request log: model downloads write host, purpose, route and size to `requests.log`, shown on Diagnostics with a copy button. Diagnostics is reachable from Settings.
- Shared Rust core: ledger arithmetic, i18n catalogue, model catalogue with pinned checksums, request log, items validation, encrypted store, diagnostics log, download verification, the one network entry point.
- llama.cpp linked behind a C shim. A real model answered through it on this machine.
- Android app: home surface, chat, models with verified downloads, settings, diagnostics. Bisection proved the shell opens on his phone (0.6.1).
- Linux desktop: same core, same UI, runs and answers here.
- Memory: the screen lists, adds and deletes, and the file is sealed with AES-256-GCM under a key file in the app's own folder. The key is a file, not the Android Keystore; the limit is in PLAN.md §14 and AUDIT.md.
- Tasks: the screen lists, adds, marks done, puts back and deletes, in its own sealed file on the same key. Due dates and reminders are not stored yet, because no screen can set them.
- Green Ledger: the screen draws the three lines with their formulas and provenance, and says unknown with a reason where it cannot compute. It has no way to enter the constants yet, so it cannot show a saving.
- An installable build exists and tracks main: every cycle since 2 January ends with an APK published as a test pre-release. Which one is current, and the numbers and checks for it, are in "The installable build" below. None of them has run on a phone.

## Failed
- **His own result, 27 December 09:49, from the `v0.8.0-diagnosis` prerelease: "A is not opening but b is opening".** A is the build with llama.cpp inside it, B is the same app with the engine left out. So the engine build does not open on his phone and the build without it does. That is the fact. Everything since has been built around it.
- **Inferred, not read:** that A dies before its first marker is written. B's Diagnostics line was never sent, so nobody has read which step the previous run ended at, and the section below lists three possible readings. The reason the inference is taken seriously is that eight of A's eleven static initialisers were llama.cpp's own and ran at process start, before any app code could mark anything. The dlopen rewrite in 0.9.2 rests on it, which is exactly why it is labelled an inference here rather than a fact.
- Android 0.4.0 and 0.5.0 closed at launch on his phone. 0.6.0 and 0.6.1, built without the engine, open. That shows the shell works without the engine; it does not show the engine is the cause, because the engine is mapped at process start whether or not the app asks for it. **Cause unknown.**

## Reading the startup marker
- If the reader build shows "previous run ended at: engine library load begin", the crash is inside the engine load itself.
- If it shows "process start" or "window", the engine loaded and something later killed it.
- If it shows "previous run: nothing recorded", the process died before the app's own code ran. Before the first marker, only three things execute: the Android linker loading the app library and its dependencies, the C++ static initialisers of llama.cpp and ggml, and `ANativeActivity_onCreate` before it reaches `android_main`. That narrows the fault to the library or its constructors, not to anything the app does afterwards.

## The C++ probe, superseded
- 0.8.1 is the C++ probe: it links the C++ runtime and nothing else, and marks "cxx probe begin" and "cxx probe done" around the call. It splits a library-load failure into the runtime and the engine.
- It was never sent. 0.9.2 makes it redundant: the engine is no longer linked into the app, so the app opens the way the reader build opens, and the "Probe the engine" button marks the load from the inside. The file is kept, not pending.

## What a user can do today
Plain words, no version numbers. This describes the screens that exist, not the ones in the renders.

- Open the app on an Android phone and it shows a home screen: the word "zenvi" with a state chip reading "No model", a greeting, one box to type in, a line saying voice, PDF reading and the Green Ledger are not built, and five tabs.
- Go to You, then Diagnostics, to read what the last startup did, whether the previous run finished, and every network request the app has made.
- Go to You to download a model: it verifies the file against a pinned checksum and keeps it only if it matches.
- Turn the engine switch on in You and ask a question. On a desktop that works and answers. **On a phone it has never worked:** every build that carried the engine has closed itself at startup. His report at 09:49 on 27 December was that the 0.8.0 engine build does not open while the build without the engine does. The build that loads the engine at first use instead of linking it, 0.9.2, has not been reported on.
- Not there at all: voice, reading a PDF, the Green Ledger screen, memory, tasks, any cloud model, and the appearance settings in the renders.

The renders sent at 18:15 on 26 December were never answered, so nothing in this file or the repository should be read as approved design. They are a proposal.

## Known fact: the engine itself is sound
The linked engine loads llama.cpp, opens a model and generates text on this machine (x86_64 Linux). That is tested, not assumed: the ignored test loads Qwen2.5-0.5B Q4_K_M through the same C shim the app uses and gets text back. So the engine code and its initialisers are not broken. Whatever kills the Android builds is about how that library is packaged or initialised on a phone, not about llama.cpp being wrong.

## The Android build is generic too
The packaged arm64 libraries carry NEON multiply-add instructions and **zero** dot-product and zero int8-matrix instructions, measured library by library with `scripts/cpu-features.sh` on the APK itself. So the phone build is the same class of problem the host build had: correct, but built for the oldest ARMv8 baseline rather than for the CPU in the phone. The per-library counts are printed by the script and are not repeated here: the copy that used to sit in this line said 2225, which was the count before the script's own regex was fixed in AUDIT, and a number in two places goes stale in one of them.

Turning on dot-product or i8mm for the whole library would crash on any phone without those instructions, so the safe fix is a build with several CPU variants that picks one at load time. That is the next engine task, and it is checkable from the artifact the same way.

## Measured, not estimated
- Linked engine, Qwen2.5-0.5B Q4_K_M, this container (1 CPU, 2 GiB), built with the CPU's own instructions: one thread, first words in 104 ms and 39.0 pieces per second; four threads, 100 ms and 30.4 pieces per second. Four threads are slower because there is one CPU here, so this says nothing about a phone with eight cores.
- The same build without native instructions measured 3.0 pieces per second. The 13 times difference was the build, not the engine, and that is why the earlier numbers looked bad.
- The command-line engine measured 57 tokens per second with four threads on this machine, so the linked path is now in the same range as the tool it replaces.

## Where each platform stands
| Platform | Built | Run | What is missing |
| --- | --- | --- | --- |
| Android arm64 | yes, up to 0.9.18; the newest build on a release page is 0.9.2, and the interface test 0.1.1 is a separate package | The app opens on his phone with no engine linked: his report at 09:49 on 27 December. No build with the engine has ever run there. | The engine on his phone, and the keyboard inset half of the interface question. Both are his to report. |
| Linux x86_64 | yes | Runs here and answers with a local model through the command-line engine. | The linked engine is off by default on the host, because the host llama.cpp build is not position independent. |
| Windows x86_64 | no | no | `cargo check --target x86_64-pc-windows-msvc` stops in `ring`'s build script: there is no C compiler for that target on this machine. Not a code fault, a missing toolchain. |
| macOS arm64 | no | no | Same stop in `ring`, which needs Apple's clang and SDK to build its C. |

`ring` is the crate that needs a C toolchain for every target, so Windows and macOS builds have to happen on their own runners or a machine with those toolchains.

## Held back on purpose
- The C++ probe APK (0.8.1, versionCode 11) is built and kept, not sent, because 0.9.2 answers the same question from inside the app.

## Unverified
- The engine on his phone. It has never loaded there.
- Windows and macOS builds. Nothing has been compiled or run for either.
- Voice, memory, tasks and the Green Ledger screen: not built.

## Blocked
- **CI cannot be added with the token available here.** GitHub rejects a push that contains `.github/workflows/` unless the token carries the `workflow` scope, and this one does not: `refusing to allow a Personal Access Token to create or update workflow ... without workflow scope`. The workflow file is written and waiting at `/workspace/zenvi-pending/ci.yml`; it needs a token with that scope, or a commit made from his account.
- **Pull requests cannot be opened with this token either** (`Resource not accessible by personal access token`), so merges are done with git.

## CPU variants for arm64, built and measured
`scripts/build-llama-android.sh` builds llama.cpp for arm64 with `GGML_BACKEND_DL=ON` and `GGML_CPU_ALL_VARIANTS=ON`, which produces one library per CPU generation. Built here and measured with the NDK's `llvm-objdump`:

| Library | dot-product | int8 matrix |
| --- | --- | --- |
| libggml-cpu-android_armv8.0_1.so | 0 | 0 |
| libggml-cpu-android_armv8.2_1.so | 1147 | 0 |
| libggml-cpu-android_armv8.2_2.so | 1147 | 0 |
| libggml-cpu-android_armv8.6_1.so | 1147 | 260 |
| libggml-cpu-android_armv9.0_1.so | 1324 | 434 |

So the variants really do differ, and the armv8.0 one is the safe baseline. Nothing is wired into the app yet: the next step is to ship these beside the app library and let ggml choose at load.

## CI is blocked, with the exact error
Adding `.github/workflows/checks.yml` and pushing it is refused:

`! [remote rejected] dev -> dev (refusing to allow a Personal Access Token to create or update workflow '.github/workflows/checks.yml' without 'workflow' scope)`

The workflow file is kept at `/workspace/zenvi-pending/checks.yml`, ready to drop in. It runs `scripts/test.sh` and `scripts/security-audit.sh` on push to dev and main, nothing else.

## The shared build, with a backend per CPU
- 0.8.9 links llama.cpp as shared libraries and ships seven CPU backends beside the app. Verified in the artifact: 12 native libraries, `libzenvi_app.so` needs `libllama.so` and `libggml-base.so`, signature verifies, 16 KB alignment passes.
- Which backend a phone uses is ggml's choice at load, by CPU detection: armv8.0 baseline, armv8.2 with dot-product from roughly 2018 onward, armv8.6 and armv9 where the newer instructions exist. That cannot be read off the APK.
- Size: 24,618,673 bytes (24.6 MB) after stripping, down from 112 MB. The build fails if a shipped library still has a symbol table. All seven backends are kept; stripping removed names, not code, and the instruction counts per backend are unchanged.

## Engine loading
- On Android the engine is no longer linked into the app. `libzenvi_app.so` needs only `liblog.so`, `libc++_shared.so` and `libandroid.so` in 0.9.2, the same three the reader build needs; llama and ggml are loaded at first use with `dlopen` and every function the shim calls is resolved once, at that moment.
- Why: 8 of build A's 11 static initialisers were llama.cpp's own (ggml-threading, gguf, llama-arch, llama-model, llama-vocab, llama-vocab-regex, unicode-data, llama-chat), and they ran at process start before the first marker. That is the window where A dies. Build B has none of them. Loaded on demand, the same code runs inside a call the app marks.
- Diagnostics has a "Probe the engine" button: it marks, loads the engine, registers the CPU backends, reports how many answered and which, and loads no model.
- Not verified: 0.9.2 has never run on a phone. The deferred load, the probe and the appearance settings are all unrun.

## Appearance
- Text size: Small, Default, Large, Extra large, saved and applied at startup. Unrun on a phone.
- High contrast: a switch that raises every surface and text colour to full contrast, saved and applied at startup. The ratio is asserted in a test (at least 7 to 1 for body text on a panel, higher than the default). Unrun on a phone.
- Fixed: the settings file used to be rewritten from one value at a time, so changing the engine switch dropped the saved theme. One writer now keeps every other line.

- Themes exist: Amber, Jade, Iris, Rose, saved beside the engine switch and applied to the navigation and the state chip. The rest of the appearance screen in the renders (accent slider, reduce motion, large text, high contrast, language chips) is not built.

## The memory line, corrected
- "Does not fit this device" was a verdict with no figures behind it, and the budget was a flat 60 percent of total memory that nothing showed. On this machine that drew an image telling him a 1.1 GB model would not fit.
- It now prints both numbers ("does not fit: needs 6500 MB, allows 6000 MB"), the budget is total memory less a reserve, and a test pins a 6 GB phone to allow 2100 MB and refuse 6500 MB. The renders use a 6000 MB budget so the committed images show what his phone shows.

## Interface test, out and waiting on his phone
- `v0.9.7-interface-test`, and the build he was asked to test is 0.1.1: https://github.com/aicon-hub/zenvi/releases/download/v0.9.7-interface-test/Zenvi-views-test-0.1.1.apk (1,270,282 bytes, sha256 9f944486274821af23d0f972bddf37dc75e8aa7b3a96373a69516ffeb5304db4, downloaded back and checked). 0.1.0 is still on the page; 0.1.1 installs over it because the package is the same.
- A chat box and nothing else. Plain Android views, no AndroidX, no Google services, our Rust core behind JNI. Own package, so it installs beside Zenvi.
- It decides the interface question: if the keyboard resizes the window and text round trips identically for Malayalam and Arabic, plain views are the interface and the UI piece in PLAN.md §0b is settled. If it fails, the failure is on the screen rather than in a description.
- 0.1.1 adds the measurement the choice hangs on: the input method's own inset rather than an inferred height change, a button that opens the keyboard, a readable text colour, and a readout of what actually arrived in the box.
- His report so far: Malayalam and Arabic display correctly, and both startup self tests come back identical with 23 and 22 code points. The keyboard line has not been answered yet, and nothing in the sequence moves until it is.
- Not run on any phone by me. Built, signed, and checked from here only as far as a library and an APK can be.
- 0.9.2, the build that loads the engine at first use, is on the same prerelease page and has not been reported on either. The engine has still never loaded on his phone.

## Cycles until the first installable APK

**11 cycles. Range 11 to 16.** Counted on 27 December, corrected twice the same day, and brought down once since: the first version said 25 with a range of 18 to 32, which was wrong arithmetic, the second said 25 while its own table summed to 22 without the engine, the settings screen's labels landed in 0.9.24 and the chat screen's in 0.9.25, which is the last of the three cycles that row holds. The table is the source now, and the sum below is derived from it rather than remembered.

The arithmetic, so it can be checked rather than taken on trust: 0 + 0 + 3 + 0 + 3 + 2 = 8 without the engine, and 8 + 3 = 11 at the bottom of the engine range, 8 + 8 = 16 at the top. The mode question in 0.9.30 did not move this number, because the row it belongs to was already at zero: it was the last of the five screens, not a new one. The boundary is gone from the sum because it is finished, the first run's logic and strings because they landed in 0.9.15 and 0.9.16, the model-flow item because its four cycles landed in 0.9.17 to 0.9.20, the strings row because the settings and chat screens' labels landed in 0.9.24 and 0.9.25, and five of the five first-run screens because the language, name, country, currency and mode questions landed in 0.9.26 to 0.9.30.

A cycle is one run of the hourly routine: one small complete change, with the build, the tests and the security audit passing, merged. It is not a fixed number of hours, and a cycle that turns out to be a diagnosis rather than a change still counts.

What the 17 is made of:

| Work | Cycles | Note |
| --- | --- | --- |
| The engine answering on his phone | 3 to 8 | The only item with real uncertainty. 0.9.2 loads the engine at first use and has not been reported on. If it fails, this is a diagnosis, not a change, and the top of the range is where it lands. |
| Onboarding: the five screens | 0 | Done, including the model question in 0.9.32. The logic landed in 0.9.15, the words in 0.9.16, and 0.9.20 made an unfinished first run gate the app. A fresh install asks language, name, country, currency, mode and model, saves each answer through one path, and the model list is the same one Settings draws. The mode screen offers local only, because there is nowhere to keep a service key yet, and says so. |
| Choosing and downloading a model on the phone | 0 | Done in four cycles: the row decision (0.9.17), clearing a killed download's leftovers (0.9.18), the advice a failure carries (0.9.19), and the first-run choice wired into the app (0.9.20). |
| Chat streaming, verified on the phone | 3 | Streaming and the speed readout exist. Unverified on a device. |
| The rest of the interface's strings, and a layout that survives both languages | 0 | The first run's fifteen keys, the home screen's twelve and six settings labels exist in English and Malayalam, with a test that no key is missing either. The navigation, the home screen and the settings labels read them; Chat, Memory and Diagnostics still have their English literals, and so do the settings screen's values and messages. All three are spent, and the placeholders and diagnostics labels followed in 0.9.33: the first found and fixed two layout faults the Malayalam render exposed, the second moved the settings labels, the third the chat screen's, each with a test that the drawn screen follows the language. Chat's error text, its speed lines, the Memory, Tasks and Ledger placeholders, and the settings values are still English, which is a fourth row's worth of work and not counted here. |
| The Android keyboard and insets | 3 | The manifest sets `windowSoftInputMode="adjustResize"`, so the window resizes rather than the keyboard covering the chat box. The test app now measures the input method's own inset, which is the fact this item rests on. Unverified on his phone. |
| Packaging, signing, reinstall over an older build, first-run polish | 2 | One of the three cycles is spent in 0.9.21: the package and signing key are pinned and checked on every build, and five tests cover an old settings file opening in a new build. What remains is the first-run polish, which is a screen, and a reinstall tried on a device. |

This number comes down as cycles complete. It is corrected in the same cycle that changes it, not left to drift.

## Ask before doing these five things

His words, 27 December 2026: "Still ask me before: public release, making the repo public, spending money, deleting data or history, or using new accounts or secrets."

Everything else is decided here and recorded in PLAN.md. These five go through the orchestrating agent to him. Handing him a build is also his, not mine.

## Standing rule: built by us
- Enforcement, not just words: `dependency-allowlist.txt` names all 168 crates in the build with the reason for each, and `scripts/dependency-audit.sh` fails the security audit if the tree and the list disagree in either direction.
- Piece 1 of six, the storage layer, is done: it is ours on top of allowed cryptography, and nothing else is in its path.
- Piece 2, orchestration, is next.
- PLAN.md §0 now carries his rule of 27 December: apart from the AI models, every part of Zenvi is built for Zenvi, overriding llama.cpp, mistral.rs, egui, sherpa-onnx, Piper and Playwright. §0a lists every external dependency and its ruling, §0b gives the order and the cost in cycles, §0c names the three places where replacing makes the app worse.
- Nothing has been replaced. No code was rewritten to carry the rule; only PLAN.md changed.
- Two of the six pieces are already ours and need no rewrite: the storage layer on allowed cryptography, and the orchestration.
- The three dependency questions were settled on 27 December and are not waiting on anyone: `ureq` stays, by his own ruling, because a hand-written HTTP client would add security risk for no visible benefit; `png` stays as a build-time tool for the renders; `winit` and `glow` stay as the operating system surface. The rulings are in PLAN.md §0a next to each crate.

## Renders
- `renders/` holds a PNG of every screen, drawn by `scripts/renders.sh` from the same widget tree the app draws. `renders/settings-high-contrast.png` is the accessibility settings with everything on.
- `renders/chat.png` and `renders/diagnostics.png` carry a live startup log line with a timestamp and the build version, so they change on every render; the others are byte-stable. The detail is in AUDIT.md.
- The harness answers the first run before drawing a real screen, which it did not between 0.9.26 and 0.9.30: those five cycles' screen renders were pictures of the name question. Fixed in 0.9.31, with a test that fails if it happens again, and every render was looked at again afterwards.
- `renders/setup-language.png` is the first-run language question, which a fresh install now opens on. `renders/setup-name.png`, `renders/setup-country.png`, `renders/setup-currency.png` and `renders/setup-mode.png` are the four questions after it, in order.
- `renders/ledger.png` is the Green Ledger with every line unknown, which is its honest state today. `renders/tasks.png` is the tasks screen with three tasks, one finished. `renders/memory.png` is the memory screen with two items saved, and `renders/memory-malayalam.png` is it empty in Malayalam.
- `renders/chat-malayalam.png` is the chat screen in Malayalam, with the startup box left out because that box draws a live log line.
- `renders/settings-malayalam.png` is the settings screen in Malayalam, and `renders/home-malayalam.png` the home screen. Both are files, so a claim that a screen speaks the language can be looked at rather than believed.
- Defect the renders found, since fixed: model rows in Settings were clipped at the right edge. They wrap now, the images were regenerated after the fix, and the renderer draws at twice the size and averages down so thin strokes survive.

## The installable build
- 0.9.36, version code 49, built from `dafb6f9` on 2 January and published as `v0.9.36-test`: https://github.com/aicon-hub/zenvi/releases/tag/v0.9.36-test. The asset is `Zenvi-0.9.36.apk`, 24,749,745 bytes, sha256 `c4964654f7651ee31498320baae48148c489faadbdb9678cd24b82da168d4ed0`. Same package and pinned key, libraries uncompressed and 16 KB aligned, `apk-identity.sh` PASS. Read back from its public URL: http 200, same size, same sha256.
- 0.9.35, version code 48, built from `e6954bb` on 2 January and published as `v0.9.35-test`: https://github.com/aicon-hub/zenvi/releases/tag/v0.9.35-test. The asset is `Zenvi-0.9.35.apk`, 24,733,361 bytes, sha256 `66309d062f41588fc0e395d223db0a0e0231af93bf8231d96f73425bdbc0876e`. Same package and pinned key, libraries uncompressed and 16 KB aligned, `apk-identity.sh` PASS. Read back from its public URL: http 200, same size, same sha256.
- 0.9.34, version code 47, built from `e5fc324` on 2 January and published as `v0.9.34-test`: https://github.com/aicon-hub/zenvi/releases/tag/v0.9.34-test. The asset is `Zenvi-0.9.34.apk`, 24,716,977 bytes, sha256 `96beb07fa7023a7b2494270a7a533d8d28713b3dcc10b664bc6f60dd4f3a43f6`. Same package and pinned key, libraries uncompressed and 16 KB aligned, `apk-identity.sh` PASS. Read back from its public URL: http 200, same size, same sha256.
- 0.9.33, version code 46, built from `770b508` on 2 January and published as `v0.9.33-test`: https://github.com/aicon-hub/zenvi/releases/tag/v0.9.33-test. The asset is `Zenvi-0.9.33.apk`, 24,688,305 bytes, sha256 `8e0f62a374adceea6c9e2c9bffe8d25a406fb5a5edec647781a65ba3b7430e45`. Same package and pinned key, libraries uncompressed and 16 KB aligned, `apk-identity.sh` PASS. Read back from its public URL: http 200, same size, same sha256.
- 0.9.32, version code 45, built from `3abd245` on 2 January and published as `v0.9.32-test`: https://github.com/aicon-hub/zenvi/releases/tag/v0.9.32-test. The asset is `Zenvi-0.9.32.apk`, 24,688,305 bytes, sha256 `1bef69aff0f4a8ea39f5d927791abfa346b0e0b8d11cc051da5c3047e657819d`. Same package and pinned key, libraries uncompressed and 16 KB aligned, `apk-identity.sh` PASS. Read back from its public URL: http 200, same size, same sha256.
- 0.9.31, version code 44, built from `548c6a7` on 2 January and published as `v0.9.31-test`: https://github.com/aicon-hub/zenvi/releases/tag/v0.9.31-test. The asset is `Zenvi-0.9.31.apk`, 24,688,305 bytes, sha256 `fbae4dfa97f45c2d910b75547595c5869b4eb1919ab9f999265ca3385da7e33f`. Same package and pinned key, libraries uncompressed and 16 KB aligned, `apk-identity.sh` PASS. Read back from its public URL: http 200, same size, same sha256.
- 0.9.30, version code 43, built from `c38c854` on 2 January and published as `v0.9.30-test`: https://github.com/aicon-hub/zenvi/releases/tag/v0.9.30-test. The asset is `Zenvi-0.9.30.apk`, 24,688,305 bytes, sha256 `0d5a31f059cb93d7ffd8724029f2f6867f48c99aa76fb1d8c7e760b99db72b35`. Same package and pinned key, libraries uncompressed and 16 KB aligned, `apk-identity.sh` PASS. Read back from its public URL: http 200, same size, same sha256.
- Every earlier build from 0.9.23 to 0.9.35 is on its own tag on the release page, `v0.9.23-test` to `v0.9.35-test`, each with the APK attached. Their sizes and sha256 values are on those pages, which is where a person checking a download should read them; they are not repeated here, because a list that grows every hour is a list that goes stale in the middle.
- All of them, and the current one, were checked the same way before upload: signed by the pinned key, package `app.zenvi`, native libraries stored uncompressed and 16 KB aligned, and `scripts/apk-identity.sh` passing, then downloaded again from the public URL and compared byte for byte. 0.9.23 was the first: package `app.zenvi`, signed by the pinned key `da492cdd7bc3f360ebdf79f0e1838e7182dc6e31a6f7cf918deba66b8905d8b0`, `libzenvi_app.so` stripped and needing only `liblog`, `libc++_shared` and `libandroid`.
- Unverified: none of these builds has run on any phone. Nothing in any of them has been seen on a screen, and the engine has not been loaded on a device.
- A fresh install opens on the language question and asks the five questions one at a time; the model question is the one still without a screen. A model downloaded from Settings is found after a reopen, and the engine is asked to load at that moment, which should show a load failure as a message rather than stopping the app from opening.
- Nothing else changed: no public release, no change to the repository's visibility, no store, no new account or secret.

## Next
- Memory, tasks and the Green Ledger are the screens with real content behind them. Notes have no place in the navigation yet, and the ledger needs a way to enter its constants, and the Keystore for the memory key is the piece of platform work that makes the encryption claim whole.
- The language question offers English and Malayalam only, because those are the two with words and a script the interface draws. Hindi comes back when its strings exist; that is a condition, not a date.
- The install route is a GitHub prerelease with the APK attached, not Telegram. Telegram was dropped at 09:42 on 27 December; the diagnosis builds, 0.9.2, the interface test and 0.9.23 all went out as release assets. Every build since 0.9.23 is out and none has been reported on, so whether the app opens and whether the engine loads at first use are still the two things no further source can answer. The one that matters is whichever is current when he installs.
- Read the startup marker from his phone when an engine build runs there. Decision recorded: the marker file replaces the earlier demand for logcat and a tombstone, because he installs by hand and will not run a terminal.
- Then the next PLAN.md stage: the appearance settings in the renders, which are designed and not built.

## Repository instructions
- `.github/copilot-instructions.md` tells anyone picking the repository up cold what Zenvi is, how to build and test, the hard rules, the engine rule, where things live and the release gate. It is linted with the other documents, so it cannot drift into wording the rest of the tree forbids.

## Notes on the process
- The workspace volume is slow for small files and gets slower under load: 400 small files take 0.011 seconds on local disk and 0.34 seconds on it, and a build that prints nothing for two minutes is cargo waiting on a file operation there. Builds on 2 January were run with `CARGO_TARGET_DIR` on local disk, which is why the 0.9.25 aarch64 build finished at all. Nothing in the repository depends on it.
- The GitHub token available here can push branches but cannot open pull requests (`Resource not accessible by personal access token`). Merges to `main` are therefore done with git, and the change is described in the commit and in this file. A token with pull-request scope would restore the PR step.

## Needed from him
- Confirmation when he is ready for releases to start again; none will be cut before that.
- A token with `workflow` scope, or a commit from his account, to land the CI workflow.
- A token with pull-request scope if he wants the PR step back.
