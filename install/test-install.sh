#!/usr/bin/env bash
# Tests for the installer. No network: the download step is checked by its
# https rule, and the checksum and install steps run against local fixtures.
set -uo pipefail

HERE="$(cd "$(dirname "$0")" && pwd)"
export ZENVI_SOURCE_ONLY=1
# shellcheck source=/dev/null
. "$HERE/install.sh"
set +e

pass=0
fail=0
ok() { printf 'ok   %s\n' "$1"; pass=$((pass + 1)); }
no() { printf 'FAIL %s\n' "$1"; fail=$((fail + 1)); }

tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT

# --- architecture ---------------------------------------------------------
arch="$(detect_arch)"
case "$arch" in
    x86_64|aarch64) ok "detect_arch returns $arch on this machine" ;;
    *) no "detect_arch returned '$arch'" ;;
esac

mkdir -p "$tmp/fakebin"
cat >"$tmp/fakebin/uname" <<'EOF'
#!/usr/bin/env bash
case "$1" in
  -s) echo "${FAKE_OS:-Linux}" ;;
  -m) echo "${FAKE_ARCH:-x86_64}" ;;
  *) echo "unexpected uname call: $*" >&2; exit 1 ;;
esac
EOF
chmod +x "$tmp/fakebin/uname"

out="$(PATH="$tmp/fakebin:$PATH" FAKE_ARCH=aarch64 detect_arch)"
[ "$out" = "aarch64" ] && ok "aarch64 maps to aarch64" || no "aarch64 mapped to '$out'"

out="$(PATH="$tmp/fakebin:$PATH" FAKE_ARCH=i686 detect_arch 2>&1)"
status=$?
[ $status -ne 0 ] && ok "i686 is refused" || no "i686 was accepted"
case "$out" in *"unsupported architecture: i686"*) ok "the refusal names the architecture" ;; *) no "refusal text was '$out'" ;; esac

out="$(PATH="$tmp/fakebin:$PATH" FAKE_OS=Darwin detect_os 2>&1)"
status=$?
[ $status -ne 0 ] && ok "a non-Linux system is refused" || no "Darwin was accepted"

# --- glibc ----------------------------------------------------------------
glibc_at_least "2.35" "2.31" && ok "glibc 2.35 satisfies 2.31" || no "2.35 rejected"
glibc_at_least "2.31" "2.31" && ok "glibc 2.31 satisfies 2.31" || no "2.31 rejected"
glibc_at_least "2.28" "2.31" && no "2.28 wrongly accepted" || ok "glibc 2.28 is refused for 2.31"
glibc_at_least "3.0" "2.31" && ok "glibc 3.0 satisfies 2.31" || no "3.0 rejected"
glibc_at_least "2.9" "2.31" && no "2.9 wrongly accepted" || ok "glibc 2.9 is refused (not compared as a number)"

# --- https only -----------------------------------------------------------
( require_https "http://example.com/x.tar.gz" ) >/dev/null 2>&1
[ $? -ne 0 ] && ok "http is refused" || no "http was accepted"
( require_https "https://example.com/x.tar.gz" ) >/dev/null 2>&1
[ $? -eq 0 ] && ok "https is accepted" || no "https was refused"
( require_https "file:///tmp/x" ) >/dev/null 2>&1
[ $? -ne 0 ] && ok "file:// is refused" || no "file:// was accepted"

# --- checksum -------------------------------------------------------------
printf 'artifact bytes' >"$tmp/zenvi-1.0.0-linux-x86_64.tar.gz"
sha="$(sha256sum "$tmp/zenvi-1.0.0-linux-x86_64.tar.gz" | awk '{print $1}')"
printf '%s  zenvi-1.0.0-linux-x86_64.tar.gz\n' "$sha" >"$tmp/SHA256SUMS"
verify_sha256 "$tmp/zenvi-1.0.0-linux-x86_64.tar.gz" "$tmp/SHA256SUMS" >/dev/null 2>&1
[ $? -eq 0 ] && ok "a matching checksum passes" || no "a matching checksum failed"

printf 'tampered bytes' >"$tmp/zenvi-1.0.0-linux-x86_64.tar.gz"
out="$(verify_sha256 "$tmp/zenvi-1.0.0-linux-x86_64.tar.gz" "$tmp/SHA256SUMS" 2>&1)"
status=$?
[ $status -ne 0 ] && ok "a tampered file is refused" || no "a tampered file was accepted"
[ -f "$tmp/zenvi-1.0.0-linux-x86_64.tar.gz" ] && no "the tampered file was left on disk" || ok "the tampered file is deleted"
case "$out" in *"checksum mismatch"*) ok "the refusal says checksum mismatch" ;; *) no "refusal text was '$out'" ;; esac

printf 'other bytes' >"$tmp/zenvi-2.0.0-linux-x86_64.tar.gz"
out="$(verify_sha256 "$tmp/zenvi-2.0.0-linux-x86_64.tar.gz" "$tmp/SHA256SUMS" 2>&1)"
status=$?
[ $status -ne 0 ] && ok "a file with no published checksum is refused" || no "an unpublished file was accepted"
case "$out" in *"no checksum published"*) ok "the refusal says no checksum was published" ;; *) no "refusal text was '$out'" ;; esac

# --- install into a prefix ------------------------------------------------
mkdir -p "$tmp/pkg/zenvi-1.0.0"
printf '#!/bin/sh\necho zenvi stub\n' >"$tmp/pkg/zenvi-1.0.0/zenvi"
chmod +x "$tmp/pkg/zenvi-1.0.0/zenvi"
tar -czf "$tmp/build.tar.gz" -C "$tmp/pkg" zenvi-1.0.0
PREFIX="$tmp/opt" BIN_DIR="$tmp/bin" install_artifact "$tmp/build.tar.gz" "1.0.0" >/dev/null 2>&1
[ -x "$tmp/opt/1.0.0/zenvi" ] && ok "the binary lands in the prefix" || no "the binary is missing"
[ -L "$tmp/bin/zenvi" ] && ok "the command is linked into the bin directory" || no "the command link is missing"

# --- artifact naming ------------------------------------------------------
name="$(PATH="$tmp/fakebin:$PATH" FAKE_ARCH=aarch64 artifact_name 1.2.3)"
[ "$name" = "zenvi-1.2.3-linux-aarch64.tar.gz" ] && ok "artifact name follows the detection" || no "artifact name was '$name'"

# --- dry run --------------------------------------------------------------
out="$(ZENVI_SOURCE_ONLY=0 "$HERE/install.sh" --dry-run 2>&1)"
case "$out" in *"dry run: would install"*) ok "--dry-run prints the plan and stops" ;; *) no "dry run output was '$out'" ;; esac
case "$out" in *"glibc"*) ok "the dry run shows the glibc it found" ;; *) no "dry run did not mention glibc" ;; esac

printf '\n%d passed, %d failed\n' "$pass" "$fail"
[ "$fail" -eq 0 ]
