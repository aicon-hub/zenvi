# Zenvi

A local-first personal AI assistant for Android and desktop. Models run on the device; cloud is opt-in and always labelled.

Status: **early builds**. Android arm64 test builds up to 0.6.1 are attached to the GitHub releases, and none of them has been proved to run on a phone with the model engine loaded. See [PLAN.md](PLAN.md) and [STATUS.md](STATUS.md) for what is built, what failed and what is unverified.

- No telemetry, analytics, ads or Google SDKs.
- Your API keys stay encrypted in the platform keystore.
- The app is meant to log every network request where you can read it. That log is not built yet, so treat this as a plan rather than a promise.
- The app asks before it sends, posts, buys, deletes, pushes or merges anything.

Licence: GPL-3.0-or-later. See [LICENSE](LICENSE).
