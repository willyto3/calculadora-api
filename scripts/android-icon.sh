#!/usr/bin/env bash
# Pone el ícono del logo en el APK que generó dx y lo vuelve a armar.
# dx 0.7 no permite configurar el ícono de Android, así que se copian los
# recursos de app/android/res sobre el proyecto Gradle generado.
# Uso: scripts/android-icon.sh <carpeta de salida del APK>
set -euo pipefail
out="$1"
gradle_root=$(dirname "$(find target/dx -path '*/android/app/gradlew' | head -n 1)")
test -n "$gradle_root" && test -d "$gradle_root/app/src/main/res"
cp -r app/android/res/. "$gradle_root/app/src/main/res/"
(cd "$gradle_root" && ./gradlew --no-daemon -q assembleDebug)
rm -f "$out"/*.apk
cp "$gradle_root"/app/build/outputs/apk/debug/*.apk "$out"/
ls -la "$out"
