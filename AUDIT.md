# Audit log

## 2027-01-02 - the data key is wrapped by the Android Keystore
- `apps/zenvi-app/src/keyring.rs` wraps and opens the 32-byte data key with an AES-256-GCM key held by the Android Keystore (alias `zenvi.data.key.v1`, generated on first use with `KeyGenParameterSpec` for encrypt and decrypt, GCM, no padding). The blob written to `data.key.enc` is the cipher's own 12-byte nonce followed by the sealed key; a nonce of any other length is refused rather than stored.
- `sealed.rs` keeps the key store behind one path: a wrapped file that opens is used; a wrapped file that does not open falls back to `data.key` and records why; an existing `data.key` is wrapped and removed only after the wrapped copy reads back identical; a fresh install writes only the wrapped file where the Keystore is available. Which one was used is recorded once, and Diagnostics shows it.
- Tests run here, with no device: `a_wrapped_key_that_cannot_be_opened_falls_back_to_the_key_file`, `a_wrapped_key_with_no_key_file_is_an_error_and_not_a_new_key`, and `a_fresh_install_writes_the_key_file_and_nothing_else_on_this_platform`. The desktop path is the fallback path, so the fallback is what these exercise.
- The JNI bridge was compiled for `aarch64-linux-android` with `cargo ndk` and the build is green. It has not been run: there is no device and no emulator here.
- **Unverified, in one sentence: the Keystore path has never executed anywhere.** What has been established is that it compiles, that its blob framing is checked, and that every failure route leads back to a key file that still opens the data.
- SECURITY.md rule 2 and PLAN.md §14 were rewritten to say this, including the fallback and the lack of a device run, rather than leaving the older claim that the keystore was not wired.

## 2027-01-02 - the speed lines come from the catalogue
- The two lines under the chat that carry numbers were English format strings built in the interface. They are now `chat.first_words` and `chat.speed_local` in the catalogue, with the number substituted, so they follow the chosen language like every other label.
- `the_chat_speed_lines_are_written_in_malayalam_not_english` asserts both keep the `{}` place and that the Malayalam text contains no Latin letters. `every_key_has_malayalam` covers the new keys like the rest.
- `renders/chat-speed.png` and `renders/chat-speed-malayalam.png` were inspected as pixels, cropped to the bottom 110 rows and doubled: both lines are one line each, legible, above the navigation row, with no overlap and nothing cut.
- Limits: the numbers are still Latin digits, which is how the rest of the interface writes them. Nothing has run on a phone.

## 2027-01-02 - a load that runs out of memory names a next step
- `fit::plain_failure` maps the engine's allocation failures to a sentence from the catalogue in both languages; everything else is shown unchanged, so the app never invents a cause. The library's message is logged before the mapping, so the evidence survives the rewording.
- Tests: four real allocation messages each come back as a sentence containing the next step, the Malayalam line differs from the English one, and three non-memory failures come back unchanged.
- `renders/chat-out-of-memory.png` and its Malayalam twin were inspected as pixels. The Malayalam shot was cropped to the bottom 120 rows and doubled, because the wrapped error line sits directly above the navigation row: the three lines and all five navigation labels are fully drawn, with no overlap and nothing cut at the edge.
- The first version of both shots drew "No model" in the header beside a message about loading a model. The harness now sets the model and engine state a failed load implies, and the shots were re-inspected.
- Limits: nothing has run on a phone, and the mapping is only as good as the messages llama.cpp produces; a memory failure worded some other way would pass through in the library's words. That is the intended fallback rather than a gap to close by guessing.

## 2027-01-02 - what the app says while it loads, and a model that cannot fit
- The engine worker reports its step before the work (`engine.stage.loading`, `engine.stage.asking`) and the chat draws the current one. The step is in the diagnostics log before it happens, so a run killed during the load has already named its step.
- A model larger than the memory the device can free is refused before the load, with the size in the sentence and both figures in the log. The check reads `MemAvailable` from `/proc/meminfo`; the comparison is `file <= available`, so it refuses only when the file alone exceeds everything the device can free. A wrong refusal would block a working model, so the boundary is tested in both directions.
- The refusal sentence comes from the catalogue in both languages; the free figure is not in it because it moves while the person reads.
- Tests: `mem_available_bytes` reads the line in bytes and returns nothing for a missing or odd line; `fits` holds at the boundary; `too_big_sentence` differs by language; `a_run_says_it_is_loading_before_it_can_fail` asserts the first event of a real run is the load step and that the run ends with a result.
- `renders/chat-loading.png` was inspected as pixels: the loading line under the composer, wrapping to two lines, with the header chip reading "Local". The first version of the shot drew "No model" beside "Loading the engine and the model", which is a contradiction; the harness now stands up the model and engine state a loading device has, and the shot was re-inspected.
- The first build of this version carried versionCode 53, the same as the build before it: `aapt2 link --version-code` does not override the manifest's own value. The script now writes the code into a copy of the manifest before linking and fails when the built APK's `versionCode` differs from the number the build asked for. Read back from the rebuilt artifact with `aapt2 dump badging`: `versionCode='54' versionName='0.9.41'`.
- Limits: nothing has run on a phone. A load that fails for want of memory after the check passes still shows the library's own words. `/proc/meminfo` is Linux and Android only, and on a platform without it the check is skipped rather than guessed.

## 2027-01-02 - export, and the warning that makes it honest
- Settings exports memories, tasks and the set ledger figures as a JSON file beside the data. Unset figures are omitted rather than written as zero.
- The screen states that the file is not encrypted, in both languages, because an export readable only with the app's key would not be an export.
- The JSON is hand-written and its escaping is tested: quotes, a backslash and a line break in a memory stay inside one string, and the test counts unescaped quotes so an unbalanced document fails. Two more tests cover the content and that the file is written where the screen says.
- `renders/settings-data.png` was inspected as pixels: the button and the warning.
- Limits: there is no import, so this is a file to read rather than a backup to restore. Nothing has run on a phone.

## 2027-01-02 - your data, and deleting all of it
- Settings shows what is stored and where, and deletes all of it behind two taps: the first arms the button and states that it cannot be undone, the second clears memory, tasks and the ledger figures and writes each file empty.
- `clearing_leaves_nothing_behind` covers memory and tasks, both through a reopen, so a clear that only emptied the struct and not the file would fail.
- The counts sentence comes from the catalogue with its numbers substituted, so it exists in both languages rather than being assembled in English in the interface.
- `renders/settings-data.png` was inspected as pixels: the counts, the folder and the button.
- Limits: there is no export, so "view, export and delete" in SECURITY.md rule 3 is now view and delete. Nothing has run on a phone.

## 2027-01-02 - the six-hourly review, run at 18:25
- The app told the person that a screen which exists does not: the home line still listed the Green Ledger as not built, four versions after it was built. Fixed, with the two that are genuinely missing, voice and PDF reading, kept.
- Five stale claims in STATUS: the home screen's list, "voice, memory, tasks and the Green Ledger: not built", the appearance paragraph calling themes, text size and high contrast unbuilt when all three ship, the strings row still saying Chat, Memory and Diagnostics carry English literals, and the Next line naming the appearance settings as the next stage when most of them are built.
- Tests that never run in the gate, now written down rather than discovered by someone reading the code: three are marked `#[ignore]` and are the only ones. Two in `zenvi-core/src/net.rs` download a real file over TLS and check the request log, which the gate cannot do without a network. One in `zenvi-infer/src/linked.rs` runs a real model and needs `ZENVI_LLAMA_MODEL` and the llama.cpp build. Everything else runs in `scripts/test.sh`.
- Checked and found sound: the release page's newest prerelease is `v0.9.37-test` with its APK attached; the render count in the test matches the files; `cpu-features.sh` and `bench.sh` are informational and say so in this file; the security audit's `|| true` uses are in grep pipelines where an empty result is the expected clean case, not in a check that decides pass or fail.

## 2027-01-02 - the ledger's constants
- Eight figures are stored in their own sealed file: server speed, server power, PUE, data-centre and grid water, electricity price, and the two API prices. Four tests cover the round trip, clearing an empty field, refusing text that is not a number without losing the old value, and refusing a negative number.
- `the_ledger_asks_for_the_next_missing_figure` asserts that with all eight entered and no local measurement, every line's reason is "no local energy measurement". That is the property that makes the form useful: the screen names the next thing to do.
- The line above the ledger no longer says nothing is set, because after this it can be false; it states the requirement instead.
- `renders/ledger-constants.png` was inspected as pixels: the reasons moved on and each field shows its value and "set".
- Limits: the eight field labels are English, because they name figures in the formulas. Nothing measures local energy yet, so the ledger still cannot show a saving. Nothing has run on a phone.

