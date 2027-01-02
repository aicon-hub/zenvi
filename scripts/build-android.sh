#!/usr/bin/env bash
# Builds the Android APK without Gradle: the Rust library with cargo-ndk, then
# aapt2, zipalign and apksigner.
#
# Needs: ANDROID_SDK (build-tools and a platform), NDK_HOME, cargo-ndk.
set -euo pipefail
cd "$(dirname "$0")/.."
export PATH="$HOME/.cargo/bin:$PATH"

SDK="${ANDROID_SDK:-/tmp/sdk}"
BT="$SDK/build-tools/35.0.0"
AJ="$SDK/platforms/android-35/android.jar"
ABI="${ABI:-arm64-v8a}"
OUT="build/android"
# One version number, taken from the crate unless it is given explicitly. A
# build that forgets the variable used to ship 0.1.0 while the check on the
# manifest passed.
CRATE_VERSION=$(grep -m1 '^version' Cargo.toml | cut -d'"' -f2)
VERSION="${VERSION:-$CRATE_VERSION}"
VERSION_CODE="${VERSION_CODE:-1}"
KEYSTORE="${ZENVI_KEYSTORE:-/workspace/zenvi-secrets/zenvi.jks}"
KEYPASS_FILE="${ZENVI_KEYPASS_FILE:-/workspace/zenvi-secrets/zenvi.pass}"

[ -x "$BT/aapt2" ] || { echo "aapt2 not found under $BT" >&2; exit 1; }
[ -f "$AJ" ] || { echo "android.jar not found at $AJ" >&2; exit 1; }
[ -n "${NDK_HOME:-}" ] || { echo "NDK_HOME is not set" >&2; exit 1; }

mkdir -p "$OUT"
echo "building the Rust library for $ABI"
# 16 KB page alignment: required by Android 15 on some devices and by Android 16
# for new apps, and harmless where it is not needed.
export RUSTFLAGS="${RUSTFLAGS:-} -C link-arg=-Wl,-z,max-page-size=16384"
# --lib only: Android loads the shared library. The desktop binary would also
# link the native libraries, and on a phone there is nothing for it to do.
cargo ndk -t "$ABI" -o "$OUT/libs" build --release -p zenvi-app --lib

echo "linking resources"
"$BT/aapt2" compile --dir platforms/android/res -o "$OUT/res.zip"
# aapt2 keeps the manifest's own versionCode whatever is passed here, so a build
# that asked for the next number shipped the previous build's code and Android
# treated the two as the same version. The manifest is copied with the code
# written in, and the check below reads it back out of the APK.
sed "s/android:versionCode=\"[0-9]*\"/android:versionCode=\"$VERSION_CODE\"/" \
    platforms/android/AndroidManifest.xml > "$OUT/AndroidManifest.xml"
"$BT/aapt2" link -o "$OUT/base.apk" -I "$AJ" \
    --manifest "$OUT/AndroidManifest.xml" \
    --min-sdk-version 26 --target-sdk-version 35 \
    --version-code "$VERSION_CODE" --version-name "$VERSION" \
    "$OUT/res.zip"

