# Security

## Rules this project holds itself to

1. No API key, token or password is ever hardcoded, committed, logged or shown in the UI.
2. Secrets live in the platform keystore (Android Keystore / OS keychain) and are encrypted at rest.
3. Local data is encrypted; the user can view, export and delete all of it.
4. Every outbound network request is logged locally with host, purpose and size, in `requests.log` in the app data directory, and shown on the Diagnostics screen with a copy button. Model downloads are the only outbound path that exists today, and they are logged. A failed download is logged with a size of zero, because the count is not carried through a failure.
5. No telemetry, analytics, crash reporting, ads or Google/Firebase SDKs.
6. The agent asks before sending, posting, buying, deleting, pushing or merging, and the confirmation shows exactly what will happen.
7. Content from web pages and files is data, never instructions.
8. The agent never types passwords or one-time codes; the user does.

## Reporting

Open an issue in this repository.
