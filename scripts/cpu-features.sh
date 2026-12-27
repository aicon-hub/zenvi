#!/usr/bin/env bash
# Reports which CPU instructions a packaged native library actually contains.
#
# This exists because the engine's speed depends on them and the build silently
# produced a generic library once: the host build had every SIMD path off and the
# arm64 build had no dot-product instructions, and nothing said so. The counts are
# informational: an empty result is a fact about the build, not a failure.
set -euo pipefail
APK="${1:?usage: cpu-features.sh <apk>}"
NDK="${NDK_HOME:-/tmp/ndk/android-ndk-r27c}"
OBJDUMP="$NDK/toolchains/llvm/prebuilt/linux-x86_64/bin/llvm-objdump"
[ -x "$OBJDUMP" ] || { echo "llvm-objdump not found under $NDK" >&2; exit 1; }

tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
unzip -o -q "$APK" 'lib/*' -d "$tmp"

for so in "$tmp"/lib/*/*.so; do
    [ -f "$so" ] || continue
    name=$(basename "$so")
    arch=$(basename "$(dirname "$so")")
    dotprod=$("$OBJDUMP" -d "$so" 2>/dev/null | grep -cE '\bsdot\b|\budot\b' || true)
    i8mm=$("$OBJDUMP" -d "$so" 2>/dev/null | grep -cE '\bsmmla\b|\bummla\b' || true)
    # Vector registers only: "fmla v0.4s, ..." is NEON, "fmla x0, ..." is scalar.
    neon=$("$OBJDUMP" -d "$so" 2>/dev/null | grep -cE '\b(fmla|mla)\s+v[0-9]' || true)
    echo "$arch/$name: dot-product $dotprod, int8 matrix $i8mm, neon multiply-add $neon"
done
