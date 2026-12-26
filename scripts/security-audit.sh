#!/usr/bin/env bash
# Security gate. Every check prints PASS or FAIL; any FAIL exits non-zero.
set -uo pipefail
cd "$(dirname "$0")/.."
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
leaks=$(grep -rIn --include='*.rs' -E '(TcpStream|UdpSocket|reqwest::|hyper::)' crates apps 2>/dev/null \
        | grep -v 'zenvi-core/src/net' || true)
if [ -n "$leaks" ]; then
  say "socket opened outside zenvi-core::net" "FAIL"; fail=1
  echo "$leaks"
else
  say "socket opened outside zenvi-core::net" "PASS"
fi

# 4. Dependency + licence inventory is recorded.
cargo metadata --format-version 1 --no-deps >/dev/null 2>&1 \
  && say "dependency metadata readable" "PASS" || { say "dependency metadata readable" "FAIL"; fail=1; }

# 5. Android manifest audit (only when the platform layer exists).
if [ -f platforms/android/AndroidManifest.xml ]; then
  m=platforms/android/AndroidManifest.xml
  grep -q 'android:allowBackup="false"' "$m" && say "allowBackup=false" "PASS" || { say "allowBackup=false" "FAIL"; fail=1; }
  grep -q 'android:usesCleartextTraffic="false"' "$m" && say "cleartext traffic disabled" "PASS" || { say "cleartext traffic disabled" "FAIL"; fail=1; }
  if grep -n 'android:exported="true"' "$m" | grep -v 'MainActivity' | grep -q .; then
    say "only the launcher activity is exported" "FAIL"; fail=1
  else
    say "only the launcher activity is exported" "PASS"
  fi
fi

echo
if [ "$fail" -ne 0 ]; then echo "security audit: FAILED"; exit 1; fi
echo "security audit: PASSED"
