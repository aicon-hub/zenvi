# Status

Updated 2026-12-27.

## Done
- The engine switch is saved to `settings.txt` and read back at startup, so it is a real setting rather than a session flag.
- The home screen no longer offers work that does not exist: no "hold to talk", no PDF card, no ledger card, and one header instead of two.
- The request log: model downloads write host, purpose, route and size to `requests.log`, shown on Diagnostics with a copy button. Diagnostics is reachable from Settings.
- Shared Rust core: ledger arithmetic, i18n catalogue, model catalogue with pinned checksums, request log, items validation, encrypted store, diagnostics log, download verification, the one network entry point.
- llama.cpp linked behind a C shim. A real model answered through it on this machine.
- Android app: home surface, chat, models with verified downloads, settings, diagnostics. Bisection proved the shell opens on his phone (0.6.1).
- Linux desktop: same core, same UI, runs and answers here.

## Failed
- Android 0.4.0 and 0.5.0 closed at launch on his phone. 0.6.0 and 0.6.1, built without the engine, open. That shows the shell works without the engine; it does not show the engine is the cause, because the engine is mapped at process start whether or not the app asks for it. **Cause unknown.**

## Reading the startup marker
- If the reader build shows "previous run ended at: engine library load begin", the crash is inside the engine load itself.
- If it shows "process start" or "window", the engine loaded and something later killed it.
- If it shows "previous run: nothing recorded", the process died before the app's own code ran. Before the first marker, only three things execute: the Android linker loading the app library and its dependencies, the C++ static initialisers of llama.cpp and ggml, and `ANativeActivity_onCreate` before it reaches `android_main`. That narrows the fault to the library or its constructors, not to anything the app does afterwards.

## Ready for the next diagnosis step
- 0.8.1 is the C++ probe: it links the C++ runtime and nothing else, and marks "cxx probe begin" and "cxx probe done" around the call. It splits a library-load failure into the runtime and the engine.

## Unverified
- The engine on his phone. It has never loaded there.
- Windows and macOS builds. Nothing has been compiled or run for either.
- Voice, memory, tasks and the Green Ledger screen: not built.

## Blocked
- **CI cannot be added with the token available here.** GitHub rejects a push that contains `.github/workflows/` unless the token carries the `workflow` scope, and this one does not: `refusing to allow a Personal Access Token to create or update workflow ... without workflow scope`. The workflow file is written and waiting at `/workspace/zenvi-pending/ci.yml`; it needs a token with that scope, or a commit made from his account.
- **Pull requests cannot be opened with this token either** (`Resource not accessible by personal access token`), so merges are done with git.

## Next
- Read the startup marker from his phone after 0.8.0 runs there: the last line names the step that killed the process.
- The version check must read the built APK, not the manifest, because build-android.sh passes its own version to aapt2.
- Home surface and bottom navigation in the app, matching the renders he approved in principle.
- Engine diagnosis with a real logcat or tombstone before any engine-carrying build goes to his phone.
- Windows and macOS builds, with an honest per-platform line.

## Notes on the process
- The GitHub token available here can push branches but cannot open pull requests (`Resource not accessible by personal access token`). Merges to `main` are therefore done with git, and the change is described in the commit and in this file. A token with pull-request scope would restore the PR step.

## Needed from him
- Confirmation when he is ready for releases to start again; none will be cut before that.
- A token with `workflow` scope, or a commit from his account, to land the CI workflow.
- A token with pull-request scope if he wants the PR step back.
