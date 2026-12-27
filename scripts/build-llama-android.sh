#!/usr/bin/env bash
# Builds llama.cpp for Android arm64 with several CPU variants, so the app can
# pick the best one on the phone it is running on instead of shipping the oldest
# baseline to every device.
#
# Needs the NDK and a llama.cpp source tree. Writes into the build directory
# given, and prints what it produced.
set -euo pipefail
SRC="${LLAMA_SRC:-/tmp/llama.cpp}"
BUILD="${1:-/tmp/llama.cpp/build-android-variants}"
NDK="${NDK_HOME:-/tmp/ndk/android-ndk-r27c}"
API="${ANDROID_API:-26}"

[ -d "$SRC" ] || { echo "no llama.cpp source at $SRC" >&2; exit 1; }
TOOLCHAIN_FILE="$NDK/build/cmake/android.toolchain.cmake"
[ -f "$TOOLCHAIN_FILE" ] || { echo "no Android toolchain file under $NDK" >&2; exit 1; }

cmake -S "$SRC" -B "$BUILD" \
    -DCMAKE_TOOLCHAIN_FILE="$TOOLCHAIN_FILE" \
    -DANDROID_ABI=arm64-v8a \
    -DANDROID_PLATFORM="android-$API" \
    -DCMAKE_BUILD_TYPE=Release \
    -DBUILD_SHARED_LIBS=ON \
    -DLLAMA_BUILD_TESTS=OFF \
    -DLLAMA_BUILD_EXAMPLES=OFF \
    -DLLAMA_CURL=OFF \
    -DGGML_OPENMP=OFF \
    -DGGML_NATIVE=OFF \
    -DGGML_BACKEND_DL=ON \
    -DGGML_CPU_ALL_VARIANTS=ON

cmake --build "$BUILD" -j"${JOBS:-1}"

echo
echo "produced:"
find "$BUILD" -name '*.so' -printf '%p\n' | sort
