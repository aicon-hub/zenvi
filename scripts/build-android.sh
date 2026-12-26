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
VERSION="${VERSION:-0.1.0}"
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
"$BT/aapt2" link -o "$OUT/base.apk" -I "$AJ" \
    --manifest platforms/android/AndroidManifest.xml \
    --min-sdk-version 26 --target-sdk-version 35 \
    --version-code 1 --version-name "$VERSION" \
    "$OUT/res.zip"

echo "adding the native library"
# Android only looks in lib/<abi>/, so the file is staged under that path.
rm -rf "$OUT/stage" && mkdir -p "$OUT/stage/lib/$ABI"
cp "$OUT/libs/$ABI/libzenvi_app.so" "$OUT/stage/lib/$ABI/"
# llama.cpp is C++, so the NDK's shared C++ runtime travels with the app.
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
( cd "$OUT" && rm -f unsigned.apk && cp base.apk unsigned.apk )
( cd "$OUT/stage" && zip -q -r ../unsigned.apk lib )

echo "aligning and signing"
"$BT/zipalign" -f 4 "$OUT/unsigned.apk" "$OUT/aligned.apk"
if [ ! -f "$KEYSTORE" ]; then
    echo "no keystore at $KEYSTORE; create one first" >&2
    exit 1
fi
"$BT/apksigner" sign --ks "$KEYSTORE" --ks-pass "file:$KEYPASS_FILE" \
    --out "$OUT/Zenvi-$VERSION.apk" "$OUT/aligned.apk"
"$BT/apksigner" verify --print-certs "$OUT/Zenvi-$VERSION.apk" | head -3
ls -l "$OUT/Zenvi-$VERSION.apk"