## 2027-01-02 - SECURITY.md corrected, and the per-release list removed again
- SECURITY.md rules 2 and 3 described a keystore that is not wired and encryption without its limit. Both now carry the same sentence as PLAN.md §14 and this file: the key is 32 random bytes in `data.key` at owner-only permissions, sandboxed by Android with `allowBackup` false, and a rooted device or an extracted app folder can read it. Rule 3 also says what "view, export and delete all of it" means today: view and delete exist on memory and tasks, export does not exist, and notes do not exist.
- A privacy document that describes something the code does not do is worse than one that says less, so the rule text and the code now say the same thing.
- The per-release size-and-sha256 list had grown back in STATUS.md to fourteen entries after being removed in 2f4f611 for going stale hourly. The section now states how every build is checked and points at the release pages, which own those numbers, and repeats none of them.
- Who ran what: the memory, tasks and sealed-file suites are run by `scripts/test.sh` in this loop's own gate on every cycle, and were green on the cycle that added each of them. The independent review has not completed a test run in its last two windows.

## 2027-01-02 - the Green Ledger screen
- The screen draws `zenvi_core::ledger::ledger_lines` with every input absent, so all three lines are unknown with their reasons, each with its formula and provenance.
- `the_ledger_says_unknown_rather_than_zero` asserts three lines, each unknown, each rendering as "unknown". That is the property this screen exists to keep.
- Provenance is decided on the screen: an unknown figure shows "unknown" rather than the provenance its formula would have had, because "estimated from a stated constant" beside "unknown" describes a number that is not there.
- `renders/ledger.png` was inspected as pixels.
- Limits: no way to enter the constants, and nothing measures local energy yet, so the ledger cannot show a saving. Nothing has run on a phone.

## 2027-01-02 - tasks, and the sealed file moved out of memory
- Tasks are stored in their own sealed file, through the same `sealed.rs` that memory now uses, so there is one key, one seal and one atomic write rather than two copies.
- Four tests cover the round trip, done and undone, delete with an empty title refused, and the file on disk not containing the words. `sealed.rs` adds three: lines round trip and are unreadable on disk, a key of the wrong length is refused, and escaping survives a line break and a backslash.
- `renders/tasks.png` was inspected as pixels: three tasks, one finished and drawn quiet with Put back, and the field and disabled Add.
- Limits: due dates and reminders are not stored, because no screen can set or show them. The key is still a file rather than the Android Keystore. Nothing here has run on a phone.

## 2027-01-02 - memory, sealed with a key file
- Memory is stored in one file sealed with AES-256-GCM from `zenvi-core/src/store.rs`, written through a temporary file and a rename. Six tests cover the round trip, a delete that persists, an empty line refused with nothing written, a line break staying one record, the file on disk not containing the words, and a different key failing to open it.
- The key is 32 bytes from the operating system in `memory.key`, created with mode 0600 and refused rather than padded if it is the wrong length. The limit is stated in PLAN.md §14 and here: a rooted device or an extracted app folder can read the key, and therefore the file. The Android Keystore is where the key belongs and is not wired yet.
- `renders/memory.png` was inspected as pixels: two items, a Delete beside each, the field with its hint, and a disabled Add.
- Limits: notes, tasks and the Green Ledger have no screen. Nothing here has run on a phone.

## 2027-01-02 - the placeholders and the diagnostics labels
- Seven more strings are keys: the Memory, Tasks and Green Ledger placeholders, and the diagnostics title, Copy, Probe the engine and the request count. English and Malayalam, English as the fallback.
- `renders/memory-malayalam.png` was inspected as pixels: the placeholder line and the navigation are Malayalam.
- Limits: the chat screen's error text and its two speed lines are still English, because they are built from numbers and need a format rather than a label. The Memory, Tasks and Ledger screens still have no content.

## 2027-01-02 - the model question, and the first run is whole
- The model list is one method used by Settings and by the first run, so the two cannot drift. The first run's copy remembers the choice as the answer and saves it.
- `choosing_a_model_finishes_the_first_run` answers all five questions through the app's save, reads them back through the settings file the app loads at startup, and asserts the first run is complete.
- `renders/setup-model.png` was inspected as pixels: three rows, two downloads, one "does not fit" with both figures.
- Limits: this proves the flow, not the engine. A downloaded model has still never been loaded on a phone, and the first question's list is still two languages because Hindi has no words yet.

## 2027-01-02 - Hindi withdrawn, and the harness answers the first run
- The language question offered Hindi, whose script draws correctly but which has no strings in this build. A Hindi speaker would have tapped their own language and been given English. It is withdrawn from `i18n::DRAWABLE` until it has words; the line under the list now names both reasons a language can be missing.
- The render harness built the app in first-run state and then drew whichever tab it was asked for. Since the gate landed in 0.9.26 the gate won, so every screen render drew the name question: `chat.png`, `chat-malayalam.png`, `settings.png` and the rest were pictures of a setup screen. The harness now answers the first run first, and `the_harness_answers_the_first_run` fails if it stops.
- Consequence for earlier claims: the two tests that compare an English and a Malayalam render were, for those five cycles, comparing two setup screens. They passed, and they were checking the wrong thing. Both now compare the screens they name and still pass.
- Every render was inspected again after the fix: chat, settings and the setup screens show what their names say.

## 2027-01-02 - the six-hourly review, run at 12:25
- Checked STATUS, AUDIT, CHANGELOG and ORCHESTRATOR against the tree and the releases. Found six stale claims, all corrected in one commit:
  - The STATUS header pinned 0.9.23 as the current build. It now names no version and points at the section that owns it, because a version in the header goes stale every cycle.
  - The Done bullet said the current build was 0.9.24.
  - The onboarding row held three generations of edits in one cell, one of which said "It is not a screen. A fresh install still opens on Home" while the five screens existed.
  - The Next section said the 0.9.23 build was the one waiting on his phone.
  - The installable-build section said a fresh install opens on Home because the setup screens do not exist, and carried an orphaned read-back bullet with 0.9.23's numbers.
  - The CPU-features paragraph quoted 2225, which is the count from before the script's own regex fix recorded in this file; the number is now left to the script.
- The per-release list in STATUS had grown to eight entries of size and sha256, one per hour. It is now the current build in full plus a line pointing at the release tags for the rest, because the release page already owns those numbers.
- The render count in this file said eight screens; the test asserts sixteen. Both the count and the fact that it is asserted now say so.
- Checked and found sound: the release page's newest prerelease is `v0.9.30-test` with its APK attached, matching STATUS; `cpu-features.sh` is informational by design and that is written down here; no other document claims a fresh install opens on Home.

## 2027-01-02 - the mode question
- The fifth first-run question has a screen: local is offered and works, cloud is disabled with the reason beside it because there is nowhere to keep a service key yet.
- `renders/setup-mode.png` was inspected as pixels: the question, the enabled row, the greyed row and the reason.
- Limits: the model question has no screen. Cloud cannot be chosen in any build yet, and that is a limit of the build rather than of this screen. Nothing has run on a phone.

## 2027-01-02 - the currency question
- The fourth first-run question has a screen: three letters, a hint, Continue disabled until it is three letters, uppercased before it is saved.
- `a_currency_answer_must_be_three_letters` checks the same predicate the button uses for empty, two letters, three letters, four letters and digits.
- `renders/setup-currency.png` was inspected as pixels.
- Limits: mode and model have no screen. Nothing has run on a phone.

## 2027-01-02 - the country question
- The third first-run question has a screen: two letters, a hint with an example, and Continue disabled until the answer is two letters. The answer is uppercased before it is saved.
- `a_country_answer_must_be_two_letters` checks the same predicate the button uses for empty, one letter, two letters, three letters and digits.
- `renders/setup-country.png` was inspected as pixels: the title, the field and the disabled button.
- Limits: a country name in words is not accepted, because that needs a list of every country in every language. Currency, mode and model have no screen. Nothing has run on a phone.

## 2027-01-02 - the name question
- The second of the five first-run questions has a screen: a field, a Continue button that is disabled until something is typed, and Enter as an alternative.
- Answers are saved through one method that reports a failed write on the screen and in the log, rather than losing the answer. The language question uses the same path.
- `an_answer_is_saved_as_it_is_given` writes through the app, reads back through the settings file the app loads at startup, and checks the next question is the country. Reading back the struct would have proved nothing about the file.
- `renders/setup-name.png` was inspected as pixels: the title, the field with its hint, and the greyed-out button.
- Limits: country, currency, mode and model have no screen, and none of this has run on a phone.

## 2027-01-02 - the first run's first screen
- A fresh install opens on the language question rather than on Home. Choosing a language saves it and advances the step; the four questions after it say their screens are not built rather than showing a control that does nothing.
- The render showed that the app was offering languages it cannot draw: Tamil, Japanese and Chinese came out as empty boxes, Arabic and Hebrew reversed and unjoined, because the bundled fonts do not cover those scripts and the layout has no bidi ordering or Arabic shaping. The list is now the three the interface draws correctly, with a line saying why the others are missing. That limit was true before this change and unstated; now it is a short list and a sentence on the screen.
- `renders/setup-language.png` was inspected as pixels, and `the_first_run_screen_is_not_the_home_screen` fails if a fresh install draws Home.
- Limits: the name, country, currency, mode and model questions have no screen. Nothing here has run on a phone.

