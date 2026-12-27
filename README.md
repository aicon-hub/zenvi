# Zenvi

A local-first personal AI assistant for Android and desktop. Models run on the device; cloud is opt-in and always labelled.

Status: **early builds**. Android arm64 test builds are on the GitHub releases; the newest, 0.9.2, is a third asset on the `v0.8.0-diagnosis` prerelease. No build has yet loaded the model engine on a phone: the engine is now loaded at first use rather than linked into the app, and that change is untested on a device. See [PLAN.md](PLAN.md) and [STATUS.md](STATUS.md) for what is built, what failed and what is unverified.

- No telemetry, analytics, ads or Google SDKs.
- Your API keys stay encrypted in the platform keystore.
- Every network request is written to a log you can read on the Diagnostics screen. Model downloads are the only outbound request the app makes today.
- The app asks before it sends, posts, buys, deletes, pushes or merges anything.

## Where each platform stands
- **Android (arm64):** APKs build and sign. The app opens on the test phone with no engine linked; the model engine has never loaded there.
- **Linux:** builds and runs, and answers with a local model through the command-line engine.
- **Windows and macOS:** not built. The typecheck stops in `ring`, which needs a C toolchain for those targets, so those builds need their own machine or CI runner.

Licence: GPL-3.0-or-later. See [LICENSE](LICENSE).
