# Changelog

## 0.9.44 - the data key is wrapped by the Android Keystore
- The key that opens memory, tasks and the ledger figures no longer sits beside them in readable form on Android. A 32-byte data key is still what seals the files, but it is written only wrapped by an AES-256-GCM key that the Android Keystore holds and the app can use but never read. A rooted device, or a copy of the app's data folder, now yields a blob that opens nowhere else.
- An install that already has a `data.key` is migrated on first open: the key is wrapped, the wrapped copy is read back and compared, and the plaintext file is removed only if it came back identical. Any failure leaves the plaintext file exactly where it was.
- The Keystore can fail: no JavaVM, no keystore provider, an alias that cannot be created, a blob that does not authenticate. Every one of those falls back to the key file and records the reason, because a phone that cannot open its own data would be worse than the weakness this closes. A wrapped key that exists and will not open, with no key file to fall back on, is reported as an error rather than replaced: a new key would look like it worked and the data would be gone.
- Diagnostics now says which store holds the key, in one line, so the answer comes from the app rather than from a guess.
- The JNI bridge is 200 lines of the app's own code, reaching the Keystore through the JavaVM the activity already runs. It adds no new crate to the build: `jni` was already there through the window layer.
- Tests, on this machine and no device: a wrapped key that cannot be opened falls back to the key file and the data still opens; a wrapped key with no key file is an error rather than a new key; a fresh install on a platform without a Keystore writes the key file and nothing else, and says so.
- **Unverified: the Keystore path itself has never run.** It compiles for arm64 and that is all. The fallback is what makes shipping it reasonable: the first run that meets a fault keeps the data readable and records the reason.
- SECURITY.md rule 2 and PLAN.md §14 are rewritten to say exactly this, including the fallback and the fact that it has not run on a device.

## 0.9.43 - the two speed lines speak Malayalam too
- After an answer the chat shows how long the first words took and how fast the rest came. Both were written in the interface as English format strings, so they stayed English on a Malayalam screen while everything around them changed language. They now come from the catalogue with the number filled in: "First words after 240 ms." and "12.3 pieces a second, on this device." in English, and the same two lines in Malayalam.
- A test asserts the Malayalam text has no Latin letters in it and keeps the place for the number, so a line that quietly stays English fails rather than shipping.
- `renders/chat-speed.png` and `renders/chat-speed-malayalam.png` are the chat after an answer in both languages. Both were cropped to the bottom of the screen and doubled to read the lines at the size they are drawn, and both fit one line each beside the navigation row.
- With this, the chat screen has no English left in it in Malayalam. What remains English anywhere is the Green Ledger's eight field labels, which name figures in the formula above them, and the engine's own failure messages when they are not one of the three the app can name.

## 0.9.42 - a load that runs out of memory says what to do
- The third failure the app can name, after no model and a model too big to fit: the load starts, passes the size check, and runs out of memory anyway. The engine's own words for that ("llama_model_load: error loading model: failed to allocate buffer", `std::bad_alloc`, and the like) name no next step, so the chat now shows "The device ran out of memory while loading this model. Choose a smaller model and try again." in the language the interface is speaking. The original message stays in the diagnostics log, which is where it is evidence.
- Only messages that are about memory are replaced. A failure this app cannot name is shown in the engine's words rather than in a guess, and a test asserts that: "model file not found" and "unsupported model architecture" pass through untouched.
- Two tests on the wording, one on the mapping. The memory messages are the four shapes llama.cpp and its allocator actually produce, and each has to come back as a sentence; the Malayalam line has to differ from the English one.
- `renders/chat-out-of-memory.png` and `renders/chat-out-of-memory-malayalam.png` are the chat in both languages after such a load. The Malayalam shot was cropped and enlarged to check the three wrapped lines and the navigation row under them, because a longer line is where the bottom of that screen has broken before.
- Found in the first version of those shots: the header chip read "No model" beside a message about loading a model. The render harness now stands up the model and engine a failed load implies, and both shots were looked at again.
- Not built: naming anything else the engine can fail at. Every other message is the library's.

## 0.9.41 - the app says what it is doing while it loads, and refuses a model that cannot fit
- A question on a phone spends its longest silent stretch inside the model load, and until now the chat showed nothing during it. The worker now reports the step it is on, "Loading the engine and the model. This can take a minute on a phone." and then "Asking the model.", and the chat draws the current one under the composer. A screen that has stopped moving is then a sentence he can send back rather than a blank.
- Each step is written to the diagnostics log with a code (`engine.stage.loading`, `engine.stage.asking`) before the work starts, so a run that dies in the load has already recorded which step it died in.
- Before a load starts, the app compares the model file's size with the memory the device can free (`MemAvailable` from `/proc/meminfo`). If the file alone is bigger than that, the load is not attempted: the chat says the model's size, says it does not fit, and asks for a smaller model. Refusing is deliberately generous, because a wrong refusal blocks a model that would have worked; it fires only when the file is larger than everything the device can free.
- The refusal line comes from the string catalogue, so it is Malayalam when the interface is, with the size filled in. The free figure moves while a person reads, so it goes to the log rather than into the sentence.
- Four tests on the memory check with no device: the `MemAvailable` line is read in bytes, a missing or unparsable line claims nothing, equal sizes fit so the boundary does not refuse, and the sentence carries the size in both languages. One test on the run: the first event a run reports is the load step, whatever happens after it.
- `renders/chat-loading.png` is the chat during a load, with the header chip reading "Local" because a device that is loading a model has one.
- Found and fixed while writing the notes: STATUS still said the Green Ledger screen, memory and tasks were "not there at all", and that the newest build on a release page was 0.9.2. Both were versions out of date.
- The build script's version code was being ignored: aapt2 keeps the manifest's own `versionCode` whatever the link step is told, so 0.9.41 was first built as versionCode 53, the same number as 0.9.40, and Android would have treated the two as one version. The script now writes the number into a copy of the manifest before linking and fails the build if the APK comes out with a different one.
- Not built: a named line for a load that fails for want of memory after this check passes. That failure still arrives in the library's own words, which the chat shows as they come.

## 0.9.40 - export, in plain text, with the warning it needs
- Settings can now export everything it stores as a JSON file beside the data: the memories, the tasks with their state, and the ledger figures that are set. An unset figure is left out rather than written as zero, because zero is a value and this is the absence of one.
- The button says "Export as plain text" and the line under it says the file is not encrypted and anyone who can read it can read everything in it. An export sealed with the same key as the data would be no export at all, so the warning is the honest part of the feature rather than a footnote.
- The JSON is written by hand, because this is the only place the app writes JSON and one document is not worth a dependency. The escaping is the part that can go wrong, so it has its own test: a memory containing quotes, a backslash and a line break cannot break the document, and the test counts the unescaped quotes to prove it.
- Three tests: the export contains what was stored and leaves unset figures out, escaping survives hostile text, and the file is written where the screen says it is and reads back identical.
- `renders/settings-data.png` shows the button and the warning under the counts.
- Not built: importing an export. It is a file for a person to read, not a backup that can be restored.