## 2027-01-02 - the chat screen in Malayalam
- Six labels on the chat screen come from the catalogue by key, and the opening message is drawn from the catalogue at draw time, so it follows a language chosen after the app was built.
- `renders/chat-malayalam.png` was inspected as pixels: the greeting, the composer hint and Send are Malayalam, and nothing is clipped. `the_chat_screen_follows_the_language` compares the English and Malayalam renders and fails if fewer than one byte in two hundred differs.
- The startup box is left out of that render and out of both images the test compares, because it draws a live log line with a timestamp that differs between any two runs. A test that included it would pass whether or not the labels followed the language.
- The render exposed a layout fault that no test could: the composer's field took the whole row and pushed Send off the screen at phone width, so there was no Send to press. The field now leaves the button its measured width, and the Malayalam label fits where a fixed number would have cut it.
- Limits: the chat screen's error text, the speed and first-words lines, and the Memory, Tasks and Green Ledger placeholder lines are still English.

## 2027-01-02 - the settings screen in Malayalam
- Six labels on the settings screen now come from the catalogue by key, in the language the first run chose, falling back to English. They are the engine switch, Appearance, Text size, High contrast, Diagnostics and request log, and Models.
- The proof is a file and a test, not a sentence: `renders/settings-malayalam.png` was inspected as pixels and shows the six labels in Malayalam with nothing clipped, and `the_settings_screen_follows_the_language` compares the English and Malayalam settings renders and fails if fewer than one byte in two hundred differs. A catalogue entry alone would have passed a test that only walked the keys.
- The chat and diagnostics renders are not byte-stable: both draw a real startup log line, which carries a Unix timestamp and the build version, so those two files change on every render. Settings and home are byte-stable. Checked by decoding the committed 0.9.23 render and the 0.9.24 one and finding the differing rows confined to the Startup box and the log, then reading the new image and seeing the timestamp and `0.9.24` in it.
- Limits: the values on that screen are still English (the engine name, the model path, the models folder), and so are the model row actions and the messages that report a setting that could not be saved. Chat, Memory and Diagnostics still carry English literals throughout.

## 2026-12-28 - the install pin fails closed
- `scripts/apk-identity.sh` refused to run without `platforms/android/identity.txt` from this change. Before it, a missing pin was recreated from whatever APK was passed, so the check could be reset by the build it was supposed to guard.
- The security audit now fails when the pin is absent or does not name both the package and the signer.
- Verified both ways against a real APK: missing pin exits non-zero with the reason, present pin passes.
- The changelog no longer carries the cycle count, so the only place it lives is `STATUS.md`.

## 2026-12-27 - the interface in Malayalam
- The navigation and the home screen take their words from the catalogue by key, in the language the first run chose, falling back to English until it is answered. A key without Malayalam fails the gate, so a new label cannot land in English only.
- Rendering the home screen in Malayalam found two layout faults that English hid: five equal slots that ignored the gaps between them, which pushed the last label off the screen, and a label wider than its slot drawn overflowing. Both are fixed, and the width is measured rather than estimated from a character count.
- Limits: Settings, Chat, Memory and Diagnostics still carry English literals, so "the interface speaks Malayalam" is true of the navigation and the home screen and not yet of the rest. The settings screen's labels followed on 2 January; its values, row actions and error messages did not.

## 2026-12-27 - the upgrade and reinstall path
- The package name and signing certificate are pinned in `platforms/android/identity.txt` and checked against every built APK by `scripts/apk-identity.sh`, which the Android build runs after signing. Android installs an upgrade in place only when both match, so a change here would force an uninstall and take the person's settings, model and history with it.
- The check was tested in both directions: it passes on the 0.9.2 APK and fails on the interface test APK, which shares the key under a different package name.
- The settings half of an upgrade is covered by five tests with synthetic files: one line from an older build still opens, a value from a newer build survives a write, Windows line endings and a missing final newline read correctly, a duplicated key converges to one line, and a truncated file costs only the cut line.
- Limits: nothing here proves an install over an older build on a phone, which needs the phone. It proves the two properties Android checks.

## 2026-12-27 - the first run, wired in
- The app reads the first-run answers at startup and reports an unfinished first run as unfinished, in the person's language, instead of failing later with "no model found".
- A chosen model is used only when the file exists on disk; a missing file falls back to looking in the models folder rather than pointing the engine at nothing.
- Step titles come from the strings catalogue by step. A test checks every step has a title and that no two steps share one, so a screen cannot invent its own order.
- The first run gates the setup flow and not the engine, so an existing model still answers while setup is unfinished.

## 2026-12-27 - what a failed download tells the person
- A failure now carries a recovery: retry, free space, or stop. The rule is in the core next to the error itself, so every interface gets the same advice and none has to parse a message.
- A checksum mismatch or a file that is too long is never presented as retryable. Retrying cannot turn a different file into the right one, and offering it would teach the person to click through the one warning that matters.
- A full disk is recognised from the operating system's own message and is not offered as a retry, because it would fail identically.
- Five cases tested: short file, wrong checksum, too long, no space, dropped connection.

## 2026-12-27 - leftovers from a killed download
- A download writes to a `.part` file and is renamed only after its size and checksum match, so a finished model file is always one that was verified. That was already true.
- What was missing: a process killed mid-download leaves the `.part` file, because the failure paths that remove it never run. Starting the same model again now clears its own parts first, and only its own: a finished file and another model's partial file are left alone.
- The bytes cleared go to the diagnostics log, so the cleanup is visible rather than silent.
- Tests use real files in a temporary folder and no network. One of them caught a real mistake in the first version: the size was measured after the file was removed, so it reported freeing nothing while deleting a file.

## 2026-12-27 - one rule for what a model row offers
- The decision "use it, download it, or leave it" is in `zenvi-core/src/library.rs`. The Settings list calls it, so the screens and the tests cannot disagree about whether a model fits, and a second interface would ask the same function.
- A blocked row carries both figures it compared, and the interface prints them. A verdict without figures cannot be checked, which is the fault that was fixed once already in the memory line.
- A model already on disk can be used regardless of the memory figure: it is here, and refusing it would be a claim the device contradicts.
- Licences print in their written form rather than the debug form of the enum, and a model with its own terms shows those terms rather than the word Custom.

## 2026-12-27 - the first run's words
- Strings are keys with translations, not literals in a screen, so a missing translation is a failing test rather than a line someone notices in English later.
- Every key must have English and Malayalam and neither may be empty. A language with no entry falls back to English, and a test asserts a key name is never shown.
- Coverage is counted from the table itself, and a language marked Tested that is not fully written is flagged. The interface can therefore label Beta honestly rather than by guess.
- Limits, stated plainly: the Malayalam was written here, not by a native speaker, so "complete" means every key has text, not that the text is right. That is why the language stays Beta until someone reads it.

## 2026-12-27 - first-run logic
- The first run lives in `zenvi-core/src/onboarding.rs`, with no drawing, no file access and no device access. The interface asks it which question is next; it cannot skip one, because the order is computed from the answers rather than driven by the screen.
- Cloud cannot be selected without a key. The refusal is a value the interface can show, not a panic and not a silent fallback to local, so the person is told why rather than finding out later.
- A model fit is `Unknown` when the device's memory cannot be read. Nothing claims a model fits or does not fit on a guess.
- Saving the first run writes one line per answer through the same settings writer as everything else, so a name with a line break cannot forge a second setting. Tested, along with the theme and engine lines surviving a first run.
- No new file, network or permission surface. Nothing is uploaded; the answers stay in the app's own settings file.

## 2026-12-27 - the engine's life outside the interface
- `engine.rs` owns the backend choice, loading, the first-token marker, the speed figure and the failures. The interface asks for an answer and polls events, so a different interface gets the same markers, the same speed figure and the same error text without copying any of it.
- The startup markers are a function argument, not a global lookup, so the one diagnosis path on his phone keeps working whichever interface runs it.
- Three tests cover the state machine with no model and no device: a finished answer ends the run and reports once, a failure ends it and keeps its reason, and an engine that is off or missing says so in words.
- The worker no longer repaints the interface, so no drawing knowledge remains in the engine path. That also means a stalled repaint can no longer be mistaken for a stalled engine.

## 2026-12-27 - model downloads outside the interface
- `downloads.rs` runs the worker thread and owns the progress state. The interface asks for a model and polls for events, so a different interface runs the same downloads without copying the thread or the checksum logic.
- The pinned checksum is still enforced by the core's download function, not by the interface and not by this module, so moving the code did not move the check.
- Two tests exercise the state machine with no network: a finished download stops running and reports once, and a second start is refused while one is running. A third would need a network, so there is none.
- The download thread no longer repaints the interface, which removes the last piece of drawing knowledge from the worker.

## 2026-12-27 - what the interface test app has shown so far
- His phone, 0.1.0: the Malayalam and Arabic sample lines render shaped and in the right order, and both startup self tests report identical with the same number of code points in and out (23 and 22). That is the JNI text bridge verified on the device it matters on, not on a host.
- Not shown: whether the window resizes for the keyboard. 0.1.0 only wrote that line after a change of more than 100 pixels, and the line was empty in both screenshots, which is ambiguous between "the keyboard never opened" and "the window did not resize". 0.1.1 reads the input method's own inset instead, so the ambiguity is removed rather than argued about.
- 0.1.0 drew typed text in the theme's near-black on a dark background. Fixed in 0.1.1. A test screen whose text cannot be read is worse than no test screen.

