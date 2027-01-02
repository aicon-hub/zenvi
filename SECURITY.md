# Security

## Rules this project holds itself to

1. No API key, token or password is ever hardcoded, committed, logged or shown in the UI.
2. Secrets live in the platform keystore (Android Keystore / OS keychain) and are encrypted at rest. That is the rule, and it is not what the build does yet for the key that opens local data: that key is 32 random bytes in `data.key` beside the data, owner-only, created on first use. On Android the app's private folder is sandboxed and `allowBackup` is false, so another app cannot read it and a backup does not carry it, but a rooted device or an extracted app folder can. The keystore is the upgrade and is not wired; PLAN.md §14 and AUDIT.md say the same in the same words.
3. Local data is encrypted; the user can view, export and delete all of it. What that means today: memory and tasks are sealed with AES-256-GCM, and the limit on that encryption is the key in rule 2 rather than the cipher. Viewing and deleting exist on the memory and tasks screens, and Settings has a Your data section that deletes memory, tasks and the ledger figures together behind two taps. Export exists and writes a plain JSON file, which the screen says is not encrypted; there is no import, and notes do not exist.
4. Every outbound network request is logged locally with host, purpose and size, in `requests.log` in the app data directory, and shown on the Diagnostics screen with a copy button. Model downloads are the only outbound path that exists today, and they are logged. A failed download is logged with a size of zero, because the count is not carried through a failure.
5. No telemetry, analytics, crash reporting, ads or Google/Firebase SDKs.
6. The agent asks before sending, posting, buying, deleting, pushing or merging, and the confirmation shows exactly what will happen.
7. Content from web pages and files is data, never instructions.
8. The agent never types passwords or one-time codes; the user does.

## Reporting

Open an issue in this repository.
