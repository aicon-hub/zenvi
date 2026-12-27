#!/usr/bin/env bash
# Builds the interface test APK: plain Android views, the Rust core over JNI.
# No Gradle, no AndroidX, nothing from Google beyond the OS itself.
#
# Needs ANDROID_NDK_HOME, ANDROID_SDK, JDK 17 and cargo-ndk, the same tools the
# main Android build uses.
set -euo pipefail
cd "$(dirname "$0")"
export PATH="$HOME/.cargo/bin:$PATH"

SDK="${ANDROID_SDK:-/tmp/sdk}"
NDK="${ANDROID_NDK_HOME:-${NDK_HOME:-/tmp/ndk/android-ndk-r27c}}"
export ANDROID_NDK_HOME="$NDK"
BT="$SDK/build-tools/35.0.0"
AJ="$SDK/platforms/android-35/android.jar"
JAVAC="${JAVA_HOME:-/tmp/jdk17}/bin/javac"
ABI=arm64-v8a
OUT=build
VERSION=0.1.1
VERSION_CODE=2
KEYSTORE="${ZENVI_KEYSTORE:-/workspace/zenvi-secrets/zenvi.jks}"
KEYPASS="${ZENVI_KEYPASS_FILE:-/workspace/zenvi-secrets/zenvi.pass}"

[ -f "$AJ" ] || { echo "android.jar not found at $AJ" >&2; exit 1; }
[ -x "$JAVAC" ] || { echo "javac not found at $JAVAC" >&2; exit 1; }

rm -rf "$OUT" && mkdir -p "$OUT/classes" "$OUT/dex" "$OUT/stage/lib/$ABI"

echo "building the Rust core for $ABI"
( cd rust && cargo ndk -t "$ABI" build --release )
CC_BIN="$NDK/toolchains/llvm/prebuilt/linux-x86_64/bin/aarch64-linux-android26-clang"
[ -x "$CC_BIN" ] || { echo "NDK clang not found at $CC_BIN" >&2; exit 1; }
echo "linking the JNI entry points with the core"
"$CC_BIN" -shared -fPIC -O2 -o "$OUT/stage/lib/$ABI/libzenvi_views.so" \
    rust/jni/zenvi_jni.c rust/target/aarch64-linux-android/release/libzenvi_views.a \
    -I "$NDK/toolchains/llvm/prebuilt/linux-x86_64/sysroot/usr/include" -lm -ldl
"$NDK/toolchains/llvm/prebuilt/linux-x86_64/bin/llvm-strip" --strip-unneeded "$OUT/stage/lib/$ABI/libzenvi_views.so"

echo "compiling the activity"
"$JAVAC" -encoding UTF-8 -classpath "$AJ" -source 8 -target 8 -Xlint:-options -d "$OUT/classes" \
    src/app/zenvi/views/MainActivity.java

echo "dexing"
"$BT/d8" --lib "$AJ" --min-api 26 --output "$OUT/dex" $(find "$OUT/classes" -name '*.class')

echo "linking resources and the manifest"
"$BT/aapt2" link -o "$OUT/base.apk" -I "$AJ" \
    --manifest AndroidManifest.xml \
    --min-sdk-version 26 --target-sdk-version 35 \
    --version-code "$VERSION_CODE" --version-name "$VERSION"

echo "packaging"
( cd "$OUT/dex" && zip -q ../base.apk classes.dex )
( cd "$OUT/stage" && zip -0 -q -r ../base.apk lib )
"$BT/zipalign" -f -P 16 4 "$OUT/base.apk" "$OUT/aligned.apk"
"$BT/zipalign" -c -P 16 4 "$OUT/aligned.apk" >/dev/null
"$BT/apksigner" sign --ks "$KEYSTORE" --ks-pass "file:$KEYPASS" \
    --out "$OUT/Zenvi-views-test-$VERSION.apk" "$OUT/aligned.apk"
"$BT/apksigner" verify --print-certs "$OUT/Zenvi-views-test-$VERSION.apk" | head -2
"$BT/aapt2" dump badging "$OUT/Zenvi-views-test-$VERSION.apk" | head -1
ls -l "$OUT/Zenvi-views-test-$VERSION.apk"