## 2026-12-27 - settings outside the interface
- The settings file is read and written by `settings.rs`, which has no drawing code in it. The interface calls it and nothing else does.
- Its tests moved with it: a missing file means the default rather than an error, writing one value keeps the others, a value is replaced rather than repeated, and the engine switch reads back. They are in the same module as the code, so they cannot drift from it.
- No new file, network or permission surface: same file, same lines, same defaults.

## 2026-12-27 - a memory claim that could not be checked, and a renderer that misdrew a name
- The model row said "does not fit this device" without saying what it compared. The budget was 60 percent of total memory, computed and discarded, so neither he nor a reader could check the verdict. It now states both figures, and the budget is total memory less a reserve of a fifth held between 512 MB and 2048 MB.
- Tested: a 6 GB phone allows a 2100 MB model and refuses a 6500 MB one, and the answer does not change with free memory. The old code would have refused the 2100 MB model on a 3.4 GB machine while claiming the device could not hold it.
- The renderer is now one function shared by the screens and a test, and the test draws "Qwen2.5 7B" and "Owen2.5 7B" at the app's body size and fails if the images match. The fault is caught by the gate rather than by a reader noticing.
- The offscreen renderer dropped thin strokes at small sizes, which drew "Qwen2.5" as "Owen2.5". Identified by rendering the same screen at twice the size, where the glyph was correct, which ruled out the string and the font. The renderer now supersamples. This was never the app's drawing path: the phone draws through the GPU.

## 2026-12-27 - what his phone has actually shown
- 09:49, from the `v0.8.0-diagnosis` prerelease, his words: "A is not opening but b is opening". A carries llama.cpp, B does not. Recorded here because a claim about what has run on a device is the one claim this project must never get wrong, and this is the only one there is.
- What it establishes: the app shell opens on his phone with the engine absent, and the process dies before the app's first marker when the engine is present. What it does not establish: the cause. It was never diagnosed, and no engine build has run there since.
- 0.9.2, which loads the engine at first use rather than linking it, is published and unreported. Until he says otherwise, the engine has never loaded on his phone.

## 2026-12-27 - interface test APK
- Package `app.zenvi.views`, signed with the same key as Zenvi, `minSdk` 26, `targetSdk` 35, 16 KB aligned, one native library for arm64.
- Checked in the built APK, not inferred: the JNI entry point `Java_app_zenvi_views_MainActivity_roundTrip` is in the dynamic symbol table (GLOBAL), the native library needs only `libm`, `libdl` and `libc`, and the manifest declares no permissions at all, so the app cannot reach the network or the filesystem.
- The text bridge uses `GetStringChars` and `NewString` with UTF-16 and a strict `String::from_utf16` in Rust. A lossy conversion was deliberately not used, because it would turn a real fault into a silent substitution.
- Not verified: it has never run on a phone. Nothing here proves the keyboard resizes the window, that Malayalam is shaped, or that the app installs on his device.

## 2026-12-27 - the dependency list is a gate
- New check inside the security audit: the real dependency tree, from `cargo tree`, is compared against `dependency-allowlist.txt` in both directions. An unlisted crate fails the audit, and so does a listed crate that has gone, which keeps the file a record rather than a wish list.
- The file was generated from the tree on the same day, 168 crates, each grouped under the direct dependency that pulls it in, so the reason for each is visible without a second lookup.
- Limits, stated plainly: the check reads crate names, not code. It cannot tell whether a listed crate is being used for what its line says, and it does not vet a crate that is already listed. It stops quiet additions, which is what it is for.
- The check needs no network: `cargo tree` reads the lock file and the local registry.

## 2026-12-27 - offscreen renderer
- The renderer draws the app's own widget tree: `eframe::App::update` was reduced to a single call to `App::draw`, and the renderer calls that same method. There is no second interface to drift.
- It runs in the test suite: every render must produce a PNG with more than one colour, and the accessibility render must differ from the plain one in at least a twentieth of its bytes. A blank render fails rather than passing quietly. The count is asserted rather than left to the loop, so a render that quietly stopped being written fails the test: it was eight when this was written and is sixteen now, and that number lives in the test where it is checked.
- The `png` crate is already in the dependency tree through eframe, so the encoder adds no new code to build and keeps each image in the tens of kilobytes instead of 1.3 MB.
- The renderer touches no network, no permissions and nothing outside a temporary folder and the output directory.

## 2026-12-27 - high contrast
- The switch replaces egui's visuals with a high-contrast set and puts back the originals, held once per process, when it is turned off. Nothing else in the app changes colour, so there is one place to look.
- The claim "higher contrast" is arithmetic, not opinion: WCAG relative luminance is computed in the app and a test asserts the body text reaches at least 7 to 1 against the panel with the setting on, and beats the default. A second test asserts the setting leaves the theme line alone.
- Disabled controls are drawn with a white outline rather than a faint grey, so state is not carried by contrast alone.
- No new network, file or permission surface.

## 2026-12-27 - settings file and text size
- One writer replaces a single `key=value` line and keeps every other line. Before this, three controls shared a file that each of them rebuilt from scratch, so using one silently discarded the others; the engine switch really did drop the theme. Tested by writing all three settings and reading all three back after each write.
- Text sizes are absolute multiples of egui's own starting sizes, held once per process, so repeated changes cannot compound into unreadably large or small text. Tested on a real egui context: Extra large is larger than the default, and returning to Default restores the starting size.
- No new network, file or permission surface.

## 2026-12-27 - the engine no longer loads with the app
- The app's library no longer depends on the engine's libraries. Checked in the built APK: `libzenvi_app.so` needs `liblog.so`, `libc++_shared.so` and `libandroid.so` only, and its init array has 3 entries instead of 11.
- Every engine function the shim calls is resolved once, with `RTLD_NOW`, so a missing symbol fails at the marked load rather than at a later call with no marker near it. A failed load returns the loader's own message to the app.
- The engine switch now means what it says: with the engine off, no engine library is loaded at all, because nothing links it.
- A strip of the engine libraries still happens and still fails the build if a symbol table survives.
- Not verified on a device.

## 2026-12-27 - appearance settings
- One theme value saved in `settings.txt` beside the engine switch. Writing the theme keeps the engine line, and writing the engine switch keeps the theme; both were tested, because a settings file that loses one value when the other is written is a bug people notice late.
- An unknown or absent theme falls back to Amber rather than failing to start.
- The accent is applied to the navigation and the state chip, which is every place the old constant was used.
- Not verified on a phone: the screens have never been seen running on a device.

## 2026-12-27 - shared llama.cpp and per-CPU backends in the APK
- `ZENVI_LLAMA_SHARED_DIR` makes the crate link `libllama.so`, `libggml.so` and `libggml-base.so` instead of the static archives, and `build-android.sh` copies every `.so` from that directory into the APK.
- Verified on the built APK: `apksigner verify` passes, `zipalign -c -P 16 4` passes, `unzip -l` shows 12 native libraries, and `readelf -d` on `libzenvi_app.so` lists `libllama.so` and `libggml-base.so` among the needed libraries, so the app really does load the shared engine rather than a static copy.
- Per-library instruction counts were taken with `llvm-objdump -d`: the armv8.0 backend has no dot-product instructions, armv8.2 has 1147, armv8.6 adds 260 int8-matrix, armv9.0 has 1324 and 434. The set is genuinely varied.
- The 112 MB APK was symbols, not code: `llvm-strip --strip-unneeded` takes libllama.so from 55.9 MB to 5.5 MB. The build now strips every shipped library and fails if `llvm-readelf -S` still finds a `.symtab` in any of them.
- Result: 24,618,673 bytes, `apksigner verify` passes, `zipalign -c -P 16 4` passes, 12 native libraries, and the per-backend instruction counts are unchanged by stripping.
- Unverified: whether Android actually loads the chosen backend on a phone. That needs a device.

## 2026-12-27 - arm64 CPU variants, and CI refused
- `scripts/build-llama-android.sh` configures llama.cpp with `GGML_BACKEND_DL=ON` and `GGML_CPU_ALL_VARIANTS=ON` and builds. The NDK toolchain file lives at `$NDK/build/cmake/android.toolchain.cmake` in r27c, not under `toolchains/llvm/prebuilt`, which the first attempt got wrong.
- Each produced library was disassembled with `llvm-objdump -d` and counted for dot-product and int8-matrix mnemonics. The counts rise with the architecture level, so the variants are genuinely different builds rather than seven copies of the baseline.
- CI: pushing `.github/workflows/checks.yml` is refused by GitHub with `refusing to allow a Personal Access Token to create or update workflow ... without 'workflow' scope`. The file is kept outside the repository at `/workspace/zenvi-pending/checks.yml`; nothing was worked around.

