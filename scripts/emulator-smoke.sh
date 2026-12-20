#!/usr/bin/env bash
# Prueba de humo en el emulador: instala el APK, abre la app, toma capturas
# (pantalla de carga y calculadora), guarda el log y revisa que no se cierre.
# Uso: scripts/emulator-smoke.sh <apk> <carpeta de resultados>
set -uo pipefail
apk="$1"; out="$2"; pkg="com.blackdogsolutions.calculadoraapi"
mkdir -p "$out"
adb wait-for-device
adb shell getprop ro.build.version.release > "$out/android-version.txt"
adb install -r "$apk" | tee "$out/install.txt"
adb shell dumpsys package "$pkg" | grep -E "versionName|versionCode" | tee "$out/version.txt"
# La app toma el idioma del teléfono: se prueba en español de Colombia.
adb shell cmd locale set-app-locales "$pkg" --locales es-CO || true
adb logcat -c
adb shell monkey -p "$pkg" -c android.intent.category.LAUNCHER 1 > /dev/null
sleep 1;  adb exec-out screencap -p > "$out/1-carga.png"
sleep 12; adb exec-out screencap -p > "$out/2-calculadora.png"
# Bajar hasta el resultado para una tercera captura
adb shell input swipe 540 1600 540 300 600; sleep 2
adb exec-out screencap -p > "$out/3-resultado.png"
adb shell input swipe 540 1600 540 300 600; sleep 2
adb exec-out screencap -p > "$out/4-vcf.png"
# Modo oscuro del equipo: la app debe seguirlo
adb shell cmd uimode night yes
adb shell am force-stop "$pkg"
adb shell monkey -p "$pkg" -c android.intent.category.LAUNCHER 1 > /dev/null
sleep 12; adb exec-out screencap -p > "$out/5-oscuro.png"
adb shell cmd uimode night no
# Letra del sistema al 130 %: ninguna etiqueta debe recortarse
adb shell settings put system font_scale 1.3
adb shell am force-stop "$pkg"
adb shell monkey -p "$pkg" -c android.intent.category.LAUNCHER 1 > /dev/null
sleep 12; adb exec-out screencap -p > "$out/6-letra-130.png"
adb shell settings put system font_scale 1.0
# Teléfono en horizontal: la app se reorganiza y no se cierra.
adb shell settings put system accelerometer_rotation 0
adb shell settings put system user_rotation 1; sleep 4
adb exec-out screencap -p > "$out/6b-horizontal.png"
adb shell settings put system user_rotation 0; sleep 2
# Botón Ayuda del encabezado: abre la sección con el selector de idioma.
adb shell am force-stop "$pkg"
adb shell monkey -p "$pkg" -c android.intent.category.LAUNCHER 1 > /dev/null
sleep 12
adb shell uiautomator dump /sdcard/ui-ayuda.xml > /dev/null 2>&1 && adb pull /sdcard/ui-ayuda.xml "$out/ui-ayuda.xml" > /dev/null 2>&1
if b=$(grep -o 'text="Ayuda"[^>]*bounds="\[[0-9]*,[0-9]*\]\[[0-9]*,[0-9]*\]"' "$out/ui-ayuda.xml" | head -1 | grep -o '\[[0-9,]*\]\[[0-9,]*\]'); then
  read -r x1 y1 x2 y2 <<< "$(echo "$b" | tr -c '0-9' ' ')"
  adb shell input tap $(( (x1 + x2) / 2 )) $(( (y1 + y2) / 2 )); sleep 3
  adb exec-out screencap -p > "$out/7-ayuda.png"
else echo "Botón Ayuda no visible para uiautomator (la WebView no expone su contenido)" >> "$out/notas.txt"; fi
# Teléfono en inglés: la app debe cambiar sola.
adb shell cmd locale set-app-locales "$pkg" --locales en-US || true
adb shell am force-stop "$pkg"
adb shell monkey -p "$pkg" -c android.intent.category.LAUNCHER 1 > /dev/null
sleep 12; adb exec-out screencap -p > "$out/8-ingles.png"
adb shell cmd locale set-app-locales "$pkg" --locales es-CO || true
adb shell am force-stop "$pkg"
adb shell monkey -p "$pkg" -c android.intent.category.LAUNCHER 1 > /dev/null
sleep 12
adb shell uiautomator dump /sdcard/ui.xml > /dev/null 2>&1 && adb pull /sdcard/ui.xml "$out/ui.xml" > /dev/null 2>&1
adb logcat -d > "$out/logcat.txt"
status=0
if adb shell pidof "$pkg" > /dev/null; then echo "La app sigue abierta" | tee "$out/resultado.txt"
else echo "La app se cerró" | tee "$out/resultado.txt"; status=1; fi
if grep -E "FATAL EXCEPTION|panicked at" "$out/logcat.txt" > "$out/errores.txt"; then status=1; fi
if grep -qE "32[.,]0" "$out/ui.xml" 2>/dev/null; then echo "Muestra 32,0 °API" | tee -a "$out/resultado.txt"; fi
exit $status
