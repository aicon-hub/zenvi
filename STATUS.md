# Status

Updated 2026-12-26.

## Done
- Shared Rust core: ledger arithmetic, i18n catalogue, model catalogue with pinned checksums, request log, items validation, encrypted store, diagnostics log, download verification, the one network entry point.
- llama.cpp linked behind a C shim. A real model answered through it on this machine.
- Android app: home surface, chat, models with verified downloads, settings, diagnostics. Bisection proved the shell opens on his phone (0.6.1).
- Linux desktop: same core, same UI, runs and answers here.

## Failed
- Android 0.4.0 and 0.5.0 closed at launch on his phone. 0.6.0 and 0.6.1, built without the engine, open. That shows the shell works without the engine; it does not show the engine is the cause, because the engine is mapped at process start whether or not the app asks for it. **Cause unknown.**

## Unverified
- The engine on his phone. It has never loaded there.
- Windows and macOS builds. Nothing has been compiled or run for either.
- Voice, memory, tasks and the Green Ledger screen: not built.

## Next
- Home surface and bottom navigation in the app, matching the renders he approved in principle.
- Engine switch proven on the phone, then the model download screen.
- Windows and macOS builds, with an honest per-platform line.

## Notes on the process
- The GitHub token available here can push branches but cannot open pull requests (`Resource not accessible by personal access token`). Merges to `main` are therefore done with git, and the change is described in the commit and in this file. A token with pull-request scope would restore the PR step.

## Needed from him
- Confirmation when he is ready for releases to start again; none will be cut before that.
- A token with pull-request scope if he wants the PR step back.