## 2026-12-27 - the seed, and three files that described a different repository
- The sampler chain was built at load with `llama_sampler_init_dist(42)`, so every answer to the same question was identical for ever. It is now built per call from the temperature in the request and a seed the app takes from the clock at load. Evidence: the real-model test produced a different sentence on the next run.
- STATUS.md "What a user can do today" described a home screen with a line saying the engine is off; the screen shows a "No model" chip and a not-built line. It also opened by saying the app opens on a phone, while the build sent at 01:14 carries the engine and no engine build has opened there. Rewritten to describe the screens that exist.
- STATUS.md "Next" still asked for work that had shipped (the artifact version check, the home surface, bottom navigation) and still demanded logcat and a tombstone before an engine build went to his phone, when one went at 01:14 without either. Replaced with what is actually next, and the marker-file approach is recorded as the decision that replaces the logcat rule.
- CHANGELOG had two `## 0.8.1` sections and then a run of numbers out of order. Renumbered chronologically and sorted newest first; one version number now names one change.
- The renders sent on 26 December were never answered. STATUS.md now says so and calls them a proposal, because nothing in the repository should read as approved design.
- `scripts/cpu-features.sh` counted `fmla` and `mla` without checking for a vector register, so scalar float multiply-adds were included. It now matches `fmla|mla` followed by a `v` register: the arm64 count moved from 2225 to 2128. The dot-product and int8-matrix counts use distinct mnemonics and were unaffected, so the finding that the arm64 build is baseline stands.

## 2026-12-27 - CPU instructions in the artifact
- `scripts/cpu-features.sh` disassembles every native library in an APK with the NDK's `llvm-objdump` and counts dot-product, int8-matrix and NEON multiply-add instructions. Informational, never failing: an empty count is a fact about the build.
- On the 0.8.0 engine APK: `libzenvi_app.so` has 2225 NEON multiply-adds and no dot-product or int8-matrix instructions; `libc++_shared.so` has none of any, as expected for a runtime library.
- On the host builds, the same check shows the generic build with no vector float instructions at all and the native build with 2777, which is the same finding that the speed measurement produced, reached from the binary instead of the clock.
- Decision recorded: dot-product and i8mm are not switched on globally, because a phone without them would crash. Runtime dispatch over several CPU variants is the safe route and is the next engine task.

## 2026-12-27 - the slow linked engine, explained
- The gap between 3 pieces per second through the shim and 57 tokens per second through the command-line build is a build configuration, not the engine: `build-host/CMakeCache.txt` shows `GGML_NATIVE=OFF` with `GGML_AVX`, `GGML_AVX2` and `GGML_AVX512` all off. Recorded in STATUS.md so the numbers are not read as the engine's speed.
- The sampler chain had a temperature sampler followed by a greedy one, which makes the temperature meaningless. Replaced with temperature then a distribution with a fixed seed; the real-model test still produces text and still terminates.
- `ZENVI_TEST_THREADS` lets the same test measure one thread and four, so a phone's realistic thread count can be compared on any machine.
- The native rebuild is done: `GGML_NATIVE=ON`, and the same test now measures 39.0 pieces per second at one thread and 30.4 at four on this one-CPU machine, first words in about 100 ms. The generic build's 3.0 was a build configuration, confirmed by the rebuild rather than argued from it.
- Fixed the shim's include path, which assumed the build directory was named `build-host` or `build-android` and broke on `build-host-native`.

## 2026-12-27 - first-word latency, and a slower linked path
- `LlamaLinked` records the moment the first piece arrives and reports it as `first_token_ms`; zero still means "not known" and the screen shows nothing in that case.
- Re-ran the real-model test after the change: the engine still generates text, and the measurement is 1405 ms to the first piece.
- Found while measuring: the linked engine at one thread produced 3.5 pieces per second where the command-line engine with four threads produced 57 tokens per second on the same machine. That gap is recorded in STATUS.md rather than smoothed over; thread count is the first suspect.

## 2026-12-27 - Windows and macOS attempted, not achieved
- `cargo check --workspace --target x86_64-pc-windows-msvc` and the same for `aarch64-apple-darwin` both stop in `ring v0.17.14`'s build script, which compiles C for the target and needs a C toolchain this machine does not have for either.
- Recorded as unbuilt rather than unverified. Nothing about Windows or macOS is claimed in STATUS.md, README or the CHANGELOG beyond "not built".
- The crate that blocks is named, so the next attempt knows to use a runner with the toolchain rather than to look for a code fault.

## 2026-12-27 - the C++ probe build
- `ZENVI_PROBE_CXX=1` builds a shim that pulls in `libc++_shared.so` through `std::string` and does no work, so a load failure can be attributed to the runtime rather than to llama.cpp.
- The probe APK was checked: `readelf -d` lists `libc++_shared.so` as needed, the packaged zip contains it, the library contains the probe symbols, and it is stored uncompressed and 16 KB aligned.
- Found and fixed while doing it: the packaging step copied the C++ runtime only when an engine build directory was set, which would have made the probe APK fail to load for a reason unrelated to the question it exists to answer.
- Not verified on a device. The probe is a diagnostic, not a feature.

## 2026-12-27 - permissions, the storage path, the lint, and a public correction
- Removed `RECORD_AUDIO`, `POST_NOTIFICATIONS` and `SCHEDULE_EXACT_ALARM` from the manifest. Nothing in the app records audio, posts a notification or schedules an alarm, and a permission asked for and never used is a claim about behaviour that does not exist. `INTERNET` stays because model downloads use it.
- Removed the hardcoded `/storage/emulated/0/Android/data/dev.zenvi.app/files/models` path, which named a package that is not this one. Android supplies the real directory through the activity, and guessing it was the only reason that string existed.
- `style-lint.py` now counts a missing file as a failure instead of skipping it, and the lint list includes `STATUS.md` and `ORCHESTRATOR.md`, the two files carrying the most claims. Checked both ways: the full list passes, a missing file exits 1.
- Corrected the public 0.6.0 release note, which still asserted that the engine was what killed the app. It now says the cause is unknown and why the earlier conclusion was not supported.

## 2026-12-27 - startup markers
- `zenvi_core::startup::Marks` appends a line and flushes and syncs it before returning, so the caller can mark a step and then take it. Tests cover order, that a separate reader sees the line immediately, a missing file, and trimming that keeps the newest lines.
- The file is in the app's own data directory, which survives reinstalling a different build of the same package; that is what lets a build without the engine read what an engine build wrote.
- 0.8.0 carries the engine: the packaged library needs `libc++_shared.so`, `liblog` and `libandroid`, is stored uncompressed, 16 KB aligned, versionName 0.8.0, versionCode 9, and the artifact version check passed.
- Nothing in this change has been run on a phone. The marker mechanism is the thing that will report on itself when it does.

## 2026-12-27 - the log file, and the version in the artifact
- `requests.log` is now capped: past twice `MAX_FILE_LINES` (5000), the oldest lines are dropped when the file is rewritten. A test builds a file over the cap and checks it comes back at the cap. The comment on the in-memory cap no longer claims to protect the disk.
- SECURITY.md and the CHANGELOG said a failed download is logged with the bytes it managed; the code writes zero. The wording now matches the code, because a privacy document that describes something the code does not do is worse than one that says less.
- The Android build now reads `versionName` out of the signed APK with `aapt2 dump badging` and fails if it does not match the crate version. Tested by building with an overridden version: the APK kept the manifest's version, which shows the manifest is the source of truth and `aapt2 --version-name` does not override it, so the check guards the artifact rather than the variable.

## 2026-12-27 - the engine switch persists
- The setting is written to `settings.txt` beside the log and read at startup. The environment variable remains as a desktop test override and is no longer the only way to set it.
- A failed write is reported in the app rather than ignored, because a switch that silently forgets is worse than one that says it could not save.
- Tests: round trip both ways, missing file means default, file without the key means default.
- Not verified: the switch on his phone, since no engine-carrying build has been run there.

## 2026-12-27 - home screen honesty
- Removed from the home screen: the "hold to talk" placeholder, the PDF card and the ledger card. None had code behind it. A single line now names them as not built.
- The duplicated header is gone; the top bar is the only one.
- Checked by capturing the running window: one header at the top with the state chip, the greeting, the input and the not-built line, in that order. The capture from a virtual display scrambles glyph shapes, so the layout is verified and the typography is not.

## 2026-12-27 - the request log
- `log::record` appends one tab-separated line per request to a file the app names at startup; `read_from_disk` reads it back and skips a line it cannot parse rather than failing the screen.
- The only outbound path in the app, `net::download_file`, writes an entry for a successful download and for a failed one. The host is taken from the URL rather than passed in, so a caller cannot label a request with the wrong host.
- Covered by tests: a line round-trips to the entry it came from, a file round-trips, a broken line is skipped, a missing file reads as empty, and the host comes out of a URL.
- Proven end to end once: a real download over TLS wrote exactly one line, host `huggingface.co`, purpose `model download`, 4856 bytes.
- Not covered: nothing else makes outbound requests yet, so nothing else is logged. When cloud inference or the browser tool exist, they must go through the same call or the claim stops being true.

## 2026-12-26 - the protocol, and where review stands
- `ORCHESTRATOR.md` now carries his instructions for how this repository is run, in his words, with the two later changes to the merge rule and the reading that follows from them.
- Checks are `scripts/test.sh` and `scripts/security-audit.sh`, both run before any merge, plus `scripts/style-lint.py` on anything written to be read.
- Independent review does not gate a merge. It runs after the fact and its findings are fixed in the next run; the checks are the gate.
- Releases are stopped until he says otherwise. No new release will be cut.

