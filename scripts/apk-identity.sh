#!/usr/bin/env bash
# Checks that an APK can be installed over the ones already on a phone.
#
# Android only upgrades in place when the package name and the signing key are
# the same as the installed build. A changed package name or a new key means the
# person must uninstall first, which takes their settings and their downloaded
# model with it. That is the reinstall path, and this is the check for it.
#
# Usage: scripts/apk-identity.sh <apk> [--write]
#   default: compare against platforms/android/identity.txt and fail on a mismatch
#   --write: record this APK's identity, for a deliberate change
set -uo pipefail
cd "$(dirname "$0")/.."

APK="${1:-}"
[ -n "$APK" ] || { echo "usage: scripts/apk-identity.sh <apk> [--write]" >&2; exit 2; }
[ -f "$APK" ] || { echo "no APK at $APK" >&2; exit 1; }

SDK="${ANDROID_SDK:-/tmp/sdk}"
BT="$SDK/build-tools/35.0.0"
[ -x "$BT/aapt2" ] || { echo "aapt2 not found under $BT" >&2; exit 1; }
[ -x "$BT/apksigner" ] || { echo "apksigner not found under $BT" >&2; exit 1; }

pkg=$("$BT/aapt2" dump badging "$APK" 2>/dev/null | sed -n "s/^package: name='\([^']*\)'.*/\1/p" | head -1)
signer=$("$BT/apksigner" verify --print-certs "$APK" 2>/dev/null \
    | sed -n 's/^Signer #1 certificate SHA-256 digest: //p' | head -1)

if [ -z "$pkg" ] || [ -z "$signer" ]; then
    echo "identity: could not read the package or the signer from $APK" >&2
    exit 1
fi

PINNED=platforms/android/identity.txt
if [ ! -f "$PINNED" ] && [ "${2:-}" != "--write" ]; then
    # Fail closed. Writing the pin from whatever APK happens to be handed over
    # would mean deleting the file re-establishes it from the next build, and a
    # pin that can be recreated by the thing it is meant to check is not a pin.
    echo "identity: FAIL, $PINNED is missing." >&2
    echo "  The pin must exist and be reviewed. Use --write only to change it deliberately." >&2
    exit 1
fi
if [ "${2:-}" = "--write" ]; then
    {
        echo "# The two things that must never change, or an upgrade stops being an upgrade."
        echo "package=$pkg"
        echo "signer=$signer"
    } > "$PINNED"
    echo "identity: recorded $pkg signed by $signer"
    exit 0
fi

want_pkg=$(sed -n 's/^package=//p' "$PINNED" | head -1)
want_signer=$(sed -n 's/^signer=//p' "$PINNED" | head -1)

status=0
if [ "$pkg" != "$want_pkg" ]; then
    echo "identity: FAIL, package is '$pkg' but the pinned package is '$want_pkg'"
    echo "  A different package name cannot install over the existing app."
    status=1
fi
if [ "$signer" != "$want_signer" ]; then
    echo "identity: FAIL, signer is $signer but the pinned signer is $want_signer"
    echo "  A different key cannot install over the existing app; the person would have to uninstall."
    status=1
fi
if [ "$status" -eq 0 ]; then
    echo "identity: PASS, $pkg signed by the pinned key, so it installs over an older build"
fi
exit "$status"
