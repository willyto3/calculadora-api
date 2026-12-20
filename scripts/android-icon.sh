#!/usr/bin/env bash
# Pone el ícono del logo y el tema DayNight en el APK que generó dx, amplía
# configChanges de la actividad y lo vuelve a armar.
# dx 0.7 no permite configurar el ícono de Android, así que se copian los
# recursos de app/android/res sobre el proyecto Gradle generado.
# Uso: scripts/android-icon.sh <carpeta de salida del APK>
set -euo pipefail
out="$1"
gradle_root=$(dirname "$(find target/dx -path '*/android/app/gradlew' | head -n 1)")
test -n "$gradle_root" && test -d "$gradle_root/app/src/main/res"
cp -r app/android/res/. "$gradle_root/app/src/main/res/"
# La actividad no debe reiniciarse cuando cambia el modo oscuro, el idioma o el tamaño
# de letra del equipo: al recrearse, el WebView de Dioxus se cae (mutex destruido).
# dx solo declara orientación y tamaño de pantalla, así que se amplía configChanges.
manifest="$gradle_root/app/src/main/AndroidManifest.xml"
sed -i 's#android:configChanges="[^"]*"#android:configChanges="orientation|screenLayout|screenSize|smallestScreenSize|keyboardHidden|keyboard|navigation|uiMode|locale|layoutDirection|fontScale|density"#' "$manifest"
grep -q 'uiMode|locale' "$manifest"
# Versión visible en Ajustes > Apps: versionName sale de Cargo.toml y versionCode
# sube con cada corrida de CI (dx deja 1 fijo), para que Android instale encima.
app_version=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -n 1)
code="${VERSION_CODE:-$((100 + ${GITHUB_RUN_NUMBER:-0}))}"
gradle_file="$gradle_root/app/build.gradle.kts"
python3 - "$gradle_file" "$code" "$app_version" <<'PY'
import re, sys
p, code, name = sys.argv[1], sys.argv[2], sys.argv[3]
s = open(p).read()
s, n = re.subn(r'versionCode = \d+', f'versionCode = {code}', s)
assert n == 1, "no encontré versionCode"
s, m = re.subn(r'versionName = "[^"]*"', f'versionName = "{name}"', s)
if m == 0:
    s, m = re.subn(r'(versionCode = \d+)', rf'\1\n        versionName = "{name}"', s)
assert m == 1, "no pude poner versionName"
open(p, "w").write(s)
PY
echo "Versión $app_version (código $code)"
(cd "$gradle_root" && ./gradlew --no-daemon -q assembleDebug)
rm -f "$out"/*.apk
cp "$gradle_root"/app/build/outputs/apk/debug/*.apk "$out"/
ls -la "$out"
