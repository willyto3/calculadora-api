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
# La plantilla de dx declara el modo depurable en el manifiesto, y ese valor manda sobre el
# tipo de compilación: se quita para que decida build.gradle (isDebuggable = false, abajo).
sed -i 's# android:debuggable="[^"]*"##g' "$manifest"
if grep -q 'android:debuggable' "$manifest"; then echo "no pude quitar debuggable del manifiesto"; exit 1; fi
# «Compartir»: la imagen del cálculo se entrega a otras apps con un FileProvider propio
# (<paquete>.compartir), que solo da acceso de lectura a cacheDir/compartir y solo a la app
# elegida en el menú de compartir. No pide permisos nuevos.
if ! grep -q 'androidx.core.content.FileProvider' "$manifest"; then
  sed -i 's#</application>#    <provider android:name="androidx.core.content.FileProvider" android:authorities="${applicationId}.compartir" android:exported="false" android:grantUriPermissions="true">\n            <meta-data android:name="android.support.FILE_PROVIDER_PATHS" android:resource="@xml/compartir_rutas" />\n        </provider>\n    </application>#' "$manifest"
fi
grep -q 'android:authorities="${applicationId}.compartir"' "$manifest"
test -f "$gradle_root/app/src/main/res/xml/compartir_rutas.xml"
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
# FileProvider viene en androidx.core; si la plantilla de dx no lo trae, se agrega.
if ! grep -qE 'androidx\.(core|appcompat)' "$gradle_file"; then
  python3 - "$gradle_file" <<'PY'
import sys
p = sys.argv[1]
s = open(p).read()
assert s.count("dependencies {") == 1, "no encontré dependencies"
s = s.replace("dependencies {", 'dependencies {\n    implementation("androidx.core:core:1.13.1")', 1)
open(p, "w").write(s)
PY
  echo "Agregada androidx.core para el FileProvider"
fi

# Firma de los APK: con los secretos de la llave de subida se usa esa llave (la misma firma
# en todas las versiones, se instala una encima de otra). Sin ellos, una llave nueva de esta
# corrida, que no se guarda en ningún lado: ese APK no se instala encima del anterior.
if [ -n "${ANDROID_KEYSTORE_BASE64:-}" ]; then
  ks="${RUNNER_TEMP:-/tmp}/upload-apk.jks"
  printf '%s' "$ANDROID_KEYSTORE_BASE64" | base64 -d > "$ks"
  echo "APK firmado con la llave de subida"
else
  ks="${RUNNER_TEMP:-/tmp}/corrida-apk.jks"
  rm -f "$ks"
  ANDROID_KEYSTORE_PASSWORD=$(openssl rand -hex 16)
  if [ -n "${GITHUB_ACTIONS:-}" ]; then echo "::add-mask::$ANDROID_KEYSTORE_PASSWORD"; fi
  ANDROID_KEY_PASSWORD="$ANDROID_KEYSTORE_PASSWORD"
  ANDROID_KEY_ALIAS="prueba"
  export ANDROID_KEYSTORE_PASSWORD ANDROID_KEY_PASSWORD ANDROID_KEY_ALIAS
  keytool -genkeypair -keystore "$ks" -storepass "$ANDROID_KEYSTORE_PASSWORD" \
    -keypass "$ANDROID_KEY_PASSWORD" -alias prueba -keyalg RSA -keysize 2048 -validity 30 \
    -dname "CN=Prueba, O=Calculadora API" > /dev/null
  echo "APK firmado con una llave de esta corrida (no se instala encima de otro APK de prueba)"
fi
python3 - "$gradle_file" "$ks" <<'PY'
import re, sys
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
            isDebuggable = false
            isJniDebuggable = false
        }}'''
assert s.count("    buildTypes {") == 1, "no encontré buildTypes"
s = s.replace("    buildTypes {", signing, 1)
# Si la plantilla de dx declara el modo depurable más abajo, ese valor ganaría: se apaga.
s = re.sub(r'is(Jni)?Debuggable\s*=\s*true', lambda m: f'is{m.group(1) or ""}Debuggable = false', s)
open(p, "w").write(s)
PY
# La biblioteca nativa de Rust sale de dx con información de depuración (el perfil release no
# la quita porque el WASM la necesita); en el APK y el AAB va sin ella.
strip_bin="${ANDROID_NDK_HOME:-}/toolchains/llvm/prebuilt/linux-x86_64/bin/llvm-strip"
libs=$(find "$gradle_root/app/src/main/jniLibs" -name '*.so' 2>/dev/null || true)
test -n "$libs" || { echo "no encontré las bibliotecas nativas en jniLibs"; exit 1; }
test -x "$strip_bin" || { echo "falta llvm-strip del NDK"; exit 1; }
for so in $libs; do
  before=$(stat -c %s "$so"); "$strip_bin" --strip-debug "$so"; after=$(stat -c %s "$so")
  echo "$(basename "$so"): $before -> $after bytes"
done
(cd "$gradle_root" && ./gradlew --no-daemon -q assembleDebug)
rm -f "$out"/*.apk
cp "$gradle_root"/app/build/outputs/apk/debug/*.apk "$out"/
ls -la "$out"
# Comprobaciones del APK armado: sin modo depurable y biblioteca sin secciones de depuración.
apk=$(readlink -f "$(ls "$out"/*.apk | head -n 1)")
aapt2=$(ls -d "${ANDROID_HOME:-/usr/local/lib/android/sdk}"/build-tools/*/aapt2 | sort -V | tail -n 1)
if "$aapt2" dump xmltree --file AndroidManifest.xml "$apk" | grep -q 'debuggable.*=true'; then
  echo "el APK quedó depurable"; exit 1
fi
readelf_bin="$(dirname "$strip_bin")/llvm-readelf"
tmp=$(mktemp -d)
(cd "$tmp" && unzip -q -o "$apk" 'lib/*')
for so in $(find "$tmp/lib" -name '*.so'); do
  if "$readelf_bin" -S "$so" | grep -q '\.debug_'; then echo "$(basename "$so") aún tiene depuración"; exit 1; fi
done
rm -rf "$tmp"
echo "APK sin modo depurable y biblioteca sin información de depuración"