## 0.9.39 - your data, where it is, and one way to delete all of it
- Settings ends with a "Your data" section: how many memories, tasks and ledger figures are stored, the folder they are in, and Delete everything.
- Deleting takes two taps. The first arms it and shows "Tap again to delete everything. This cannot be undone." The second clears memory, tasks and the ledger figures, empties the fields on the ledger screen, writes each file empty and says "Deleted." in the language chosen. Nothing is deleted by a single stray tap.
- Each store gained a `clear` and a test that clearing leaves nothing behind: memory and tasks both, through a reopen.
- The counts line is built from a catalogue pattern with its numbers filled in, rather than by a format string the interface invents, so the same sentence exists in both languages.
- `renders/settings-data.png` is the section with two memories, one task and one figure in it.
- Not built: export. The section says where the files are instead, which is true and useful today; an export button that wrote an unencrypted file would need its own warning.

## 0.9.38 - the home screen stops naming a screen that exists
- The home screen said "Not built yet: voice, reading a PDF, and the Green Ledger." The Green Ledger has had a screen since 0.9.36, so that line was telling the person a screen they could tap did not exist. It now says voice and reading a PDF, which are the two that are still missing.
- Found by the six-hourly review, which read STATUS against the tree. Five stale claims in STATUS came out with it: the home screen's list, "voice, memory, tasks and the Green Ledger: not built", the appearance line that called themes and high contrast unbuilt, the strings row that still said Chat, Memory and Diagnostics were English, and the Next line pointing at appearance settings as the next stage.

## 0.9.37 - the ledger's figures can be entered, and the reasons move on
- Eight figures under the three ledger lines: server speed, server power, PUE, the data-centre and grid water constants, the electricity price, and the two API prices. Each is stored in the sealed file, shows set or not set, and is written when a field loses focus. An empty field clears it, text that is not a number is refused, and a negative number is refused.
- The three lines now use whatever has been entered. With all eight set, each line's reason changes from "no server speed set" to "no local energy measurement", which is the figure only a real run on the phone can give. A test asserts exactly that.
- The sentence above the lines no longer claims nothing is set, because after this it can be wrong. It now says what the figures need and that every line says unknown until all of it is there.
- Four tests cover the constants with real files and no network: a value survives a reopen, an empty field clears, text that is not a number is refused and keeps the old value, and a negative number is refused.
- `renders/ledger-constants.png` is the screen with all eight entered and still no local measurement.
- The eight field labels are English on purpose: they are the names of the figures in the formula above them, and inventing Malayalam for "PUE" would be worse than leaving it. They are the only English left on that screen.

## 0.9.36 - the Green Ledger screen, saying unknown instead of zero
- The Green Ledger tab is no longer a placeholder. It draws the three lines the core computes, electricity, water and money, each with its formula and its provenance, and a line above them naming what the figures need: a run with a model on this phone, a server speed and power for the comparison, the water and grid constants, and the electricity price.
- With none of those set, every line says unknown and why. A zero would read as a measurement, which is the one thing this screen must not do. A test asserts that with no inputs all three lines are unknown and render as such.
- A figure that could not be computed now shows its provenance as unknown rather than "estimated from a stated constant". The core marks the water line as estimated because that is how it would be computed; next to "unknown" that described a number that is not there. The screen decides this, not the core.
- `renders/ledger.png` is the screen as it stands: three unknown lines with their formulas and reasons.
- Not built: entering the constants, and a run that measures local energy. Until both exist the ledger cannot show a saving, and it says so rather than guessing one.

## 0.9.35 - tasks, on the same sealed store as memory
- The Tasks screen is real: a list, an Add that stays off until something is typed, a Done that marks a task finished and a Put back that undoes it, and Delete. A finished task stays on the list, drawn quiet and struck through, so putting it back is one tap rather than a search.
- The sealing moved out of memory into `apps/zenvi-app/src/sealed.rs`: one key, one read, one write, used by both. The key file is now `data.key` rather than `memory.key`, because there is one key for both files; nothing has been installed yet, so nothing had to be migrated, and a later change to this will need one.
- Four tests cover tasks with real files and no network: a task survives a reopen, a task marked done stays done and can be put back, a deleted task is gone and an empty title is refused, and the file on disk does not contain the words. The sealing itself has three more, including a key of the wrong length being refused.
- `renders/tasks.png` is the screen with three tasks, one finished.
- Not stored: due dates and reminders. `zenvi_core::items` has them and no screen can set or show them yet, so storing them would be a claim the interface cannot keep. The Green Ledger screen is still a placeholder.

## 0.9.34 - memory you can read, add and delete
- The Memory screen is real. It lists what has been saved, with a Delete beside each line, a field to add one, and an Add button that stays off until something is typed. The empty state says what memory is for: what you add here is what the assistant is allowed to recall.
- `apps/zenvi-app/src/memory.rs` keeps it in one file sealed with AES-256-GCM. Each record is one line with its text escaped, so a memory with a line break in it stays one record, and the file is written through a temporary file and a rename so a crash leaves the old file or the new one.
- The key is 32 random bytes in `memory.key` beside the data, created on first use with owner-only permissions. The decision and its limit are in PLAN.md §14: on Android the private directory is sandboxed and `allowBackup` is false, so another app cannot read the key and a backup does not carry it, but a rooted device or an extracted app folder can. The Android Keystore is the upgrade and is not wired yet.
- Six tests use real files and no network: a memory survives a reopen, a delete persists, an empty line is refused and writes nothing, a line break stays one record, the file on disk does not contain the words, and a different key cannot open it.
- `renders/memory.png` is the screen with two memories saved.
- Not built: notes, tasks and the Green Ledger screen. Their placeholders still say so.

## 0.9.33 - the placeholder screens speak the language too
- Three lines that were English literals now come from the catalogue: the Memory, Tasks and Green Ledger placeholders. A Malayalam reader tapping Memory gets Malayalam, even though the screen has nothing on it yet.
- The diagnostics screen's four labels followed: its title, Copy, Probe the engine, and the request count.
- `renders/memory-malayalam.png` is the Memory placeholder in Malayalam, so the claim is a file rather than a sentence.
- Not moved: the chat screen's error text and its speed and first-words lines, which are built from numbers and need a format rather than a label. They are the last English left on a screen.

## 0.9.32 - the last question: which model, with the list in front of you
- The model question now has a screen, and it is the same list Settings draws rather than a second copy of it: `draw_model_list` is one method, called from both. A row offers what `zenvi_core::library::row_for` says it offers, so the two screens cannot disagree about what fits this device.
- Choosing a model there is the answer to the question: the row is remembered in the first-run answers and saved, and with it the first run is finished. Downloading works from that screen as well as from Settings.
- A test answers all five questions through the app's own save, reads them back through the settings file, and checks the first run reports itself complete. That is the whole flow, not one screen.
- `renders/setup-model.png` is the screen: the three catalogue rows with their size, memory need and licence, the two that can be downloaded here, and the one that does not fit with the figures it compared.
- This finishes the five setup screens. What it does not prove is that a downloaded model loads: the engine has still never run on a phone.