## 2026-12-26 - what the bisection does and does not show
- 0.6.0 and 0.6.1 shipped with no llama.cpp in them at all. He installed 0.6.1 and it opened: the Startup box showed the log running through `android_main entered`, window created, fonts installed, app start, models folder, app starting.
- That shows the activity, the window, the fonts and the interface work on his phone when no engine is linked into the app.
- It does **not** show that the engine is the cause. A build that carries llama.cpp has it inside `libzenvi_app.so` with a `DT_NEEDED` on `libc++_shared.so`, so Android maps and initialises it at process start whatever any Rust flag says. 0.5.0 already loaded the engine lazily and still died. The switch is not a fix and is not presented as one.
- The cause is unknown until there is a logcat and a tombstone from a build that carries the engine, or a bisection of the packaging with the C++ runtime and one trivial C++ symbol, then llama.cpp with its static initialisers isolated.

## 2026-12-26 - bisection build 0.6.0
- The packaged library needs only `liblog`, `libdl`, `libandroid`, `libm` and `libc`; there is no C++ runtime and no llama.cpp in this APK at all. Checked with `readelf -d` on the packaged library.
- Entry points `ANativeActivity_onCreate` and `android_main` are exported, the library is stored uncompressed and 16 KB aligned, and `extractNativeLibs="false"` matches that.
- Startup logging writes to a file in the app's external files directory and to logcat under the tag `zenvi`. The screen shows the same lines, so the first launch tells us where it got to even if it then closes.
- No new network, storage or permission surface: this build removes code, it does not add any.

## 2026-12-26 - why 0.4.0 died at launch
- Checked the packaged APK rather than the phone: `ANativeActivity_onCreate` and `android_main` are exported, both native libraries are present for arm64, `libc++_shared.so` is the NDK's own copy, and every LOAD segment is 16 KB aligned. None of those was the fault.
- The fault was packaging: the two libraries were deflated in the zip and aligned to 4 bytes while `extractNativeLibs` was left at its default. A library that must be mapped out of the APK has to be stored uncompressed and page aligned. Now stored, aligned to 16 KB, and `extractNativeLibs="false"` is explicit.
- The build now runs `zipalign -c -P 16 4` and fails if the check does not pass, so this cannot regress silently.
- A panic hook writes the panic message and location to the log before the default hook runs, and startup records each step. That is how a future launch failure can be read from the phone without a cable.

## 2026-12-26 - model downloads

The first audit after adding the download path failed on one licence: `webpki-roots` is CDLA-Permissive-2.0, the licence on Mozilla's CA root certificate data. It was added to the allow-list with that reason written beside it, because it covers data rather than code and is permissive. The commit that added the download went in before this audit result was read, which is the mistake the rule about running the audit as its own step exists to prevent; the fix is the commit after it, and the failing commit is in the history rather than rewritten out.

- The socket gate now covers `ureq::`, `rustls::` and `std::net::` as well as the earlier patterns, so a second network path cannot appear unnoticed. `zenvi-core/src/net.rs` is the only file that opens one.
- Downloads are verified by `download::write_verified`: size and SHA-256 are checked before the file is renamed into place, and every failure path deletes the partial file. Covered by tests for a good file, a wrong checksum, a short file, an oversized source, and the partial name.
- One real download was made over TLS with a measured size and checksum, and one with a wrong checksum, which left no file. The measured values came from the file the publisher served, not from memory.
- Checksums in the catalogue were read from the publisher's file metadata at a pinned revision, recorded in the entry.
- Qwen2.5-3B removed: non-commercial weights. A test now enforces that every offered model's licence is one this app can use.

## 2026-12-26 - the APK carries llama.cpp
- Checked the packaged library: `readelf -h` reports AArch64 and DYN; `readelf -d` lists `libc++_shared.so`, `liblog.so` and `libandroid.so` as needed; the symbol table holds 6054 llama.cpp and ggml symbols, so the engine is inside the app library rather than missing from it.
- `libc++_shared.so` comes from the same NDK that built the library and is copied from that NDK, not from anywhere else.
- The weak `pthread_atfork` in the shim is a deliberate gap-fill for bionic. It returns 0 without registering a handler. llama.cpp uses it to reset thread state in a forked child; this app never forks.
- `scripts/test.sh` passes with no llama.cpp build present (63 tests). Host linking is opt-in, so a normal desktop build does not depend on a llama.cpp build existing.
- Still open: nothing has run on a device, so the audit covers what is in the file, not what the file does on a phone.

## 2026-12-26 - linked llama.cpp engine, first real generation
- Built the host static libraries from llama.cpp `525dba5` and linked them through `crates/zenvi-infer/shim/zenvi_llama.c`.
- Ran the ignored integration test with Qwen2.5-0.5B Q4_K_M: output "Hello! It's a pleasure to meet you!", 4.78 s for 16 tokens, context buffer 307.5 MiB. Passed.
- Two things this fixed that the hand-written FFI attempt got wrong: `llama_model_default_params` and `llama_context_default_params` return structs by value, not pointers, and the first attempt crashed on that. Keeping the layouts in C removes the whole class of error.
- Not yet done: linking the arm64 libraries into the APK and running it on a device.


## 2026-12-26 - llama.cpp arm64 static libraries built
- Cloned llama.cpp at `525dba5` (shallow) and configured a cmake cross-build with the NDK r27c toolchain: ABI arm64-v8a, platform android-26, Release, static libraries, examples/tests/server/curl off, OpenMP off.
- Produced `libllama.a`, `libggml.a`, `libggml-base.a`, `libggml-cpu.a` for arm64. Build completed without errors.
- These are libraries, not a runnable binary: they get linked into the app through the FFI layer, which is the next piece. Nothing has been run on a device, and this library has not been exercised yet, so it is "built", not "working".


## 2026-12-26 - iced spike, final result, and the shell decision
- Second run of the spike, with each sample set to its font family by name ("Noto Sans Malayalam", "Noto Sans Arabic", "Noto Sans Hebrew", "Noto Sans Devanagari").
- **Malayalam and Devanagari render correctly**, shaped, including conjuncts.
- **Arabic is right-to-left in the right order but the shaping is wrong**: letters are not joined as Arabic requires and the line reads as disconnected clusters. Hebrew is right-to-left correctly but several letters still render as empty boxes, so per-run font fallback is incomplete.
- Conclusion: iced does bidirectional ordering, which egui does not, but it does not shape Arabic correctly here, and neither toolkit renders all four scripts acceptably out of the box.
- **Decision: the shell stays on egui.** RTL languages are marked unavailable in the UI until a shaping pipeline exists. iced is dropped from the plan as the replacement, with the reason recorded, rather than left open as an option that keeps costing time.


## 2026-12-26 - toolchain survey for bundling llama.cpp on Android
- Present: cmake, make, the Android NDK r27c with its own clang, cargo-ndk, rustc 1.101.
- Missing: `libclang`, a host `clang`, and `ninja`. Missing libclang rules out `bindgen`, so the usual Rust bindings crates that generate bindings at build time are out.
- Consequence, decided: write a small hand-written FFI over `llama.h` (load, free, tokenise, decode, sample, stream) and build llama.cpp with cmake using the NDK toolchain for arm64. Desktop keeps using the command-line binary behind the same `Engine` trait until the FFI backend is proven on Android.
- Not yet done: the cmake cross-build itself.


## 2026-12-26 - diagnostics run
- Diagnostics log written and read back on Linux: two lines from one session ("app starting", "answer finished at 18.1 tokens/s").
- Log path on desktop: `$XDG_STATE_HOME/zenvi/diagnostics.log` or `~/.local/state/zenvi/diagnostics.log`. On Android: the activity's internal data path.
- APK 0.2.0 rebuilt with the Diagnostics page: 3.55 MB, signed, library at `lib/arm64-v8a/libzenvi_app.so`. Still not installed or run on a device.


## 2026-12-26 - git history rewrite, and the gate for publishing
- Rewrote history with `git filter-branch --index-filter` to drop `target/`, `android-libs/` and `build/` from every commit, then deleted `refs/original` and confirmed with `git rev-list --objects --all` that **zero objects** under those paths remain.
- The tree at HEAD is byte-identical before and after: `1978df5c0dd47ed4e9dccd08916a9e9827776c49`. 24 commits before, 24 after; `git fsck` reports no errors.
- Force-pushed the rewritten history; remote `main` is now `e1c1251`. What changed: 106 binary objects (the committed Rust build directory, largest 971 KB) are gone from history, and every commit hash from the one that introduced them onwards is new.
- Secret check re-run over the rewritten history: no `sk-`, `github_pat_`, `AIza` or private-key material in any commit. The earlier finding stands: no secret was ever committed.
- Gate state for making the repository public: security audit **passing**, history **clean**. Both conditions he set are met.
- **Repository published on 2026-12-26.** Verified from outside the account: `https://github.com/aicon-hub/zenvi` returns 200 anonymously and the page title reads as the Zenvi repository. `raw.githubusercontent.com` served README.md and Cargo.toml but returned 404 for PLAN.md at the moment of checking, which is the raw CDN still holding a cached miss from when the repository was private; the blob page for the same file returns 200.
- No release was published, and no APK is attached to any release. The only public artefact is the source tree.


