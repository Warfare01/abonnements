#!/usr/bin/env bash
# Construit l'APK Android : bibliothèque Rust puis empaquetage Gradle.
# Sortie : android/app/build/outputs/apk/release/app-release.apk
set -euo pipefail

RACINE="$(cd "$(dirname "$0")/.." && pwd)"
SDK="${ANDROID_HOME:-$LOCALAPPDATA/Android/Sdk}"
export ANDROID_HOME="$SDK"
export ANDROID_SDK_ROOT="$SDK"
export ANDROID_NDK_HOME="${ANDROID_NDK_HOME:-$(ls -d "$SDK"/ndk/* | tail -1)}"
GRADLE="${GRADLE_HOME:-$HOME/gradle/gradle-8.7}/bin/gradle"
export PATH="$HOME/.cargo/bin:$PATH"

cd "$RACINE"
echo "1/3 Compilation Rust (arm64-v8a, armeabi-v7a)…"
cargo ndk -t arm64-v8a -t armeabi-v7a -o android/app/src/main/jniLibs build --release --lib

echo "2/3 Empaquetage Android…"
cd android
"$GRADLE" --no-daemon assembleRelease

echo "3/3 Terminé :"
ls -lh app/build/outputs/apk/release/app-release.apk