## 0.9.31 - two languages that work, and renders that show the screen they are named after
- Hindi is no longer offered on the language question. Its script draws correctly, but there are no Hindi strings yet, so a Hindi speaker would tap their own language and get English with nothing saying why. The list is English and Malayalam until Hindi has words. The line under the list now gives both reasons a language can be missing: no words, or a script the interface cannot draw.
- The render harness now answers the first run before drawing a real screen. It did not, so from the moment the first-run gate landed in 0.9.26 every screen render drew the name question: `renders/chat.png` and `renders/chat-malayalam.png` were pictures of a setup screen, and the two tests that compare an English render with a Malayalam one were comparing two setup screens rather than the screens they name.
- A test now asserts the harness leaves the first run behind, so the same fault fails the gate instead of quietly changing what eight pictures show.
- The renders were regenerated. `renders/chat.png` is the chat screen again, with its startup box, greeting and composer, and `renders/settings.png` shows the model list.
- This is a fix rather than a step towards the installable build, so the cycle count in STATUS does not move.

## 0.9.30 - the fifth question: how it should answer
- The mode question has a screen: local, which works, and cloud, which is greyed out with the reason beside it. There is nowhere to keep a service key yet, so cloud is a disabled row rather than a button that refuses after it is pressed.
- Choosing local saves it and moves to the model question, which is the last one without a screen.
- The renderer can now be given the answers so far, so each setup screen is a picture of the step a person is actually on rather than of the first one. `renders/setup-mode.png` is this one.
- No new test: the order of the questions, and that a mode of local makes the model the next question, are covered by the seven core tests that landed in 0.9.15, and the screen only calls the same `choose_mode`.

## 0.9.29 - the fourth question: which currency
- The currency question has a screen: three letters, the hint naming the rupee as the example, and Continue off until the answer is three letters. It is uppercased before it is saved, the same as the country.
- A test walks empty, two letters, three letters, four letters and digits through the same check the button uses.
- `renders/setup-currency.png` is the screen after a name and a country. Not built: the mode question and the model question.

## 0.9.28 - the third question: which country
- The country question has a screen: a field that takes two letters, a hint saying so with India as the example, and Continue, which stays greyed out until the answer is two letters. A country name typed in words would need a list of every country in every language, which is a screen of its own, so this asks for the code the core already checks.
- The answer is uppercased before it is saved, so "in" and "IN" are one answer rather than two.
- A test walks the accepted and refused answers through the same check the button uses: empty, one letter and three letters are refused, two letters are accepted, digits are refused.
- `renders/setup-country.png` is the screen after a name is given. Not built: currency, mode and model.

## 0.9.27 - the second question: your name
- The name question has a screen. A field with "Your name" in it, and Continue, which stays greyed out until something is typed, so an empty answer cannot advance the run. Enter works as well as the button.
- Every question now saves through one method, so a failed write says so on the screen and in the log instead of losing the answer quietly. The language question uses the same path.
- A test writes a language and a name through the app's own save, reads them back through the same settings file the app loads at startup, and checks the next question is the country. It does not read back the struct it just wrote, which would prove nothing.
- `renders/setup-name.png` is the screen as a person sees it after choosing English. The field and the greyed-out button are the parts worth looking at.
- Not built: country, currency, mode and model. They still say so.

## 0.9.26 - the first run has a screen, and it offers only the languages it can draw
- A fresh install now opens on the first question instead of Home, whichever tab was tapped. The language question is built: every language the interface can draw is a button with its own name, and choosing one saves it as the answer to that question and moves to the next.
- The render found a promise the app could not keep. All thirteen catalogue languages were listed, and the image showed Tamil, Japanese and Chinese as empty boxes and Arabic and Hebrew reversed and unjoined, because the bundled fonts do not cover those scripts and the text layout has no bidirectional ordering or Arabic shaping. The list now offers English, Malayalam and Hindi, the three the interface draws correctly, and says plainly that the others are not offered yet and why. `crates/zenvi-core/src/i18n.rs` holds that list as `DRAWABLE` with the reason beside it.
- The other four questions are not built. Their screens say so, in the language already chosen, rather than showing a control that does nothing. The answers are saved one at a time, so a half-finished first run survives the app closing.
- `renders/setup-language.png` is the first-run screen, and a test fails if a fresh install draws Home instead of it. The floor is a fiftieth of the bytes rather than a twentieth, because most of both images is the shared navigation bar and the background and the question itself is 3.7 percent: the first number was a guess and the test measured it.

## 0.9.25 - the chat screen in the language it was set to
- Six labels on the chat screen come from the catalogue by key: the composer's hint, Send, the Startup box's title and Hide, and the line that says no log file could be opened. English and Malayalam, with English as the fallback, the same rule as the home and settings screens.
- The opening message is drawn from the catalogue at draw time rather than fixed when the app is built, so a language chosen after the app starts is the language the greeting appears in. The renderer sets the language after building the app, which is what exposed the difference.
- The render found a fault the tests could not: the composer's text field asked for the whole row, which pushed the Send button off a 420 point screen. On a phone there was no Send to press, only the keyboard's Enter. The field now takes the row's width minus the button, and that width is measured from the label rather than fixed, because a number that fits "Send" cuts the Malayalam word.
- `renders/chat-malayalam.png` is that screen in Malayalam. The startup box is left out of it on purpose: it draws a live log line with a timestamp, so a picture containing it changes on every run and cannot be compared with another.
- A test compares the English and Malayalam chat renders with the startup box hidden and fails if fewer than one byte in two hundred differs, so the labels are checked on the screen rather than in the catalogue.
- Not moved yet: the chat screen's error text, the speed and first-words lines, and the Memory, Tasks and Green Ledger placeholder lines. They are still English.
- Build note: `scripts/test.sh` and `scripts/build-android.sh` now set `CARGO_INCREMENTAL=0`. On the mounted folder the incremental cache costs more than it saves: the app crate took over two minutes to compile with it on and 88 seconds with it off, which is the difference between a gate that finishes in one run and one that is killed part way every time. Nothing depends on it.

## 0.9.24 - the settings screen speaks the language too
- Six labels on the settings screen read from the catalogue by key instead of English literals: the engine switch, Appearance, Text size, High contrast, Diagnostics and request log, and Models. They are in English and Malayalam, with English as the fallback for the other eleven languages, the same rule the home screen follows.
- `renders/settings-malayalam.png` is that screen in Malayalam, drawn from the same widget tree the app draws.
- A new test compares the English and Malayalam settings renders and fails if fewer than one byte in two hundred differs. That is the check that the labels reached the screen rather than only the catalogue: adding Malayalam to the catalogue passes a test that walks the keys and proves nothing about what is drawn.
- Not moved yet: the values on that screen (the engine name, the model path, the models folder), the model row actions, and the messages that report a setting that could not be saved. They are still English.

## 0.9.23 - the install pin fails closed, and the changelog stops quoting the count
- `scripts/apk-identity.sh` now refuses to run when `platforms/android/identity.txt` is missing. It used to write the pin from whatever APK it was given, which meant deleting the file re-established it from the next build: a pin that can be recreated by the thing it checks is not a pin. Checked both ways here: missing file fails, present file passes on the real APK.
- The security audit now fails if the pin is missing or does not name both the package and the signer, so a deletion is caught before a build rather than on a phone.
- The changelog no longer repeats the cycle count in its entries. It points at `STATUS.md`, which owns the number, because an entry that quotes it goes stale the next time the count moves.