## 2026-12-26 - git history secret check (gate for making the repo public)
- Scanned every commit diff for `sk-...`, `github_pat_...`, `AIza...` and private-key blocks: **no secret found** in any commit.
- Files ever committed: 14 source and documentation files, plus Rust build output under `target/` that was committed by mistake in 94713fc and untracked in c64c585. That build output is still present in history (106 binary objects, largest 971 KB); it contains no secret, but it is build noise and would be removed by a history rewrite before any visibility change.
- The gate stays closed: the repo is private until the security audit passes on a release build and this check is repeated.

## 2026-12-26 - licence record
- Zenvi itself: GPL-3.0-or-later. Full text in `LICENSE`.
- Dependencies in the tree: none beyond the Rust standard library.
- Allowed dependency licences: MIT, Apache-2.0, BSD-2-Clause, BSD-3-Clause, ISC, Zlib, MPL-2.0, Unicode-DFS, CC0. Anything else fails the audit.
- Evidence for each candidate component is recorded in PLAN.md §2.

## 2026-12-26 - Android APK built (S5, first attempt)
- Built `build/android/Zenvi-0.1.0.apk`: package `app.zenvi`, versionName 0.1.0, minSdk 26, targetSdk 35, one native library `lib/arm64-v8a/libzenvi_app.so` (7.5 MB), APK 3.5 MB, signed with a new Zenvi keystore (SHA-256 da492cdd...), zipaligned, v2 and v3 signature schemes verified.
- Built without Gradle: cargo-ndk for the library, then aapt2, zipalign and apksigner.
- Two defects caught before delivery: the library was first packed as `libs/arm64-v8a/` instead of `lib/arm64-v8a/`, which Android would not load, and the first build was not 16 KB page aligned. Both fixed in `scripts/build-android.sh`.
- Permissions in the manifest: INTERNET, RECORD_AUDIO, POST_NOTIFICATIONS, SCHEDULE_EXACT_ALARM. `hasCode="false"`, `allowBackup="false"`, cleartext traffic disabled.
- Signing key: `/workspace/zenvi-secrets/zenvi.jks` with its password in `/workspace/zenvi-secrets/zenvi.pass`, both outside the repository and gitignored. The password is also in the vault as "Zenvi release keystore password". The keystore file itself is too large for a vault field, so the file stays in the persistent workspace and a copy belongs in his keystore backup repository before any release.
- **Not run on a device.** There is no Android device or emulator here, so "installs and starts on his phone" is unproven until he installs it. What is proven is that the APK builds, is well formed, and carries the library where Android looks for it.

## 2026-12-26 - Malayalam voice, first round trip (S2)
Run on this Linux container, CPU only, no phone.

**Text to speech.** piper-tts with the `ml_IN-arjun-medium` voice (22,050 Hz, one speaker), synthesised "നമസ്കാരം, ഇത് സെൻവി സംസാരിക്കുന്നു. ഇന്ന് കാലാവസ്ഥ നല്ലതാണ്." to a WAV.

- Output: 6.44 s, mono, 22.05 kHz, 284,204 bytes. Mean volume -14.1 dB, peak 0.0 dB, RMS 6501 of 32767.
- The peak sitting at 0 dB means the output is likely clipping, so normalisation is needed before it ships.
- Synthesis took about one second for six seconds of audio on one vCPU.

**Speech to text.** sherpa-onnx 2.0.4 with `sherpa-onnx-whisper-tiny` (int8), `language=ml`, on the audio above.

- Transcript: "namaskaram ida seni samsari kinu inda kaliavasta nalladana".
- That is the right sentence in romanised form, with real errors: "zenvi" came out as "seni" and "ithu" as "ida", and the output is Latin script rather than Malayalam script.
- Conclusion: the offline pipeline works end to end, and whisper-tiny is not good enough for Malayalam. A larger model or a Malayalam-specific ASR model is needed before voice is called working.

**Licences, checked per voice.**
- `ml_IN-arjun-medium`: the voices repository is MIT, but this voice's model card gives its training data as a Kaggle Malayalam speech corpus with "License: See URL", which is not a licence statement. Not shippable as it stands.
- `ml_IN-google-medium`: dataset is OpenSLR 63 under CC BY-SA 4.0, which carries attribution and share-alike conditions.
- So no Malayalam voice in that repository can be shipped without a licence decision. That is written in the plan rather than worked around.

**Not tested:** real microphone input, a phone speaker, and any listen-through by a person. I cannot judge pronunciation by ear, so quality beyond "intelligible to a tiny model" is unverified.

## 2026-12-26 - iced spike, first run
- `spikes/iced-script` builds and runs under Xvfb with the tiny-skia renderer.
- Default fonts: Malayalam, Arabic, Hebrew and Devanagari render as empty boxes, same as egui.
- **Arabic and Hebrew are laid out right to left in the correct order**, which egui does not do. iced therefore passes the part that egui fails.
- Registering the four Noto fonts with the application builder did not change the rendering. A second attempt set the font family explicitly by name ("Noto Sans Malayalam" and so on, read from the font files); its build did not complete inside the time available, so that binary never ran and the result is unknown.
- Decision after two attempts: stop spending the phone build's time on this. egui stays for now because it renders Malayalam and Devanagari correctly with bundled fonts; **RTL languages are marked unavailable in the UI until a shaping pipeline exists**, and the iced question is recorded as open rather than blocking. The Android build comes next.
- The Android keyboard and IME path is still untestable here.

## 2026-12-26 - script test before the design stage
- Ran the app's script test screen under Xvfb and inspected the pixels.
- egui 0.32 with default fonts: Malayalam, Arabic, Hebrew and Devanagari all render as empty boxes. Latin only.
- egui 0.32 with Noto Sans Malayalam, Arabic, Hebrew and Devanagari bundled: Malayalam and Devanagari legible including conjuncts; **Arabic and Hebrew reversed and unjoined**, because egui has no bidi ordering and no Arabic shaping.
- Consequence recorded in PLAN.md §3: egui cannot be the final UI for a product with RTL languages. An iced spike (S3a) comes before the design stage. The Android keyboard and IME path cannot be tested here and is marked unverified.
- Fonts added: Noto Sans Malayalam, Arabic, Hebrew, Devanagari, SIL Open Font License 1.1 (`OFL-1.1` from the notofonts/noto-fonts repository licence field). Four files, 2.1 MB total, shipped with the app.

## 2026-12-26 - first end-to-end local answer
- Ran the app on Linux against llama.cpp b13718 and Qwen2.5-0.5B Q4_K_M: the model answered inside the window, header badge Local, 59.9 tokens/s reported by the engine. Screenshot kept with the run.
- Defect found and fixed in the same run: the banner, command list and prompt echo were being streamed into the answer bubble. Fixed by starting the stream after the prompt echo, with tests for both the single-line and multi-line echo.
- Prompt building is still a plain `User:`/`Assistant:` transcript, not the model's own chat template. That is a known gap, not a finished feature.

## 2026-12-26 - first benchmark run
- Ran `scripts/bench.sh` against llama.cpp b13718 with Qwen2.5-0.5B-Instruct Q4_K_M on this container: 57.1 tokens/s warm over three runs, 58.3 cold, 64 tokens, one thread, model sha256 74a4da8c...
- The container is one vCPU and 2 GiB, so the figure says the harness works, not that a phone will be fast. TTFT, peak RAM and energy are recorded as not measured rather than estimated.
- Nothing was installed on his machines; the binary and model live in this workspace only.

## 2026-12-26 - installer review
- `install/install.sh`: 24 tests in `install/test-install.sh`, all passing. They cover architecture mapping and refusal, non-Linux refusal, glibc comparison (including 2.9 against 2.31, which a naive string compare would pass), http and file:// refusal, a matching checksum, a tampered file (refused and deleted), a file with no published checksum (refused), install into a prefix, the command symlink, artifact naming, and the dry run.
- `install/install.ps1`: written, **not run**. There is no PowerShell in this environment, so it is untested and says so at the top of the file. It fails closed: unknown architecture or an old Windows version stops with the manual download path instead of guessing.
- Both scripts verify the published SHA-256 before extracting or executing, and both delete the download on a mismatch.

## 2026-12-26 - audit failure, and the gate that caught it
- After the encrypted store landed, the audit reported FAIL on the dependency step: the script called `cargo` without the Rust toolchain on its PATH, so it could not read the metadata. The commit went through anyway because the audit and the commit were run in one command without stopping on failure, which is the gate doing its job badly.
- Fixed: both scripts now put `$HOME/.cargo/bin` on PATH themselves, and the audit passes on the same tree.
- Rule taken from it: the audit runs as its own step before the commit, not chained after it.

## 2026-12-26 - dependency inventory after the UI shell
- 300 crates in the tree (eframe and its chain). Licences: MIT or Apache-2.0 for the large majority, Apache-2.0, Zlib, Unlicense-or-MIT, Unicode-3.0 (the icu crates), and BSL-1.0 for `clipboard-win` and `error-code`, which are Windows-only clipboard helpers pulled in by the egui clipboard.
- All of these are permissive and compatible with GPL-3.0. The audit's allow-list was extended to BSL-1.0 and Unicode-3.0 after checking them, and the check now fails on any crate outside the list instead of only checking that metadata is readable.
- The Linux UI shell builds and runs; it is an empty shell with a bottom bar and five blank pages. Screenshot taken under Xvfb.

