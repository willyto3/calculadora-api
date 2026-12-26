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
# Toca un elemento por su texto (uiautomator sí ve el árbol de accesibilidad de la WebView);
# si no lo encuentra, usa las coordenadas de respaldo y lo anota.
tap_text() { # texto, "x y" de respaldo
  adb shell uiautomator dump /sdcard/ui-tap.xml > /dev/null 2>&1
  adb pull /sdcard/ui-tap.xml "$out/ui-tap.xml" > /dev/null 2>&1
  b=$(grep -o "text=\"$1\"[^>]*bounds=\"\[[0-9]*,[0-9]*\]\[[0-9]*,[0-9]*\]\"" "$out/ui-tap.xml" | head -n 1 | sed 's/.*bounds="//')
  if [ -n "$b" ]; then
    set -- "$1" $(echo "$b" | sed 's/\]\[/,/; s/[]["]//g' | tr ',' ' ')
    adb shell input tap $(( ($2 + $4) / 2 )) $(( ($3 + $5) / 2 ))
  else
    echo "No encontré «$1» por su texto: toqué por coordenadas" >> "$out/notas.txt"
    adb shell input tap $2
  fi
}
tap_text "Gravedad API" "$card_api"; sleep 3
adb exec-out screencap -p > "$out/2-calculadora.png"
# La calculadora abre con el ejemplo (33,2 °API a 77 °F): el resultado debe ser 32,0 °API.
adb shell uiautomator dump /sdcard/ui-api.xml > /dev/null 2>&1 && adb pull /sdcard/ui-api.xml "$out/ui-api.xml" > /dev/null 2>&1
if grep -qE 'text="32[.,]0' "$out/ui-api.xml" 2>/dev/null; then api_ok=1; else api_ok=0; fi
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
# Densidad en línea y Conversiones están como «Próximamente» en Android (form::ANDROID_ACTIVE):
# tocarlas no debe abrir nada, la app se queda en el inicio.
adb shell input tap $card_linea; sleep 3
adb exec-out screencap -p > "$out/10-linea-proximamente.png"
adb shell input tap $card_conv; sleep 3
adb exec-out screencap -p > "$out/11-conversiones-proximamente.png"
if adb shell pidof "$pkg" > /dev/null; then echo "Tocar las tarjetas «Próximamente» dejó la app abierta en el inicio" >> "$out/notas.txt"
else echo "Tocar una tarjeta «Próximamente» cerró la app" >> "$out/notas.txt"; fi
# «Compartir» en Gravedad API: abre el menú de compartir de Android con la imagen. El botón se
# busca en el árbol de accesibilidad de la WebView (uiautomator sí ve su texto).
share_tap() { # nombre de la captura
  # El botón queda al final de los resultados: se baja hasta 5 veces buscándolo.
  b=""; i=0
  while [ -z "$b" ] && [ $i -lt 6 ]; do
    adb shell uiautomator dump /sdcard/ui-compartir.xml > /dev/null 2>&1
    adb pull /sdcard/ui-compartir.xml "$out/ui-$1.xml" > /dev/null 2>&1
    b=$(grep -o 'text="Compartir"[^>]*bounds="\[[0-9]*,[0-9]*\]\[[0-9]*,[0-9]*\]"' "$out/ui-$1.xml" | head -n 1 | sed 's/.*bounds="//')
    if [ -z "$b" ]; then adb shell input swipe 540 1500 540 700 500; sleep 2; fi
    i=$((i + 1))
  done
  if [ -z "$b" ]; then echo "$1: no encontré el botón Compartir" >> "$out/notas.txt"; return; fi
  set -- "$1" $(echo "$b" | sed 's/\]\[/,/; s/[]["]//g' | tr ',' ' ')
  x=$(( ($2 + $4) / 2 )); y=$(( ($3 + $5) / 2 ))
  adb shell input tap "$x" "$y"; sleep 4
  adb exec-out screencap -p > "$out/$1.png"
  focus=$(adb shell dumpsys window | grep -E 'mCurrentFocus|mFocusedApp' | head -n 2 | tr '\n' ' ')
  if echo "$focus" | grep -qiE 'chooser|resolver|intentresolver'; then
    echo "$1: Compartir abrió el menú de compartir de Android" >> "$out/notas.txt"
  else
    echo "$1: Compartir no abrió el menú ($focus)" >> "$out/notas.txt"
  fi
  adb shell input keyevent KEYCODE_BACK; sleep 2
}
adb shell input tap $card_api; sleep 3
adb shell input swipe 540 1600 540 600 600; sleep 2
share_tap 12-compartir-api
adb shell input keyevent KEYCODE_BACK; sleep 2
adb shell input tap $card_vcf; sleep 3
adb shell input swipe 540 1600 540 300 600; sleep 1
adb shell input swipe 540 1600 540 300 600; sleep 2
share_tap 13-compartir-vcf
adb shell input keyevent KEYCODE_BACK; sleep 2
if adb shell pidof "$pkg" > /dev/null; then echo "Después de Compartir la app sigue abierta" >> "$out/notas.txt"
else echo "Compartir cerró la app" >> "$out/notas.txt"; fi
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
if [ "$api_ok" = 1 ]; then echo "Gravedad API muestra 32,0 °API" | tee -a "$out/resultado.txt"
else echo "Gravedad API no muestra 32,0 °API" | tee -a "$out/resultado.txt"; status=1; fi
exit $status
