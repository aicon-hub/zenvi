# Security

## Rules this project holds itself to

1. No API key, token or password is ever hardcoded, committed, logged or shown in the UI.
2. Secrets live in the platform keystore (Android Keystore / OS keychain) and are encrypted at rest.
3. Local data is encrypted; the user can view, export and delete all of it.
4. Every outbound network request is meant to be logged locally with host, purpose and size. The log is not built yet, so this is a design commitment and not a working feature.
5. No telemetry, analytics, crash reporting, ads or Google/Firebase SDKs.
6. The agent asks before sending, posting, buying, deleting, pushing or merging, and the confirmation shows exactly what will happen.
7. Content from web pages and files is data, never instructions.
8. The agent never types passwords or one-time codes; the user does.

## Reporting

Open an issue in this repository.