The number of cycles left to the first installable APK lives in `STATUS.md` and
nowhere else. It is not repeated here: an entry that quotes it becomes wrong the
next time the count moves, and a stale number reads as current.

## 0.9.22 - the interface speaks the first run's language
- Twelve more strings moved into the catalogue: the five tab labels, the state chip, the greeting, the promise line, the ask hint, the not-built line and the footer. They read the first run's language and fall back to English until it is answered.
- `renders/home-malayalam.png` is the home screen in Malayalam, drawn from the same widget tree the app draws, so the claim that the interface works in his language is a file rather than a sentence.
- That render found two layout faults, both fixed: the navigation divided the width by five and ignored the gaps between the five slots, which pushed the last label off the screen, and a label wider than its slot was drawn overflowing rather than shrunk. The labels are now measured and shrunk to fit, with a floor so they stay readable, and the slots subtract the gaps first.
- The width used to be estimated from the character count, which said a Malayalam word fitted when it did not. It is measured now, and the test covers the measured case.

## 0.9.21 - the upgrade and reinstall path is checked, not assumed
- `scripts/apk-identity.sh` reads the package name and the signing certificate out of a built APK and compares them with `platforms/android/identity.txt`. The Android build now runs it after signing, so a build that could not install over the previous one fails at the build rather than at the phone.
- Verified both ways here: it passes on the 0.9.2 APK, and it fails on the interface test APK, which is the same key under a different package, which is exactly the change it is meant to catch.
- Five tests cover the settings half of an upgrade with synthetic files: a 0.9.0 file with one line still opens, a value written by a newer build is kept rather than thrown away, Windows line endings and a missing final newline read correctly, a repeated key converges to one line, and a file truncated mid-write costs only the line that was cut.
- No bug was found by those five. They lock a contract that already held, which is worth having before a build lands on a phone and finds out otherwise.

## 0.9.20 - the first run is wired into the app
- The app loads the first-run answers at startup and treats an unfinished first run as unfinished: with no model chosen, asking a question now answers "Finish setting up: <the question it is on>", in the person's own language.
- The question's title comes from the strings catalogue by step, so a screen asks for it rather than keeping its own copy of the order. A test checks every step has a title and no two share one.
- A model chosen during the first run is used at startup, but only when the file is actually on disk. A file found by looking in the models folder is still the fallback, and the environment variable still wins for a desktop test.
- The first run gates the setup flow, not the engine: with a model already chosen there is nothing to finish before asking.

## 0.9.19 - a failed download says what to do about it
- Every download failure now carries a recovery: try again, free some space, or stop because the file that arrived is not the one this build expects. A dropped connection and a short file are retryable; a file that is too long or whose checksum is wrong is not, because retrying cannot turn it into the right file.
- The advice travels with the failure from the core to the screen, so the interface does not have to read an error message and guess.
- Tested for all five cases: a short file, a wrong checksum, a file that is too long, a full disk and a dropped connection. The full-disk case is recognised from the operating system's own message rather than from a generic "could not write".

## 0.9.18 - a killed download no longer leaves a file behind
- A download that is killed rather than failing, by the process going away, leaves its `.part` file on disk. Nothing got to run on the way out, so nothing removed it. Starting the same model again now clears its own half-finished parts first, and leaves a finished file and another model's download alone.
- The bytes cleared are written to the diagnostics log, so a disk filling up is a line someone can read rather than a mystery.
- Two tests use real files and no network: one stale part is found and cleared while a finished file and another model's part survive, and the bytes freed are counted correctly.
- The first version of that counting reported zero bytes while deleting a file, because it measured after removing. The test caught it, and the code now says so where the mistake was made.

## 0.9.17 - one rule for what a model row offers
- `crates/zenvi-core/src/library.rs` decides what each model row offers a given device: use it because it is already here, download it because it fits or because the device's memory is unknown, or leave it alone because it does not fit. The interface draws that answer; it no longer works it out.
- A blocked row says what it compared, with both figures, so the verdict can be checked. A row that is on disk can be used whatever the memory says, because it is already here.
- Licences now print as `Apache-2.0` and `MIT` rather than the debug form of the enum, and a model whose weights carry their own terms shows those terms.
- Five tests cover the four cases and the licence on every row. The Settings list uses the same function, so the screens and the tests cannot disagree.

## 0.9.16 - the first run's words, in English and Malayalam
- `crates/zenvi-core/src/strings.rs` holds the first run's fifteen strings as keys rather than literals, in English and Malayalam, with a fallback to English for the other eleven languages in the catalogue.
- A test walks every key and fails if one has no English, no Malayalam, or empty text. A key added without its Malayalam cannot land.
- A second test checks that a language with no words of its own falls back to English and never shows a key name on screen.
- Coverage is reported as a number and a percentage, and a language marked Tested that is not fully written is flagged, so the Beta label cannot become a lie.
- The Malayalam is written by the person who wrote the file, not by a native speaker. It is labelled Beta for that reason, and a native check is a condition before it is called Tested.

## 0.9.15 - the first run's logic, with no screens yet
- `crates/zenvi-core/src/onboarding.rs` holds the first run as plain Rust: the answers (language, name, country, currency, mode, model), the order they are asked in, what counts as done, and what is wrong with them when something is.
- Nothing is pre-answered, including the language. A first run that starts with English already chosen asks the language question and then ignores the answer.
- Cloud is never chosen without a key: the choice is refused with a reason rather than accepted and broken later. Cloud needs no model, so the model question is not asked in that mode.
- The model-fit decision is `Fits`, `DoesNotFit` or `Unknown`, and an unreadable device gives `Unknown` rather than a no.
- The answers are saved as they are given, one line each, so a half-finished first run survives the app closing, and a name typed with a line break cannot become a second setting.
- Seven tests in the core and two in the app cover the order, a cleared answer being asked again, a refused cloud choice, a language this build does not have, country and currency checked by shape, and the round trip through the settings file.
- Not built: the five screens. They wait on the interface answer.

## 0.9.14 - the engine's life moves out of the interface
- `apps/zenvi-app/src/engine.rs` now owns which backend runs, loading it, the first-token marker, the answer's speed, and every way it can fail. The interface asks for an answer and polls events.
- The startup markers are passed into the worker as a function rather than reached through a global, so the module has no opinion about where they are written and a different interface gets the same markers.
- The worker no longer asks the interface to repaint. That was the last piece of drawing knowledge in the engine path.
- Third of the three boundary cycles, so the boundary is done: settings, downloads and the engine all sit outside the interface, each with its own tests. Three tests cover the engine's state machine with no model: a finished answer ends the run and reports once, a failure ends it and keeps its reason, and an engine that is off or missing says so in words.

## 0.9.13 - model downloads move out of the interface
- `apps/zenvi-app/src/downloads.rs` now owns model downloads: the worker thread, the messages, the progress state and the checksum-checked download call. The interface asks for a model and polls for events; it keeps only the folder and the error message.
- The download thread no longer asks the interface to repaint, because it does not know an interface exists. Keeping the frame coming while a download runs is the interface's job now, and it does it.
- Second of the three boundary cycles. Two tests cover the state machine without a network: a finished download stops running and reports once, and a second start is refused while one runs.

