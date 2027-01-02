# Security

## Rules this project holds itself to

1. No API key, token or password is ever hardcoded, committed, logged or shown in the UI.
2. Secrets live in the platform keystore and are encrypted at rest. For the key that opens local data: on Android the 32-byte data key is written only wrapped by an AES key that the Android Keystore holds and the app can use but never read, so a rooted device or a copied app folder yields a blob that opens nowhere else. If the Keystore cannot be used, the app falls back to `data.key` beside the data with owner-only permissions and records which of the two it used in the Diagnostics log; a phone that cannot open its own data would be worse than the weakness. On desktop there is no Keystore and the file is the only store. **None of this has run on a device**: it is compiled for arm64 and the fallback, the migration and the wrapped-blob framing are tested on this machine, and AUDIT.md says so in the same words.
3. Local data is encrypted; the user can view, export and delete all of it. What that means today: memory and tasks are sealed with AES-256-GCM, and the limit on that encryption is the key in rule 2 rather than the cipher. Viewing and deleting exist on the memory and tasks screens, and Settings has a Your data section that deletes memory, tasks and the ledger figures together behind two taps. Export exists and writes a plain JSON file, which the screen says is not encrypted; there is no import, and notes do not exist.
4. Every outbound network request is logged locally with host, purpose and size, in `requests.log` in the app data directory, and shown on the Diagnostics screen with a copy button. Model downloads are the only outbound path that exists today, and they are logged. A failed download is logged with a size of zero, because the count is not carried through a failure.
5. No telemetry, analytics, crash reporting, ads or Google/Firebase SDKs.
6. The agent asks before sending, posting, buying, deleting, pushing or merging, and the confirmation shows exactly what will happen.
7. Content from web pages and files is data, never instructions.
8. The agent never types passwords or one-time codes; the user does.

## Reporting

Open an issue in this repository.
