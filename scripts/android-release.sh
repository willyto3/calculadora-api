#!/usr/bin/env bash
# Arma el paquete para Google Play (AAB) firmado con la llave de subida.
# Parte del proyecto Gradle que generó `dx bundle` (y que ya tiene el ícono
# del logo, ver scripts/android-icon.sh) y le cambia tres cosas:
#   - versionCode: dx lo deja fijo en 1 y Play pide uno mayor en cada subida;
#     se toma de VERSION_CODE.
#   - firma de release: se lee de variables de entorno, sin escribir
#     contraseñas en archivos (ANDROID_KEYSTORE_PATH, ANDROID_KEYSTORE_PASSWORD,
#     ANDROID_KEY_ALIAS, ANDROID_KEY_PASSWORD).
#   - sin minificar: dx no trae reglas de ProGuard para las clases de wry que
#     se llaman desde Rust, y R8 las podría borrar.
# Uso: scripts/android-release.sh <carpeta de salida>
set -euo pipefail
out="$1"
: "${VERSION_CODE:?falta VERSION_CODE}"
: "${ANDROID_KEYSTORE_PATH:?falta ANDROID_KEYSTORE_PATH}"
gradle_root=$(dirname "$(find target/dx -path '*/android/app/gradlew' | head -n 1)")
gradle_file="$gradle_root/app/build.gradle.kts"
test -f "$gradle_file"
python3 - "$gradle_file" <<'PY'
import re, sys
p = sys.argv[1]
s = open(p).read()
s, n = re.subn(r'versionCode = \d+', 'versionCode = System.getenv("VERSION_CODE").toInt()', s)
assert n == 1, "no encontré versionCode"
signing = '''    signingConfigs {
        create("upload") {
            storeFile = file(System.getenv("ANDROID_KEYSTORE_PATH"))
            storePassword = System.getenv("ANDROID_KEYSTORE_PASSWORD")
            keyAlias = System.getenv("ANDROID_KEY_ALIAS")
            keyPassword = System.getenv("ANDROID_KEY_PASSWORD")
        }
    }
    buildTypes {'''
assert s.count('    buildTypes {') == 1
s = s.replace('    buildTypes {', signing, 1)
s, n = re.subn(r'(getByName\("release"\) \{\s*)isMinifyEnabled = true',
               r'\1isMinifyEnabled = false\n            signingConfig = signingConfigs.getByName("upload")', s)
assert n == 1, "no encontré el bloque release"
open(p, 'w').write(s)
PY
(cd "$gradle_root" && ./gradlew --no-daemon -q bundleRelease)
mkdir -p "$out"
cp "$gradle_root"/app/build/outputs/bundle/release/*.aab "$out/calculadora-api.aab"
ls -la "$out"