## 0.9.12 - the interface test measures the keyboard instead of inferring it
- `spikes/android-views/` version 0.1.1. The keyboard line is always on screen and reads the input method's own inset, `WindowInsets.Type.ime` on Android 11 and up and the system window inset below it, instead of inferring from a height change. It shows the inset, the height and the last change, so "keyboard up, height unchanged" and "keyboard up, height changed" are different sentences.
- A "Show the keyboard" button opens the keyboard without needing a tap in the box first, so the measurement does not depend on where he taps.
- Typed text is white on a dark field. In 0.1.0 it took the theme's near-black colour and was almost invisible on the dark background.
- Two new lines under the samples: what actually arrived in the box, as a count, a script name and the first sixteen code points, and the same text mirrored in a plain label so the two widgets can be compared on one screen.
- Published as a second asset on the same prerelease. Not run on a phone.

## 0.9.11 - the settings file moves out of the interface
- `apps/zenvi-app/src/settings.rs` now owns reading and writing the settings file: the engine switch, the theme, the text size and the contrast setting. Plain Rust, no drawing, with its own tests, so a different interface can use the same settings without copying them.
- First of the three cycles for the boundary between the app's logic and the interface. The remaining two are the model and download state, and the engine lifecycle.

## 0.9.10 - a test that the renderer can tell a Q from an O
- The rasteriser is now a function of its own, used by both the screens and a new test, so what the test checks is what the images are made of.
- The test draws "Qwen2.5 7B" and "Owen2.5 7B" through it at the size the app uses and fails if the two images match. That is the fault that drew "Owen2.5" in the first images, caught by a test instead of by a reader.
- Checked at four times size in the committed render: all three model rows read Qwen2.5, including the row that wraps to two lines.

## 0.9.9 - a memory figure that can be checked, and renders that show every glyph
- The "does not fit this device" line now says what it compared: "does not fit: needs 6500 MB, allows 6000 MB". Before, it was a verdict with no figures, and the budget behind it was a flat 60 percent of total memory that nothing printed.
- The budget is total memory less a reserve of a fifth, held between 512 MB and 2048 MB, instead of a flat percentage. A test pins the two cases that matter: on a 6 GB phone a 2100 MB model fits and a 6500 MB model does not, and free memory does not change the answer.
- The offscreen renderer now draws at twice the size and averages down. At one pixel per point a thin stroke such as the tail of a Q fell between samples, so "Qwen2.5" was drawn as "Owen2.5" in the committed images. That was the renderer, never the app: the phone draws through the GPU with the same font atlas. Fixed anyway, because an image that misdraws a name is bad evidence.
- The renders take a memory budget from `ZENVI_MEMORY_MB`, and `scripts/renders.sh` sets 6000 MB so the committed images show what a 6 GB phone shows rather than what the machine drawing them has.

## 0.9.8 - Settings rows that fit, and the record corrected
- Model rows in Settings wrap instead of being cut off mid-word at phone width. The row was one unwrapped label; the name now has a column of its own and the action sits beside it. Found by looking at the render, not by a test.
- Removed the line under the engine switch that told him to use the engine switch. It sat directly below the control it described.
- The record now says what his phone actually showed. STATUS and AUDIT carry his own words from 27 December 09:49, "A is not opening but b is opening", with the time, and what that does and does not establish.
- One number for the remaining work, and it lives in STATUS.md. PLAN.md points at it rather than keeping a second copy that can drift.

## 0.9.7 - an interface test he can install
- New test app in `spikes/android-views/`: a chat box and nothing else, plain Android views with no AndroidX and nothing from Google beyond the OS, with our Rust core behind JNI. Its own package, `app.zenvi.views`, so it installs beside Zenvi and touches nothing Zenvi has saved. No model, no account, no network, and no permissions at all.
- The screen answers the three questions by itself: whether the window resized when the keyboard opened, whether what he typed came back identical from the core with the character counts shown, and whether Malayalam and Arabic are shaped and ordered by the platform. The Malayalam and Arabic lines shown are what the core returned, not text stored in the app.
- The Rust side converts UTF-16 to a string and back without a lossy conversion, because a lossy one would hide exactly the fault the test is for. Four tests cover Malayalam, Arabic, a word with combining marks and a joiner, and a buffer too small.
- The JNI entry points are C, linked with the Rust static library by the NDK's own clang. A Rust `cdylib` hides symbols it did not export itself, so the first build produced a library Java could not call; the fix is in `build.sh` and the exported symbol is checked in the built library.
- Published as the prerelease `v0.9.7-interface-test`. Never run on a phone.

## 0.9.6 - the dependency rule is enforced, not remembered
- `dependency-allowlist.txt` lists every one of the 168 crates in the build, grouped by the direct dependency that pulls each one in, with the reason it is there.
- `scripts/dependency-audit.sh` compares that file against the real tree in both directions and runs inside `scripts/security-audit.sh`. A crate in the tree and not in the file fails, so a dependency cannot arrive quietly. A crate in the file and no longer in the tree also fails, so the list cannot rot.
- PLAN.md §0b records piece 1, the storage layer, as done: it is ours on top of allowed cryptography, and the rule that keeps it that way is now a check rather than a sentence.

## 0.9.5 - the screens can be seen without a phone
- New: `scripts/renders.sh` draws every screen the app has to PNG files in `renders/`, offscreen and with no display, and the images are committed. Eight files, 143 KB together.
- It renders the app's own tree, not a copy of it: the harness calls `App::draw`, and `eframe::App::update` now does nothing but call the same function, so there is one widget tree in the codebase and both paths use it.
- The rasteriser is a small software one in `apps/zenvi-app/src/render.rs`: triangles, the font atlas, alpha blending, written against the shapes egui already produces. It does not do egui's gamma conversion, so pixel colours can differ slightly from a device; layout, spacing, wrapping and glyphs do not.
- `renders/settings-high-contrast.png` shows the accessibility settings as a file rather than a description.
- First thing the renders found, in the first image I looked at: long model rows in Settings are clipped at the right edge instead of wrapping. That is a real layout bug, not a rendering artifact, and it is now in STATUS as the next fix.
- Not verified on a phone: these are host builds. A phone's Diagnostics also shows the engine line and the probe button, which a host build has no reason to draw.

## 0.9.4 - high contrast
- A "High contrast" switch in Settings, saved beside the other settings and applied at startup: pure black surfaces, white text, thicker outlines on every widget, and a link colour that stays readable on black.
- The setting is checked with arithmetic, not by eye. The app computes WCAG relative luminance, and a test asserts that text on a panel reaches a contrast ratio of at least 7 to 1 with the setting on, and that the ratio is higher than with egui's own visuals. Another test checks it does not disturb the theme.
- Turning it off puts back exactly the visuals egui started with, held once rather than rebuilt, so the app cannot drift into a third look.
- Not verified on a phone: the switch has not been seen running on a device.

## 0.9.3 - text size, and settings that stop overwriting each other
- Four text sizes: Small, Default, Large, Extra large, saved beside the engine switch and the theme and applied to every text style at startup.
- The sizes are set from egui's own originals each time, so choosing Large and then Default returns to the starting size instead of shrinking below it.
- Fixed a bug this change would have made worse: each setting used to rewrite the whole settings file from the one value it knew, so toggling the engine threw the theme away. One writer now replaces a single line and leaves every other line alone, and a test writes all three settings and reads them back.
- Not verified on a phone: the size picker has not been seen running on a device.

