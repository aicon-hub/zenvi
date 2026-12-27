#!/usr/bin/env bash
# Security gate. Every check prints PASS or FAIL; any FAIL exits non-zero.
set -uo pipefail
cd "$(dirname "$0")/.."
export PATH="$HOME/.cargo/bin:$PATH"
fail=0
say() { printf '%-46s %s\n' "$1" "$2"; }

# 1. No secrets in the tree.
if grep -rInE '(sk-[A-Za-z0-9]{20,}|github_pat_[A-Za-z0-9_]{20,}|AIza[0-9A-Za-z_-]{30,}|-----BEGIN [A-Z ]*PRIVATE KEY-----)' \
      --exclude-dir=target --exclude-dir=.git . ; then
  say "secrets in tree" "FAIL"; fail=1
else
  say "secrets in tree" "PASS"
fi

# 2. No keys, keystores or env files committed.
if git ls-files | grep -qE '(\.jks$|\.keystore$|^\.env|secrets\.)'; then
  say "key material committed" "FAIL"; fail=1
else
  say "key material committed" "PASS"
fi

# 3. Only the network gateway may open sockets.
leaks=$(grep -rIn --include='*.rs' -E '(TcpStream|UdpSocket|reqwest::|hyper::|ureq::|rustls::|std::net::)' crates apps 2>/dev/null \
        | grep -v 'zenvi-core/src/net' || true)
if [ -n "$leaks" ]; then
  say "socket opened outside zenvi-core::net" "FAIL"; fail=1
  echo "$leaks"
else
  say "socket opened outside zenvi-core::net" "PASS"
fi

# 3b. One version number: the crate and the APK must agree, because the app
# shows its own version to the person using it.
cargo_version=$(grep -m1 '^version' Cargo.toml | cut -d'"' -f2)
apk_version=$(grep -o 'android:versionName="[^"]*"' platforms/android/AndroidManifest.xml | cut -d'"' -f2)
if [ "$cargo_version" = "$apk_version" ]; then
  say "version in Cargo.toml matches the Android manifest ($cargo_version)" "PASS"
else
  say "version in Cargo.toml ($cargo_version) matches the Android manifest ($apk_version)" "FAIL"
  fail=1
fi

# 4. Dependency + licence inventory: every crate's licence must be on the list.
# CDLA-Permissive-2.0 is the licence on the Mozilla CA root certificate data
# that webpki-roots carries. It covers data, not code, and it is permissive, so
# it is compatible with shipping this app under the GPL.
ALLOWED='(MIT|Apache-2.0|BSD-2-Clause|BSD-3-Clause|ISC|Zlib|MPL-2.0|Unicode-3.0|Unicode-DFS|CC0|Unlicense|0BSD|BSL-1.0|GPL-3.0-or-later|CDLA-Permissive-2.0)'
if cargo metadata --format-version 1 >/tmp/zenvi-deps.json 2>/dev/null; then
  total=$(jq '.packages | length' /tmp/zenvi-deps.json)
  bad=$(jq -r '.packages[] | "\(.name) \(.license // "NONE")"' /tmp/zenvi-deps.json | grep -vE "$ALLOWED" || true)
  if [ -n "$bad" ]; then
    say "licences outside the allow-list" "FAIL"; fail=1
    echo "$bad"
  else
    say "licences outside the allow-list ($total crates)" "PASS"
  fi
else
  say "dependency metadata readable" "FAIL"; fail=1
fi

# 5. Android manifest audit (only when the platform layer exists).
if [ -f platforms/android/AndroidManifest.xml ]; then
  m=platforms/android/AndroidManifest.xml
  grep -q 'android:allowBackup="false"' "$m" && say "allowBackup=false" "PASS" || { say "allowBackup=false" "FAIL"; fail=1; }
  grep -q 'android:usesCleartextTraffic="false"' "$m" && say "cleartext traffic disabled" "PASS" || { say "cleartext traffic disabled" "FAIL"; fail=1; }
  exported=$(grep -c 'android:exported="true"' "$m" || true)
  if [ "$exported" -eq 1 ]; then
    say "exactly one exported component" "PASS"
  else
    say "exactly one exported component (found $exported)" "FAIL"; fail=1
  fi
fi

echo
# Every check below runs even when one above failed, so a single run reports
# everything that is wrong rather than the first thing.
# The pin that keeps an upgrade installable: the package name and the signing
# key must be present and named, so a missing file fails here rather than at a
# build or on a phone.
IDENTITY=platforms/android/identity.txt
if [ -f "$IDENTITY" ] \
   && grep -q '^package=' "$IDENTITY" \
   && grep -q '^signer=' "$IDENTITY"; then
    say "install identity is pinned" "PASS"
else
    say "install identity is pinned" "FAIL"; fail=1
fi

# Dependency tree against dependency-allowlist.txt: a crate cannot arrive
# without a written reason, and the list cannot rot.
if ./scripts/dependency-audit.sh > /tmp/zenvi-dependency-audit.txt 2>&1; then
    say "dependency list matches the tree" "PASS"
else
    say "dependency list matches the tree" "FAIL"; cat /tmp/zenvi-dependency-audit.txt; fail=1
fi

if [ "$fail" -eq 0 ]; then
    echo "security audit: PASSED"
else
    echo "security audit: FAILED"
fi
exit "$fail"
