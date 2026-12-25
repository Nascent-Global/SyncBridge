#!/bin/sh
# Builds the engine for Android and writes the Kotlin half of the bridge, both into the Android
# app. Run it again whenever something in rust/crates/core or rust/crates/mobile changed.
#
# Needs: rustup target add aarch64-linux-android x86_64-linux-android, and cargo-ndk.
set -eu

cd "$(dirname "$0")/../.."
app="${APP:-../android/app/src/main}"
# Android Studio puts the SDK in a different place on macOS, Linux and Windows.
sdk="${ANDROID_HOME:-${ANDROID_SDK_ROOT:-}}"
for folder in "$HOME/Library/Android/sdk" "$HOME/Android/Sdk" "${LOCALAPPDATA:-}/Android/Sdk"; do
  if [ -z "$sdk" ] && [ -d "$folder" ]; then sdk="$folder"; fi
done
# The newest NDK that's installed.
export ANDROID_NDK_HOME="${ANDROID_NDK_HOME:-$(find "$sdk/ndk" -mindepth 1 -maxdepth 1 | sort | tail -1)}"

# Phones are arm64. x86_64 is for emulators on Intel computers.
cargo ndk -t arm64-v8a -t x86_64 --platform 31 -o "$app/jniLibs" \
  build --release -p syncbridge-mobile

cargo run --quiet -p syncbridge-mobile --features bindgen --bin uniffi-bindgen -- \
  generate --library target/aarch64-linux-android/release/libsyncbridge.so \
  --language kotlin --no-format --out-dir "$app/java"

echo "The engine is in $app/jniLibs, and its Kotlin half in $app/java/com/nascent/syncbridge/engine"