## 0.9.2 - the app opens whether or not the engine can load
- On Android the engine libraries are no longer linked into the app. They are loaded at first use, so llama.cpp's static initialisers run inside a call the app has already marked instead of at process start before any of our code. A fault in the engine now means the app opens and says what went wrong, instead of the app not opening at all.
- `libzenvi_app.so` no longer needs `libllama.so`, `libggml.so` or `libggml-base.so`; it needs only the log, C++ runtime and Android libraries, the same set the reader build had.
- New in Diagnostics: "Probe the engine". It marks the step, starts the engine, registers the CPU backends, reports how many answered and which, and loads no model. If the app dies there, the next run reads "engine probe begin" as the last step.
- Not verified on a phone. Neither the probe nor the deferred load has run on a device.

## 0.9.1 - appearance settings, starting with the accent
- Four accents: Amber, Jade, Iris and Rose. The choice is saved in the same settings file as the engine switch and read back at startup, and it colours the navigation and the state chip.
- Tests: a saved theme reads back and leaves the engine line alone, an unknown name falls back to the default, and every theme round-trips through its key.
- Not built yet from the appearance screen: accent slider, reduce motion, large text, high contrast, language chips. This change is the theme itself, which is the part that touches every screen.

## 0.9.0 - the APK drops from 112 MB to 24.6 MB
- Stripping is now a build step. The shipped libraries carried their symbol tables, which is most of their size: libllama.so was 55.9 MB unstripped and is 5.5 MB stripped.
- The build fails if any shipped library still has a symbol table, so the 112 MB APK cannot come back quietly.
- All seven CPU backends stay. The APK is 24,618,673 bytes, signed, 16 KB aligned, with 12 native libraries.
- Checked after stripping: the backends still differ, armv8.0 with no dot-product, armv8.2 with 1147, armv8.6 adding int8-matrix instructions. Stripping removes names, not code.

## 0.8.9 - the app links llama.cpp as a shared library, with a backend per CPU
- The app no longer carries a static copy of the engine. It links `libllama.so`, `libggml.so` and `libggml-base.so`, and the APK ships those plus one CPU backend per ARM generation, so ggml loads the one that matches the phone's CPU instead of running the baseline everywhere.
- Built and checked: the APK contains 12 native libraries, `libzenvi_app.so` names `libllama.so` and `libggml-base.so` as needed, the signature verifies and the 16 KB alignment check passes.
- Which backend a phone picks is decided by ggml's own CPU detection at load: armv8.0 for the oldest, armv8.2 for anything from about 2018 with dot-product, armv8.6 or armv9 where the newer instructions exist. Nothing in the build decides it, and it cannot be told from the APK alone.
- The APK is 112 MB, which is too big to hand someone as a normal download. The variants overlap (two armv8.2 files, three armv9.2 files) and trimming that is the next task.

## 0.8.8 - arm64 CPU variants built and measured
- `scripts/build-llama-android.sh` builds llama.cpp for arm64 with the dynamic backend loader and one library per CPU generation. Built here: armv8.0, two armv8.2, armv8.6, armv9.0, two armv9.2.
- Measured with the NDK's llvm-objdump: the armv8.0 library has no dot-product or int8-matrix instructions, armv8.2 has 1147 dot-product, armv8.6 adds 260 int8-matrix, armv9.0 has 1324 and 434. The variants really do differ, which is the point of building them.
- Nothing is wired into the app yet. Shipping these beside the app library and letting ggml choose at load is the next step.

## 0.8.7 - the seed belongs to the app, so answers stop repeating
- The sampler chain was built once at load with a fixed seed of 42, so the same question produced the same answer for ever. That was put there so a test could be repeatable, but it was the shipping path too.
- The chain is now built per answer from the temperature in the request and a seed the app takes from the clock at load. The real-model test produced a different sentence on the next run, which is the evidence.


## 0.8.6 - what instructions are actually in the phone build
- `scripts/cpu-features.sh` reports the CPU instructions a packaged library contains, and the Android build now prints it every time. It is how the host build's missing SIMD was confirmed, and it answers the same question for arm64 from the APK rather than from hope.
- Result for the current arm64 build: 2225 baseline NEON multiply-add instructions, zero dot-product, zero int8 matrix. The library is correct and generic.
- Enabling those instructions for the whole library would crash on older phones, so the fix is several CPU variants chosen at load. That is next, and this script is how it will be proven.

## 0.8.5 - why the linked engine measured slow, and a sampler that ignored its temperature
- Found the reason the linked engine looked 15 times slower than the command-line one: the host llama.cpp build was configured with `GGML_NATIVE=OFF` and every SIMD path disabled, so it ran without the CPU's own instructions. The engine was fine; the build was generic.
- The sampler chain added a temperature sampler and then a greedy one, so the temperature had no effect at all. It is now temperature then a distribution with a fixed seed, so the setting does something and a test still gets the same answer twice.
- The real-model test takes its thread count from `ZENVI_TEST_THREADS`, so the same test measures one thread and the four a phone would use.
- Rebuilt llama.cpp for the host with the CPU's own instructions and measured again: 39.0 pieces per second at one thread, 30.4 at four on a one-CPU machine, first words in about 100 ms. The generic build managed 3.0, so the 13 times gap was the build all along.
- Fixed the include path for a build directory whose name is not `build-host` or `build-android`, which is what the native rebuild needed.

## 0.8.4 - the wait for the first words is measured, not guessed
- The linked engine now records when its first piece arrived, so the chat can show "first words in 1405 ms" beside the speed instead of leaving the wait unexplained. The command-line engine still reports nothing there, and nothing is shown when it does not know.
- Measured here, Qwen2.5-0.5B Q4_K_M on this container with one thread: first words in 1405 ms, 16 pieces in 4522 ms, 3.5 pieces per second. The command-line engine with four threads measured 57 tokens per second on the same machine, so the linked path is far slower at one thread and that is the next thing to look at.
- STATUS.md now has a plain-words section on what a user can do today, with no version numbers in it.

## 0.8.3 - where each platform actually stands
- A table in STATUS.md and a short version in the README, one row per platform: what is built, what has run, and what is missing.
- Tried Windows and macOS here: both `cargo check` runs stop in `ring`'s build script, which needs a C compiler for the target. That is a missing toolchain on this machine, not a fault in the code, and the honest answer is that neither platform has been built.

## 0.8.2 - permissions the app never uses, and a path that named the wrong package
- `RECORD_AUDIO`, `POST_NOTIFICATIONS` and `SCHEDULE_EXACT_ALARM` are gone from the manifest. There is no code behind any of them. `INTERNET` stays, because model downloads need it.
- The hardcoded `/storage/emulated/0/Android/data/dev.zenvi.app/files/models` path is gone. It named a package that is not this one, and Android gives the app its real directory through the activity anyway.
- `style-lint.py` now fails on a file it was asked to check but could not find, and the lint list covers `STATUS.md` and `ORCHESTRATOR.md`.
- The public 0.6.0 release note is corrected: it said the engine killed the app, and the cause is unknown.

