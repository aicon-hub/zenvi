# Zenvi

A local-first personal AI assistant for Android and desktop. Models run on the device; cloud is opt-in and always labelled.

Status: **early builds**. Android arm64 test builds up to 0.6.1 are attached to the GitHub releases, and none of them has been proved to run on a phone with the model engine loaded. See [PLAN.md](PLAN.md) and [STATUS.md](STATUS.md) for what is built, what failed and what is unverified.

- No telemetry, analytics, ads or Google SDKs.
- Your API keys stay encrypted in the platform keystore.
- Every network request is written to a log you can read on the Diagnostics screen. Model downloads are the only outbound request the app makes today.
- The app asks before it sends, posts, buys, deletes, pushes or merges anything.

Licence: GPL-3.0-or-later. See [LICENSE](LICENSE).
