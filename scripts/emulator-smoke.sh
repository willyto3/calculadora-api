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
# Video de la apertura (8 s) para revisar la transición de la pantalla de inicio a la app.
adb shell screenrecord --time-limit 8 /sdcard/apertura.mp4 & rec=$!
sleep 1
adb shell monkey -p "$pkg" -c android.intent.category.LAUNCHER 1 > /dev/null
sleep 1;  adb exec-out screencap -p > "$out/1-carga.png"
sleep 1;  adb exec-out screencap -p > "$out/1b-carga.png"
sleep 11; adb exec-out screencap -p > "$out/2-inicio.png"
wait "$rec" 2>/dev/null; sleep 1
adb pull /sdcard/apertura.mp4 "$out/apertura.mp4" > /dev/null 2>&1 || true
# Cuadros cada 0,25 s de los primeros 4 s, en dos filas, para verla sin reproducir el video.
if command -v ffmpeg > /dev/null && [ -f "$out/apertura.mp4" ]; then
  ffmpeg -loglevel error -y -i "$out/apertura.mp4" -t 4 -vf "fps=4,scale=216:-1,tile=8x2" -frames:v 1 "$out/apertura-cuadros.png" || true
fi
# La app abre en el inicio: una tarjeta por calculadora, en dos columnas. uiautomator no ve
# el contenido de la WebView, así que se toca por coordenadas (Pixel 2, 1080 × 1920; centro
# de cada tarjeta, que mide unos 400 × 400 px).
card_api="278 564"; card_vcf="803 564"; card_linea="278 1011"; card_conv="803 1011"
home_btn="137 302"  # botón Inicio de la barra de arriba, dentro de una calculadora
adb shell input tap $card_api; sleep 3
adb exec-out screencap -p > "$out/2-calculadora.png"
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
# Ícono de ayuda (arriba a la derecha): abre la pantalla de ayuda, y Atrás la cierra.
# uiautomator no ve el contenido de la WebView, así que se toca por coordenadas
# (centro del botón de 48 dp en un Pixel 2 de 1080 × 1920).
adb shell am force-stop "$pkg"
adb shell monkey -p "$pkg" -c android.intent.category.LAUNCHER 1 > /dev/null
sleep 12
adb shell input tap 987 126; sleep 3
adb exec-out screencap -p > "$out/7-ayuda.png"
adb shell input swipe 540 1600 540 300 600; sleep 1
adb shell input swipe 540 1600 540 300 600; sleep 2
adb exec-out screencap -p > "$out/7c-autor.png"
adb shell input keyevent KEYCODE_BACK; sleep 3
adb exec-out screencap -p > "$out/7b-atras.png"
if adb shell pidof "$pkg" > /dev/null; then echo "Atrás cerró la ayuda y la app sigue abierta" >> "$out/notas.txt"
else echo "Atrás cerró la app" >> "$out/notas.txt"; fi
# Tarjeta VCF del inicio, un campo con el teclado abierto, y Atrás (cierra el teclado y
# luego vuelve al inicio sin cerrar la app).
adb shell input tap $card_vcf; sleep 3
adb exec-out screencap -p > "$out/9-vcf.png"
# Campo «Valor» de la densidad base (Pixel 2, 1080 × 1920).
adb shell input tap 540 1095; sleep 3
adb exec-out screencap -p > "$out/9b-teclado.png"
adb shell input keyevent KEYCODE_BACK; sleep 2
adb exec-out screencap -p > "$out/9c-sin-teclado.png"
adb shell input keyevent KEYCODE_BACK; sleep 3
adb exec-out screencap -p > "$out/9d-atras.png"
if adb shell pidof "$pkg" > /dev/null; then echo "Atrás desde VCF volvió y la app sigue abierta" >> "$out/notas.txt"
else echo "Atrás desde VCF cerró la app" >> "$out/notas.txt"; fi
# Densidad en línea y el botón Inicio de la barra de arriba.
adb shell input tap $card_linea; sleep 3
adb exec-out screencap -p > "$out/10-linea.png"
adb shell input tap $home_btn; sleep 3
adb exec-out screencap -p > "$out/10b-inicio.png"
if adb shell pidof "$pkg" > /dev/null; then echo "Inicio desde Densidad en línea volvió y la app sigue abierta" >> "$out/notas.txt"
else echo "Inicio desde Densidad en línea cerró la app" >> "$out/notas.txt"; fi
# Conversiones (la cuarta tarjeta) y Atrás.
adb shell input tap $card_conv; sleep 3
adb exec-out screencap -p > "$out/11-conversiones.png"
adb shell input keyevent KEYCODE_BACK; sleep 3
adb exec-out screencap -p > "$out/11b-atras.png"
if adb shell pidof "$pkg" > /dev/null; then echo "Atrás desde Conversiones volvió y la app sigue abierta" >> "$out/notas.txt"
else echo "Atrás desde Conversiones cerró la app" >> "$out/notas.txt"; fi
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