## 0.8.1 - the C++ probe, for splitting the crash
- A build that links the C++ runtime and does nothing else with it: `ZENVI_PROBE_CXX=1` compiles `shim/zenvi_probe.cpp`, which uses `std::string` so the app library depends on `libc++_shared.so` exactly as an engine build does, and calls it at startup between two startup markers.
- If this build dies with the marker at "cxx probe begin", the C++ runtime or the linker is the fault and llama.cpp is innocent. If it opens, the fault is inside llama.cpp or its initialisers.
- Fixed while building it: the APK packaging only copied `libc++_shared.so` when an engine build directory was set, so a probe build would have shipped without the runtime it depends on and crashed for a reason of our own making.
- Version 0.8.1, versionCode 11.

## 0.8.0 - a build that names the step that killed it
- Every startup step now writes a line to `startup.txt` in the app data directory before the step runs, flushed and synced, so a process that dies leaves the name of the step it died in.
- Steps: process start, window, fonts, paths, engine library load begin, engine library load done, engine library load failed, model open, first token.
- The file survives reinstalling a different build of the same package, so a build without the engine can read what an engine build wrote before it died. Diagnostics shows it at the top: "previous run ended at: engine library load begin", with the build number and the time, and the copy button includes it.
- If nothing was recorded, Diagnostics says so, which means the process died before the app started at all.
- This build carries the engine. It is not a release and is not on the releases page.

### What is still wrong
- The engine has never loaded on his phone, and the cause of the crash is still unknown until this build runs there and the marker is read back.
- No release will be cut until he says so.

## 0.7.2 - the engine switch survives the app closing
- The switch was memory only, fed by an environment variable a phone cannot set, so the chat told him to turn it on in Settings and it lasted until the process ended. It is now saved to `settings.txt` in the app data directory and read back at startup.
- If the file cannot be written, the app says so and the change lasts for that session instead of failing silently.
- Three tests cover it: a saved switch reads back both ways, a missing file means the default, and a file without the setting means the default.

## 0.7.1 - the home screen stops promising what is not there
- The input says "Ask anything". It no longer says "or hold to talk", because there is no voice code.
- The three starting cards are gone. "Summarise a PDF" had no file handling and "Where did my money go this week?" pointed at a screen that is never built. In their place is one line: "Not built yet: voice, reading a PDF, and the Green Ledger."
- The home header was drawn twice, once by the top bar and once by the body. The body copy is gone and the top bar is the only header.
- Captured from the running window: one header, the greeting, the input and the honesty line are laid out as intended. The capture from a virtual display scrambles glyphs, so nothing is claimed about how the text looks on a real screen.

## 0.7.0 - the request log, and a way back to Diagnostics
- The request log now exists. Every model download writes one line with time, host, purpose, route and size to `requests.log` in the app data directory, and a failed download is written too, with a size of zero.
- The Diagnostics screen shows that log with a copy button, so the privacy claim in SECURITY.md and the README is now a feature rather than a promise.
- Diagnostics is reachable again: the five-item bar has no room for it, so Settings carries a button to it.
- A broken line in the log is skipped rather than breaking the screen, and a log that cannot be written does not stop a download.
- Verified here: a real download over TLS wrote exactly one line, `host huggingface.co`, `purpose model download`, `bytes 4856`.

### What is still wrong
- The log covers model downloads only, because that is the only outbound request the app makes. Cloud inference does not exist yet.
- Everything else in the review list stands: no CI (blocked on a token scope), unused permissions in the manifest, the hardcoded storage path, the home screen offering voice and a PDF card that do nothing, and the launch cause still unknown.

## 0.6.1 - the same bisection, with the first screen guarded
- Same as 0.6.0: no engine, startup log on screen. The difference is that a panic while installing fonts or building the first screen is caught and logged, and the app falls back to plain fonts rather than aborting. If the crash was a panic in that step, this build opens.
- versionCode 7, so it replaces 0.6.0.

## 0.6.0 - a build with no engine, to find out where it dies
- 0.5.0 also closed on his phone: a white screen for a second or two, then back to the home screen. A white screen means a window existed before the process ended, so the failure is after the window, not in loading the library.
- This build has no llama.cpp at all: no C++ runtime, no shim, one native library that needs only system libraries, and the engine reported as absent. If it opens, the window and the app shell are fine and the engine is what kills it. If it white-screens the same way, the fault is in the window or the activity.
- The startup log is shown on the chat screen, above the conversation, until it is dismissed. No cable needed to read it.
- Startup lines also go to logcat under the tag `zenvi`.
- If the window cannot be created, the app records the exact error and tries once more with hardware acceleration off, which is slower but works on more drivers.
- The version code is 6, so it replaces 0.5.0.

- The first screen is built inside `catch_unwind`: a panic while installing fonts or building the app is logged and the app falls back to plain fonts instead of aborting. A `no-bundled-fonts` feature builds the next bisection step, with no bundled scripts at all.

### What this build cannot do
- No engine and no chat. It exists to answer one question.
- Everything in the 0.5.0 list stands.

## 0.5.0 - the launch crash
- The 0.4.0 APK installed and closed immediately on his phone. The cause was in how the native libraries were packaged, not in the engine: they were deflated inside the APK and aligned to 4 bytes, while the manifest told Android to load them straight from the APK. That combination fails on a device with 16 KB pages and can fail on any device, and the process dies before a window exists.
- Fixed at the packaging level: libraries are stored uncompressed, aligned to 16 KB with `zipalign -P 16`, the manifest sets `extractNativeLibs="false"` to match, and the build now fails if the alignment check does not pass.
- A panic hook records the place and message to the diagnostics log before the process goes down, and startup writes a line at each step: entry, window creation, first frame, and any error from the window system. Diagnostics shows that startup block above the log.
- The engine is still loaded lazily, on the first question, never at startup. A load failure becomes an error in the chat instead of a crash.
- The log is written to the app's external files directory when there is one, so it can be pulled from the phone without a cable.
- `versionCode` is now 5 and rises with each build, so an install replaces the previous one cleanly.

### What this build cannot do yet
- It has not been run on a phone here either. The crash is fixed on the causes that can be checked in the file; if it still closes, the log now names the reason.
- Everything in the 0.4.0 list stands: no free-space check before a download, no cancel or resume, 4096-token context, arm64 only, and voice, memory, tasks and the ledger screen unbuilt.

## 0.4.0 - models can be downloaded in the app, and the 3B entry is gone
- Settings now lists the catalogue with size, memory need and licence, and downloads a model into the app's models folder with a progress bar. It becomes the model in use as soon as the file verifies.
- Downloads are verified, not trusted: the bytes go to a `.part` file, are hashed as they arrive, and are only renamed into place when the size and SHA-256 match the pinned values. A wrong or truncated file leaves nothing behind.
- Checksums are pinned in the catalogue from the publisher's own file metadata, and every entry carries the revision it was read at, so a download cannot drift. 0.5B is 491,400,032 bytes at sha256 74a4da8c...a9db; 1.5B is 1,117,320,736 bytes at 6a1a2eb6...407e; 7B is two parts, each with its own checksum.
- Qwen2.5-3B is removed from the catalogue. Its weights are non-commercial, so a GPL app cannot offer it. A test now fails if any offered model has a licence this app cannot use, and another fails if any part is missing a checksum.
- The only code that opens a socket is `zenvi-core::net`, and the security audit now fails if `ureq`, `rustls` or `std::net` appear anywhere else.
- Verified here: a real download over TLS with the pinned size and checksum, a wrong checksum refused with nothing left on disk, a short file refused, and a source that sends too much stopped early.