echo "adding the native library"
# Android only looks in lib/<abi>/, so the file is staged under that path.
rm -rf "$OUT/stage" && mkdir -p "$OUT/stage/lib/$ABI"
cp "$OUT/libs/$ABI/libzenvi_app.so" "$OUT/stage/lib/$ABI/"
# llama.cpp is C++, so the NDK's shared C++ runtime travels with the app when
# the linked engine is part of this build. Without it there is no C++ at all.
# The shared llama.cpp build brings its own libraries, including one CPU backend
# per ARM generation, and they all have to travel with the app.
if [ -n "${ZENVI_LLAMA_SHARED_DIR:-}" ]; then
    echo "packaging llama.cpp and its CPU backends from $ZENVI_LLAMA_SHARED_DIR"
    cp "$ZENVI_LLAMA_SHARED_DIR"/*.so "$OUT/stage/lib/$ABI/"
    # Symbols are of no use on a phone and they are most of the size: the engine
    # library alone is 55.9 MB unstripped and 5.5 MB stripped.
    STRIP="$NDK_HOME/toolchains/llvm/prebuilt/linux-x86_64/bin/llvm-strip"
    if [ -x "$STRIP" ]; then
        for so in "$OUT/stage/lib/$ABI"/*.so; do
            "$STRIP" --strip-unneeded "$so" || "$STRIP" "$so"
        done
        echo "stripped the packaged libraries"
        # A shipped library with a symbol table means the strip did not happen,
        # and that is how a 27 MB APK turns into a 112 MB one.
        READELF="$NDK_HOME/toolchains/llvm/prebuilt/linux-x86_64/bin/llvm-readelf"
        for so in "$OUT/stage/lib/$ABI"/*.so; do
            if "$READELF" -S "$so" | grep -q '\.symtab'; then
                echo "$(basename "$so") still has a symbol table; it was not stripped" >&2
                exit 1
            fi
        done
        echo "no shipped library carries a symbol table"
    else
        echo "llvm-strip not found; the APK will be much larger than it needs to be" >&2
    fi
fi
if [ -n "${ZENVI_LLAMA_BUILD_DIR:-}" ] || [ -n "${ZENVI_PROBE_CXX:-}" ] || [ -n "${ZENVI_LLAMA_SHARED_DIR:-}" ]; then
case "$ABI" in
    arm64-v8a) TRIPLE=aarch64-linux-android ;;
    armeabi-v7a) TRIPLE=arm-linux-androideabi ;;
    x86_64) TRIPLE=x86_64-linux-android ;;
    x86) TRIPLE=i686-linux-android ;;
    *) echo "unknown ABI $ABI" >&2; exit 1 ;;
esac
CXX_SO="$NDK_HOME/toolchains/llvm/prebuilt/linux-x86_64/sysroot/usr/lib/$TRIPLE/libc++_shared.so"
[ -f "$CXX_SO" ] || { echo "libc++_shared.so not found under $NDK_HOME" >&2; exit 1; }
cp "$CXX_SO" "$OUT/stage/lib/$ABI/"
else
    echo "no engine and no probe: this build has no C++ runtime to ship"
fi
( cd "$OUT" && rm -f unsigned.apk && cp base.apk unsigned.apk )
# Stored, not deflated: with extractNativeLibs off the loader maps the library
# straight out of the APK, which only works for uncompressed entries.
( cd "$OUT/stage" && zip -0 -q -r ../unsigned.apk lib )

echo "aligning and signing"
# -P 16 aligns the shared libraries to 16 KB, which Android 15 on a 16 KB page
# device requires and every other device accepts.
"$BT/zipalign" -f -P 16 4 "$OUT/unsigned.apk" "$OUT/aligned.apk"
"$BT/zipalign" -c -P 16 4 "$OUT/aligned.apk" >/dev/null || { echo "native libraries are not 16 KB aligned" >&2; exit 1; }
if [ ! -f "$KEYSTORE" ]; then
    echo "no keystore at $KEYSTORE; create one first" >&2
    exit 1
fi
"$BT/apksigner" sign --ks "$KEYSTORE" --ks-pass "file:$KEYPASS_FILE" \
    --out "$OUT/Zenvi-$VERSION.apk" "$OUT/aligned.apk"
"$BT/apksigner" verify --print-certs "$OUT/Zenvi-$VERSION.apk" | head -3

# An upgrade installs over an older build only when the package name and the
# signing key are unchanged. A silent change here costs the person their
# settings and their downloaded model, so it fails the build instead.
echo "checking that this build installs over the last one"
./scripts/apk-identity.sh "$OUT/Zenvi-$VERSION.apk"

# aapt2's --version-name does not override a manifest that declares one, so the
# manifest is the source of truth and this checks the artifact against the crate.
echo "CPU instructions in the packaged library"
./scripts/cpu-features.sh "$OUT/Zenvi-$VERSION.apk" || true

echo "checking the version inside the built APK"
# The dump goes to a file first: piping it straight into grep makes aapt2 die of
# SIGPIPE when grep stops reading, which looks like a build failure for no reason.
"$BT/aapt2" dump badging "$OUT/Zenvi-$VERSION.apk" > "$OUT/badging.txt"
APK_VERSION=$(sed -n "s/.*versionName='\([^']*\)'.*/\1/p" "$OUT/badging.txt" | head -1)
if [ "$APK_VERSION" != "$CRATE_VERSION" ]; then
    echo "the APK says $APK_VERSION but the crate says $CRATE_VERSION; the version was overridden" >&2
    exit 1
fi
APK_CODE=$(sed -n "s/.*versionCode='\([^']*\)'.*/\1/p" "$OUT/badging.txt" | head -1)
if [ "$APK_CODE" != "$VERSION_CODE" ]; then
    echo "the APK carries versionCode $APK_CODE but the build asked for $VERSION_CODE" >&2
    exit 1
fi
ls -l "$OUT/Zenvi-$VERSION.apk"