## 2026-12-26 - S0 audit run

## 2026-12-26 - Android APK built (S5, first attempt)
- Built `build/android/Zenvi-0.1.0.apk`: package `app.zenvi`, versionName 0.1.0, minSdk 26, targetSdk 35, one native library `lib/arm64-v8a/libzenvi_app.so` (7.5 MB), APK 3.5 MB, signed with a new Zenvi keystore (SHA-256 da492cdd...), zipaligned, v2 and v3 signature schemes verified.
- Built without Gradle: cargo-ndk for the library, then aapt2, zipalign and apksigner.
- Two defects caught before delivery: the library was first packed as `libs/arm64-v8a/` instead of `lib/arm64-v8a/`, which Android would not load, and the first build was not 16 KB page aligned. Both fixed in `scripts/build-android.sh`.
- Permissions in the manifest: INTERNET, RECORD_AUDIO, POST_NOTIFICATIONS, SCHEDULE_EXACT_ALARM. `hasCode="false"`, `allowBackup="false"`, cleartext traffic disabled.
- Signing key: `/workspace/zenvi-secrets/zenvi.jks` with its password in `/workspace/zenvi-secrets/zenvi.pass`, both outside the repository and gitignored. The password is also in the vault as "Zenvi release keystore password". The keystore file itself is too large for a vault field, so the file stays in the persistent workspace and a copy belongs in his keystore backup repository before any release.
- **Not run on a device.** There is no Android device or emulator here, so "installs and starts on his phone" is unproven until he installs it. What is proven is that the APK builds, is well formed, and carries the library where Android looks for it.

## 2026-12-26 - Malayalam voice, first round trip (S2)
Run on this Linux container, CPU only, no phone.

**Text to speech.** piper-tts with the `ml_IN-arjun-medium` voice (22,050 Hz, one speaker), synthesised "നമസ്കാരം, ഇത് സെൻവി സംസാരിക്കുന്നു. ഇന്ന് കാലാവസ്ഥ നല്ലതാണ്." to a WAV.

- Output: 6.44 s, mono, 22.05 kHz, 284,204 bytes. Mean volume -14.1 dB, peak 0.0 dB, RMS 6501 of 32767.
- The peak sitting at 0 dB means the output is likely clipping, so normalisation is needed before it ships.
- Synthesis took about one second for six seconds of audio on one vCPU.

**Speech to text.** sherpa-onnx 2.0.4 with `sherpa-onnx-whisper-tiny` (int8), `language=ml`, on the audio above.

- Transcript: "namaskaram ida seni samsari kinu inda kaliavasta nalladana".
- That is the right sentence in romanised form, with real errors: "zenvi" came out as "seni" and "ithu" as "ida", and the output is Latin script rather than Malayalam script.
- Conclusion: the offline pipeline works end to end, and whisper-tiny is not good enough for Malayalam. A larger model or a Malayalam-specific ASR model is needed before voice is called working.

**Licences, checked per voice.**
- `ml_IN-arjun-medium`: the voices repository is MIT, but this voice's model card gives its training data as a Kaggle Malayalam speech corpus with "License: See URL", which is not a licence statement. Not shippable as it stands.
- `ml_IN-google-medium`: dataset is OpenSLR 63 under CC BY-SA 4.0, which carries attribution and share-alike conditions.
- So no Malayalam voice in that repository can be shipped without a licence decision. That is written in the plan rather than worked around.

**Not tested:** real microphone input, a phone speaker, and any listen-through by a person. I cannot judge pronunciation by ear, so quality beyond "intelligible to a tiny model" is unverified.

## 2026-12-26 - iced spike, first run
- `spikes/iced-script` builds and runs under Xvfb with the tiny-skia renderer.
- Default fonts: Malayalam, Arabic, Hebrew and Devanagari render as empty boxes, same as egui.
- **Arabic and Hebrew are laid out right to left in the correct order**, which egui does not do. iced therefore passes the part that egui fails.
- Registering the four Noto fonts with the application builder did not change the rendering. A second attempt set the font family explicitly by name ("Noto Sans Malayalam" and so on, read from the font files); its build did not complete inside the time available, so that binary never ran and the result is unknown.
- Decision after two attempts: stop spending the phone build's time on this. egui stays for now because it renders Malayalam and Devanagari correctly with bundled fonts; **RTL languages are marked unavailable in the UI until a shaping pipeline exists**, and the iced question is recorded as open rather than blocking. The Android build comes next.
- The Android keyboard and IME path is still untestable here.

## 2026-12-26 - script test before the design stage
- Ran the app's script test screen under Xvfb and inspected the pixels.
- egui 0.32 with default fonts: Malayalam, Arabic, Hebrew and Devanagari all render as empty boxes. Latin only.
- egui 0.32 with Noto Sans Malayalam, Arabic, Hebrew and Devanagari bundled: Malayalam and Devanagari legible including conjuncts; **Arabic and Hebrew reversed and unjoined**, because egui has no bidi ordering and no Arabic shaping.
- Consequence recorded in PLAN.md §3: egui cannot be the final UI for a product with RTL languages. An iced spike (S3a) comes before the design stage. The Android keyboard and IME path cannot be tested here and is marked unverified.
- Fonts added: Noto Sans Malayalam, Arabic, Hebrew, Devanagari, SIL Open Font License 1.1 (`OFL-1.1` from the notofonts/noto-fonts repository licence field). Four files, 2.1 MB total, shipped with the app.

## 2026-12-26 - first end-to-end local answer
- Ran the app on Linux against llama.cpp b13718 and Qwen2.5-0.5B Q4_K_M: the model answered inside the window, header badge Local, 59.9 tokens/s reported by the engine. Screenshot kept with the run.
- Defect found and fixed in the same run: the banner, command list and prompt echo were being streamed into the answer bubble. Fixed by starting the stream after the prompt echo, with tests for both the single-line and multi-line echo.
- Prompt building is still a plain `User:`/`Assistant:` transcript, not the model's own chat template. That is a known gap, not a finished feature.

## 2026-12-26 - first benchmark run
- Ran `scripts/bench.sh` against llama.cpp b13718 with Qwen2.5-0.5B-Instruct Q4_K_M on this container: 57.1 tokens/s warm over three runs, 58.3 cold, 64 tokens, one thread, model sha256 74a4da8c...
- The container is one vCPU and 2 GiB, so the figure says the harness works, not that a phone will be fast. TTFT, peak RAM and energy are recorded as not measured rather than estimated.
- Nothing was installed on his machines; the binary and model live in this workspace only.

## 2026-12-26 - installer review
- `install/install.sh`: 24 tests in `install/test-install.sh`, all passing. They cover architecture mapping and refusal, non-Linux refusal, glibc comparison (including 2.9 against 2.31, which a naive string compare would pass), http and file:// refusal, a matching checksum, a tampered file (refused and deleted), a file with no published checksum (refused), install into a prefix, the command symlink, artifact naming, and the dry run.
- `install/install.ps1`: written, **not run**. There is no PowerShell in this environment, so it is untested and says so at the top of the file. It fails closed: unknown architecture or an old Windows version stops with the manual download path instead of guessing.
- Both scripts verify the published SHA-256 before extracting or executing, and both delete the download on a mismatch.

## 2026-12-26 - audit failure, and the gate that caught it
- After the encrypted store landed, the audit reported FAIL on the dependency step: the script called `cargo` without the Rust toolchain on its PATH, so it could not read the metadata. The commit went through anyway because the audit and the commit were run in one command without stopping on failure, which is the gate doing its job badly.
- Fixed: both scripts now put `$HOME/.cargo/bin` on PATH themselves, and the audit passes on the same tree.
- Rule taken from it: the audit runs as its own step before the commit, not chained after it.

## 2026-12-26 - dependency inventory after the UI shell
- 300 crates in the tree (eframe and its chain). Licences: MIT or Apache-2.0 for the large majority, Apache-2.0, Zlib, Unlicense-or-MIT, Unicode-3.0 (the icu crates), and BSL-1.0 for `clipboard-win` and `error-code`, which are Windows-only clipboard helpers pulled in by the egui clipboard.
- All of these are permissive and compatible with GPL-3.0. The audit's allow-list was extended to BSL-1.0 and Unicode-3.0 after checking them, and the check now fails on any crate outside the list instead of only checking that metadata is readable.
- The Linux UI shell builds and runs; it is an empty shell with a bottom bar and five blank pages. Screenshot taken under Xvfb.

## 2026-12-26 - S0 audit run
- `scripts/security-audit.sh`: PASSED - no secrets in the tree, no key material committed, no socket opened outside `zenvi-core::net`, dependency metadata readable. Android manifest checks not applicable (no platform layer yet).
- `scripts/test.sh`: PASSED - 11 tests, 0 failures.
- Dependencies: none yet beyond the standard library, so there is no third-party licence to record.

One entry per audit run, including failures. Nothing is marked passing without a run.

## 2026-12-26 - plan v3
- No code, no dependencies, no APK yet. Security audit not applicable.
- Licence record started in PLAN.md §3; each crate's licence will be recorded here at the pinned version when it is added.

## 2026-12-26 - repository created
- Empty repository, no code. Not applicable.