### What this build cannot do yet
- Still not run on a phone.
- The download needs a network and about 500 MB of free space for the smallest model; free space is not checked before it starts.
- There is no way to cancel a download once started, and no resume.
- 7B is offered as two parts; llama.cpp reads the pair from one folder, which is untested on a device.

## 0.3.0 - llama.cpp linked, and an APK that carries it
- The arm64 APK now contains llama.cpp itself: `lib/arm64-v8a/libzenvi_app.so` is 14.3 MB and holds the engine, with the NDK's `libc++_shared.so` beside it. The APK is 6.6 MB, signed, 16 KB aligned.
- The Android build links only the shared library. The desktop binary would have linked the same native libraries for nothing, and it was the thing failing: the host llama.cpp build is not position independent, so it cannot go into a shared object.
- bionic has no `pthread_atfork`; llama.cpp calls it to reset thread state after a fork. The shim carries a weak definition that registers nothing, which is correct for an app that never forks.
- The app finds its own model: `ZENVI_MODEL` if set, else the largest `.gguf` in its models folder (`/storage/emulated/0/Android/data/dev.zenvi.app/files/models` on Android, `~/.local/share/zenvi/models` on Linux).
- Host linking of llama.cpp is opt-in (`ZENVI_LLAMA_LINK_HOST=1`), so `scripts/test.sh` and a plain desktop build work with no llama.cpp build present.

### What this build cannot do yet
- It has not run on a phone. Nothing about startup, memory use or speed on a device is known.
- No model ships with it and there is no download screen; a `.gguf` has to be pushed into the models folder by hand.
- arm64 only. No 32-bit ARM and no x86_64 for an emulator.
- Context is requested at 4096 tokens, which on the host needed a 307 MiB buffer at 2048. On a small phone that may fail to allocate; the memory-based model choice is not built yet.

## 0.3.0 - llama.cpp linked, generating on the host
- llama.cpp is now linked into the app through a small C shim (`crates/zenvi-infer/shim/zenvi_llama.c`). The shim keeps every struct layout in C, compiled against the real headers, so an upstream layout change breaks the build instead of corrupting memory at run time.
- New `LlamaLinked` engine behind the same `Engine` trait as the command-line backend.
- Verified on the host with Qwen2.5-0.5B Q4_K_M: it generated "Hello! It's a pleasure to meet you!" in 4.8 s through the linked path.
- The arm64 static libraries for Android are built and recorded; linking them into the APK is the next step.

## 0.2.1 - shell decision settled
- Ran the iced spike to completion. iced lays Arabic and Hebrew out right to left correctly and renders Malayalam and Devanagari properly with the Noto fonts, but Arabic letters are not joined and several Hebrew letters stay as boxes.
- Decision: egui stays. RTL languages are marked unavailable until a shaping pipeline exists, and iced is dropped as the replacement rather than left open.

## 0.2.0 - diagnostics
- Local diagnostics log: every start, engine error and finished answer is written to a plain text file in the app's own data directory, capped at 500 lines and trimmed so it cannot grow without limit. Five tests.
- Diagnostics page in the app shows platform, version, model path and the log tail, with a Copy button. Nothing is uploaded; he decides what to send.
- Android now takes its log directory from the activity's internal data path, so a build that fails to start still leaves a line.
- New APK, still without a working chat on Android: the engine is the next piece.

## 2026-12-26 - repository published
- History rewritten to drop the build output that one commit had carried (106 binary objects), verified by tree hash `1978df5c` unchanged and zero objects left under the removed paths, then force-pushed.
- Security audit passing and history clean, which were the two conditions. The repository is public as of today: https://github.com/aicon-hub/zenvi
- No release and no APK are published; the public tree is source only.

## 0.1.0 - first Android APK
- `Zenvi-0.1.0.apk` builds: 3.5 MB, arm64, minSdk 26, targetSdk 35, signed, zipaligned, 16 KB page aligned. Built with cargo-ndk and aapt2, no Gradle.
- The app is now a library with a desktop entry point and an Android NativeActivity entry point, so both share one UI.
- Fixed before delivery: the native library was packed where Android would not find it, and the first build was not 16 KB page aligned.
- Not installed or run on any device yet.

## 0.0.11 - Malayalam voice, first round trip
- Offline text to speech works: piper with a Malayalam voice produced 6.44 s of audio for one sentence, on CPU, in about a second. The output peaks at 0 dB, so it needs normalising.
- Offline speech to text works: sherpa-onnx with whisper-tiny transcribed that audio back to the right sentence, but romanised and with errors ("zenvi" heard as "seni"). whisper-tiny is not good enough for Malayalam.
- No Malayalam voice in the piper voices repository can be shipped yet: one has no licence statement for its training data, the other's data is CC BY-SA 4.0.
- Not tested: real microphone, phone speaker, or a person listening.

## 0.0.10 - iced spike
- Added `spikes/iced-script`, a throwaway app that renders English, Malayalam, Arabic, Hebrew and Devanagari so the result can be looked at.
- Result: iced lays Arabic and Hebrew out right to left in the correct order, which egui cannot do. Glyph fallback for the bundled Noto fonts did not work on the first attempt; a second attempt with explicit family names never finished building, so it is unresolved and not claimed.
- Decision: stop the spike. egui stays for now (Malayalam and Devanagari render correctly with bundled fonts), RTL languages are marked unavailable in the UI until a shaping pipeline exists, and the work moves to the phone build.

## 0.0.9 - plan v5, and three corrections owned
- **Qwen2.5-3B-Instruct is not Apache-2.0.** v4 listed it as free to ship. Hugging Face reports `license:other` for that repository (the Qwen non-commercial licence). It is removed from the catalogue. Qwen2.5-0.5B/1.5B/7B and Qwen3-1.7B/4B are Apache-2.0 and stay.
- **rhasspy/piper was the wrong repository.** It is MIT but no longer where the engine is developed. The plan now points at piper1-gpl (GPL-3.0, compatible with Zenvi) and sherpa-onnx, and every voice has to carry its own licence before it can be chosen.
- **The curl pipe is gone.** The install page now gives download, signature check with minisign, then run. Piping a download into a shell was a bad default for a security-sensitive app.
- UI test before the design stage: egui renders Malayalam, Arabic, Hebrew and Devanagari as empty boxes with its default fonts, and with Noto fonts bundled Arabic and Hebrew come out reversed and unjoined. egui cannot do RTL, so an iced spike is added as S3a and the shell may move.
- Plan v5 also adds: domain allow-list and a confirmation before private data leaves through a URL, browser traffic in the request log, GitHub tokens in the keystore with enforced expiry, laptop energy counted for mesh requests, NNAPI dropped, a consistent four-platform table, Android developer verification, the skills editor with import/export/share, importing his own GGUF and own model server, encrypted backup and restore, one permissions screen with stop, history and undo, accessibility as a gate, and the Malayalam voice test moved into S2.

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
