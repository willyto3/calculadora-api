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
# Android 16 (API 36) con la vuelta atrás predictiva ya no envía KEYCODE_BACK, y el
# WebView de dx maneja Atrás solo con onKeyDown: sin esto, Atrás cerraría la app en vez de
# volver al inicio. Se pide el comportamiento anterior en <application>.
if ! grep -q 'enableOnBackInvokedCallback' "$manifest"; then
  sed -i '0,/<application/s#<application#<application android:enableOnBackInvokedCallback="false"#' "$manifest"
fi
grep -q 'android:enableOnBackInvokedCallback="false"' "$manifest"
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
# Firma fija para los APK de prueba: Android solo instala una versión encima de otra si
# las dos llevan la misma firma. Con los secretos de la llave de subida se usa esa llave;
# sin ellos, una llave de prueba que CI crea una vez y guarda en caché (ver ci.yml).
ks=""
if [ -n "${ANDROID_KEYSTORE_BASE64:-}" ]; then
  ks="${RUNNER_TEMP:-/tmp}/upload-apk.jks"
  printf '%s' "$ANDROID_KEYSTORE_BASE64" | base64 -d > "$ks"
  echo "APK firmado con la llave de subida"
elif [ -f "$HOME/.calc-debug/debug.jks" ]; then
  ks="$HOME/.calc-debug/debug.jks"
  ANDROID_KEYSTORE_PASSWORD=$(cat "$HOME/.calc-debug/pw")
  ANDROID_KEY_PASSWORD="$ANDROID_KEYSTORE_PASSWORD"
  ANDROID_KEY_ALIAS="prueba"
  export ANDROID_KEYSTORE_PASSWORD ANDROID_KEY_PASSWORD ANDROID_KEY_ALIAS
  echo "APK firmado con la llave de prueba guardada en caché"
else
  echo "APK firmado con la llave de depuración de esta corrida (cambia en cada compilación)"
fi
if [ -n "$ks" ]; then
  python3 - "$gradle_file" "$ks" <<'PY'
import sys
p, ks = sys.argv[1], sys.argv[2]
s = open(p).read()
signing = f'''    signingConfigs {{
        create("apk") {{
            storeFile = file("{ks}")
            storePassword = System.getenv("ANDROID_KEYSTORE_PASSWORD")
            keyAlias = System.getenv("ANDROID_KEY_ALIAS")
            keyPassword = System.getenv("ANDROID_KEY_PASSWORD")
        }}
    }}
    buildTypes {{
        getByName("debug") {{
            signingConfig = signingConfigs.getByName("apk")
        }}'''
assert s.count("    buildTypes {") == 1, "no encontré buildTypes"
s = s.replace("    buildTypes {", signing, 1)
open(p, "w").write(s)
PY
fi
(cd "$gradle_root" && ./gradlew --no-daemon -q assembleDebug)
rm -f "$out"/*.apk
cp "$gradle_root"/app/build/outputs/apk/debug/*.apk "$out"/
ls -la "$out"
