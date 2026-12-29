# Calculadora API

Calculadora de medición de hidrocarburos líquidos de Black Dog Solutions: gravedad API,
densidad a la base, factor de corrección de volumen (VCF), densidad en línea, conversiones,
tanques, agua y etanol, medidor, probador, estadística de medición, medición marina, aforo de
tanques, conciliación, masa por presión hidrostática,
carga de crudo a camión, pérdidas por evaporación, placa de orificio, gas natural y probador con medidor maestro (dieciocho calculadoras en la web; en Android están activas Gravedad API y VCF). Para trabajar en el repo, empieza por la
[guía del repo](./GUIA-DEL-REPO.md); para aprender a usarla, por la
[guía de estudio](./docs/guia-de-estudio/README.md), con un ejemplo explicado por calculadora. Todo en Rust: un núcleo de cálculo sin interfaz (`api_core`) y una app
en [Dioxus 0.7](https://dioxuslabs.com) que compila para **web (WASM)** y **Android**.

## Qué calcula y con qué normas

Cada calculadora muestra su norma bajo el título: ASTM D1298-24 (API MPMS 9.1) para la lectura
del hidrómetro, API MPMS 11.1-2004 para el paso a la base y el VCF, API MPMS 11.5 para masa y
volumen, API MPMS 12.1.1 para tanques, API MPMS 11.4.1, 11.3.3 y 11.3.4 para agua y etanol,
API MPMS 12.2 para el medidor, 12.2.4, 12.2.5 y 4.9.4 para el probador, 13.2 y 13.3 para la estadística, 17.9
y 17.4 para la medición marina, 2.2A para el aforo de tanques, 23.1 para la
conciliación, 16.2 para la masa por presión hidrostática, 18.2 para la carga a camión, 19.1 para las
pérdidas por evaporación, 14.3 para la placa de orificio y 14.5 para el gas natural. En el inicio del teléfono la línea es general:
«Medición de hidrocarburos líquidos».

| Operación | Norma y sección |
|---|---|
| Lectura de hidrómetro de vidrio → base: certificado del termómetro (a la temperatura), menisco y certificado del hidrómetro (a la lectura), corrección del vidrio (HYC) | ASTM D1298-24 (API MPMS 9.1) §10.4, Ec. 2 a 9 |
| Hidrómetro calibrado a otra temperatura (campo de la escala en Gravedad API) | ASTM D1298-24 Ec. 10 |
| Densidad observada → densidad a 60 °F (°API, DR 60/60 °F) | API MPMS 11.1-2004 §11.1.6.2 (Tipo 2) |
| Densidad observada (°C) → densidad a 15 °C o 20 °C | API MPMS 11.1-2004 §11.1.7.2 (Tipo 2M) |
| ρ60 → CTL, CPL, CTPL a t y P (base 60 °F) | API MPMS 11.1-2004 §11.1.6.1 (Tipo 1) |
| ρ15/ρ20 → CTL, CPL, CTPL a t y P (base 15/20 °C) | API MPMS 11.1-2004 §11.1.7.1 (Tipo 1M) |
| Densidad observada → densidad y CTPL a la condición del medidor, pasando por la base | API MPMS 11.1-2004 §11.1.6.3 (Tipo 3) y §11.1.7.3 (Tipo 3M) |
| Paso ITS-90 → IPTS-68 y redondeo mitad al par | API MPMS 11.1-2004 §11.1.5.3 y §11.1.5.4 |
| Densidad, masa y volumen a 60 °F y 15 °C | API MPMS 11.5.1, 11.5.2 y 11.5.3 (2009) |
| Tanque en tierra: TOV → GOV → GSV → NSV → peso o masa, con CTSh y techo flotante | API MPMS 12.1.1 (2019) §9 a §14 |
| Agua: densidad, CTL, CPL, CTPL y CTDW | API MPMS 11.4.1 (2018) §6 y Tabla 2 |
| Etanol combustible desnaturalizado: CTL, CPL y CTPL | API MPMS 11.3.3 (2019) §4 y Anexo E |
| Mezclas de gasolina y etanol: α y volumen en exceso, CTPL, escenarios 1 a 4 | API MPMS 11.3.4 (2019) §5 y §6 |
| Tiquete de medidor (método discreto), corrida del probador e IMF, repetibilidad por rango fijo | API MPMS 12.2 (2021) §9 a §12 |
| Volumen base de probador por extracción de agua: llenados, CPS y CPL del agua, rango y BPV | API MPMS 12.2.4 (1997, R2022) §7 a §13 |
| Factor de experiencia del buque: método primario y alterno (Dixon) | API MPMS 17.9 (2019) §6, Anexos A, B y F |
| Cuña de OBQ y ROB y fórmula simplificada | API MPMS 17.4 (2016) Anexo C y §7 |
| Límites de control de factores de medidor: desviación estándar, rango de las corridas y XmR | API MPMS 13.2 (2018) §8.4 y Anexo C |
| Incertidumbre estándar, Tipo A, por rango, combinada con correlación y expandida | API MPMS 13.3 (2017) §4.17, §5.5 a §5.9 y Anexo E |
| Aforo de tanques verticales por encintado: intervalo de recalibración, correcciones de la circunferencia, volumen por pulgada de cada anillo, temperatura de la lámina e inclinación | API MPMS 2.2A (2019) §12, §19 y Anexos A, B y D |
| Conciliación de oleoductos: pérdida o ganancia, porcentajes acumulados, límites de control, tendencia y correlación | API MPMS 23.1 (2016) §4.2, §4.5, §4.10 y Anexo A |
| Masa de un tanque vertical por presión hidrostática (HTG): densidad, nivel, masa y exactitud | API MPMS 16.2 (1994, R2012) Apéndice A |
| Crudo de tanque a camión: volumen neto por niveles o con medidor y su incertidumbre | API MPMS 18.2 (2016) §13.2 y Anexo B |
| Pérdida anual por evaporación en tanques de techo fijo, en reposo y de trabajo | API MPMS 19.1 (2017, R2022) §4 |
| Caudal de gas natural o de un líquido por una placa de orificio con tomas en las bridas, y su incertidumbre | API MPMS 14.3.4 (2019) §5.2 y §5.3, 14.3.3 (2013, R2021) §4 y §6 y 14.3.1 (2012, R2017) §12 |
| Poder calorífico bruto, densidad relativa, compresibilidad y líquidos teóricos de un gas natural por su composición, seco o con agua | API MPMS 14.5 (2009, R2020) §7 y Anexos B y C |
| Volumen base de un probador con un medidor maestro: factor del maestro, corridas del probador y volumen base | API MPMS 12.2.5 (2001, R2016) §9 y §12.1 |
| Volumen base de un probador o un tanque pesando el agua (método gravimétrico), en USC o SI | API MPMS 4.9.4 (2010, R2021) §5.2 y Anexo A |

Grupos: crudo (tablas A), productos refinados (tablas B, subgrupo por densidad), lubricantes
(tablas D). El núcleo también acepta α60 dado (aplicaciones especiales, tablas C), aunque la
interfaz todavía no lo expone.

**No cubre:** GLP y LGN (MPMS 11.2.4) ni las tablas de trimado y escora de cada buque.
Fuera de los límites de MPMS 11.1 (−50 a 150 °C, 0 a 1500 psig, rangos de densidad de
§11.1.2) el cálculo devuelve un error de rango; no extrapola.

### Datos guardados y carga

- Lo escrito en las calculadoras se guarda en `sessionStorage` (`app/src/store.rs`) y vuelve
  al recargar la página. Dura lo que dure la pestaña o la app abierta y no sale del equipo. Un
  dato guardado dañado o de otra versión se descarta y esa calculadora vuelve a sus valores
  iniciales; los datos de un enlace mandan sobre lo guardado.
- Mientras baja y arranca el WASM se ve un skeleton que imita la pantalla que va a abrir
  (`app/web/`, lo inserta `tools/insertar_carga.py` en el `index.html`). Sigue el tema claro u
  oscuro, respeta «reducir movimiento» y, si la app no arranca, muestra un aviso con «Volver a
  cargar». `tools/medir_carga.mjs` mide el tamaño y la carga con red lenta en CI.

- **Sin conexión** (solo la web): un service worker (`app/web/sw.js`, preparado por
  `tools/insertar_sin_conexion.py`) guarda una copia de la web en el equipo la primera vez. La
  página se pide primero a la red, así con conexión siempre llega la versión publicada; sin
  conexión se usa la copia. Cada versión tiene su copia, con la huella de los archivos, y al
  activarse borra la anterior. El script que lo registra entra en la CSP por su huella. La
  prueba de recarga de CI apaga el servidor, comprueba que la app abre y que una versión nueva
  reemplaza la copia vieja.
- **Política de contenido (CSP)** en el index.html, sin `'unsafe-eval'`: lo que la app hace en
  la página (historial, almacenamiento, foco, portapapeles, tema y título) pasa por
  `app/src/puente.js`, que wasm-bindgen importa como módulo. `document::eval` y
  `document::Title` de Dioxus arman código con `Function`, así que no se usan en la web (una
  prueba lo vigila); en Android el mismo archivo corre con `document::eval`, porque allí no hay
  CSP. La prueba de recarga de CI falla si la política bloquea algo.

### Supuestos y redondeo

- Aritmética en `f64` (doble precisión) sin redondear intermedios. Solo el CTPL se redondea,
  a 5 decimales (MPMS 11.1 §11.1.5.4). Los resultados se redondean al mostrarlos: 0.1 °API,
  0.0001 de DR y 0.1 kg/m³ (D1298 §11), con mitad al par.
- La lectura de hidrómetro se toma a presión atmosférica (0 psig), como indica D1298 §10.
- La escala del hidrómetro fija la base: °API y DR van por 60 °F (la temperatura se pasa a
  °F con °F = 1.8·°C + 32); kg/m³ va por 15 °C o 20 °C (la temperatura se pasa a °C).
- Gravedad API siempre aplica el HYC: es ASTM D1298, solo con hidrómetro de vidrio. Una
  densidad de densímetro digital o en línea va en la pantalla Densidad en línea, que aplica
  MPMS 11.1 sin corrección de vidrio.
- ρ15 y ρ20 salen de ρ60 por CTL(59 °F) y CTL(68 °F), como manda §11.1.3.6.
- Las correcciones de certificado se escriben con su signo. La del termómetro va en la
  unidad de la temperatura ingresada y se suma antes de convertir (D1298 §10, paso 1); no se
  redondea la temperatura corregida. La interfaz pide la temperatura inicial y, opcional, la
  final (antes y después de leer, D1298 §9); se corrigen las dos y su promedio se redondea a
  0.1 °C (D1298-24 §10.1), o a 0.1 °F si se leyó en °F, con mitad al par. Si difieren más de 0.05 °C se muestra un aviso, porque la norma pide repetir.
- Al cambiar el tipo de lectura se borran la lectura, la temperatura, el menisco y el
  certificado del hidrómetro, porque cambian de unidad.
- La interfaz acepta coma o punto decimal.

## Estructura

```
calculadora-api/
├── Cargo.toml                 # workspace
├── crates/api_core/           # núcleo de cálculo, sin dependencias
│   ├── src/norm.rs            # normas, ediciones, regla de redondeo y citas
│   ├── src/mpms11_1.rs        # MPMS 11.1-2004: tipos 1, 2, 1M, 2M, 3 y 3M
│   ├── src/d1298.rs           # D1298-24 §10
│   ├── src/calculator.rs      # operaciones que usa la interfaz
│   ├── src/conversions.rs     # MPMS 11.1 §11.1.5: unidades e IPTS-68
│   ├── src/zones.rs           # zonas de extensión de §11.1.2.3
│   ├── src/mpms11_5.rs        # MPMS 11.5: masa y volumen
│   ├── src/mpms12_1_1.rs      # MPMS 12.1.1: tanque en tierra y buque
│   ├── src/mpms11_4_1.rs      # MPMS 11.4.1: agua
│   ├── src/mpms11_3_3.rs      # MPMS 11.3.3: etanol combustible
│   ├── src/mpms11_3_4.rs      # MPMS 11.3.4: mezclas de gasolina y etanol
│   ├── src/mpms12_2.rs        # MPMS 12.2: tiquete, corrida del probador y repetibilidad
│   ├── src/mpms12_2_4.rs      # MPMS 12.2.4: volumen base por extracción de agua
│   ├── src/mpms13_2.rs        # MPMS 13.2: límites de control de factores de medidor
│   ├── src/mpms13_3.rs        # MPMS 13.3: incertidumbre
│   ├── src/mpms17_9.rs        # MPMS 17.9: factor de experiencia del buque
│   ├── src/mpms17_4.rs        # MPMS 17.4: cuña de OBQ y ROB
│   ├── src/mpms2_2a.rs        # MPMS 2.2A: aforo de tanques por encintado
│   ├── src/mpms23_1.rs        # MPMS 23.1: conciliación de oleoductos
│   ├── src/mpms16_2.rs        # MPMS 16.2: masa por presión hidrostática (HTG)
│   ├── src/mpms18_2.rs        # MPMS 18.2: crudo de tanque a camión y su incertidumbre
│   ├── src/mpms19_1.rs        # MPMS 19.1: pérdidas por evaporación en techo fijo
│   ├── src/mpms14_3.rs        # MPMS 14.3: caudal por placa de orificio (AGA 3)
│   ├── src/mpms14_5.rs        # MPMS 14.5: propiedades del gas natural (GPA 2172)
│   ├── src/mpms12_2_5.rs      # MPMS 12.2.5: volumen base con medidor maestro
│   ├── src/mpms4_9_4.rs       # MPMS 4.9.4: volumen base pesando el agua (gravimétrico)
│   ├── tests/                 # ejemplos publicados en cada norma (un archivo por norma)
│   └── examples/cross_check.rs
├── app/                       # interfaz Dioxus (web y Android)
│   ├── Dioxus.toml
│   ├── assets/main.css
│   └── src/                   # main.rs (pantallas), form.rs, i18n.rs, una por calculadora
│                              # y modules.rs (pantallas por datos)
├── crates/api_cli/            # programa de línea de comandos de la skill de normas
├── skill/scripts/             # lanzadores de la skill (sh, Node y el puente de Python)
├── scripts/                   # Android: ícono, manifiesto y prueba del emulador
└── tools/                     # prueba cruzada, programa de la skill y utilidades de CI
```

## Pruebas

```bash
cargo test --workspace
```

- `api_core`: 21 pruebas con los ejemplos de MPMS 11.1-2004 (§11.1.5.4, §11.1.6.1
  ej. 1–5 y 8, §11.1.6.2 ej. 1–7, 9, 10 y 11, §11.1.7.2 ej. 1–6, 8 y 9) y de D1298-24 §10.4
  (ej. 1, 2 y 3). Tolerancia relativa 5×10⁻⁹; la norma pide 8 cifras significativas.
- `app`: 27 pruebas del formulario, los textos y el render en HTML (sin navegador).

Prueba cruzada contra `vcf_11_1.py` y `d1298_calc.py` (skill normas-crudo-api-astm, carpeta
de scripts en Drive). Descarga los dos scripts a una carpeta propia y corre:

```bash
python3 -I tools/cross_check.py --scripts /ruta/a/scripts --workspace .
```

Compara 8 733 casos (los tres grupos, todo el rango de densidad, −58 a 302 °F, 0 a
1500 psig, bases 15 y 20 °C). Resultado al 17 dic 2026: diferencia relativa máxima 0 y los
mismos 116 casos fuera de rango en ambos lados.

## Programa de la skill de normas

`crates/api_cli` es la Calculadora API en la consola: el mismo núcleo, con los comandos
`lectura`, `vcf`, `linea`, `convertir`, `masa` y `lote`, salida en texto o `--json` y una
tarjeta PNG con `--imagen`. Lo usa la skill normas-crudo-api-astm para responder densidad, °API
y VCF sin Rust ni Python.

```bash
cargo run -p api_cli -- --test           # 29 ejemplos de D1298-24, MPMS 11.1 y 11.5
cargo run -p api_cli -- lectura --tipo api --valor 33.2 --t 77 --ut F
tools/build_cli.sh dist/cli               # binario de Linux para esta máquina
```

Con `CALCULADORA_API_WEB` (la dirección de `skill/scripts/web_base_url.txt`) cada respuesta
trae el enlace a la misma pantalla de la web con los datos cargados. `SKILL.md` no está en este
repositorio porque nombra carpetas internas; el zip se arma con
`tools/pack_skill.sh <SKILL.md> <carpeta de build_cli.sh> <salida.zip>`, y
`tools/pack_skill.sh --check <zip>` dice si la skill trae un núcleo distinto del de este
repositorio. La skill activa cambia solo cuando Willy lo pide.

## Logo

El logo es solo la gota, sin texto, porque la app ya cubre más que ASTM D1298. El encabezado
muestra `app/assets/logo.svg`: la gota en PNG de 256 px incrustado en un SVG. Va en línea, así
que funciona igual en web, Android y la página publicada.

`tools/logo_gota.py` recorta la gota de `app/assets/logo-original.png` (el logo de 600 px con
el texto "API Gravity / ASTM D 1298") y genera `app/assets/logo-gota.png`, `logo.svg`, los
íconos de Android y las dos imágenes de `play/`. Si cambia el logo, se corre de nuevo:
`python3 tools/logo_gota.py` (necesita Pillow y numpy).

## Idiomas y modo oscuro

La interfaz está en español, inglés y portugués (`app/src/i18n.rs`). Al abrir toma el idioma
guardado o el del equipo (`navigator.language`) y se cambia con el selector del encabezado.
Las citas a las normas quedan iguales en los tres idiomas. El modo claro u oscuro sigue al
equipo (`prefers-color-scheme`); en Android eso requiere el tema DayNight de
`app/android/res/values/styles.xml`, que reemplaza el tema claro fijo de dx.

## Calculadoras activas en Android

Al inicio la app de Android trae solo Gravedad API y Volumen (VCF); las otras cinco se ven
como «Próximamente» (tarjeta y pestaña inactivas, anunciadas como desactivadas al lector de
pantalla) y no se abren por ningún camino: ni al recargar, ni con el botón Atrás, ni con un
enlace. La web tiene las siete. Para activar una en Android se agrega a `form::ANDROID_ACTIVE`.

## Ícono de Android

dx 0.7 no permite configurar el ícono de la app, así que el job de Android de CI copia
`app/android/res` (íconos generados por `tools/logo_gota.py`: clásico en `mipmap-*/ic_launcher.webp` y
adaptativo con fondo blanco y la gota al frente) sobre el
proyecto Gradle que genera dx y vuelve a armar el APK con `./gradlew assembleDebug`.
Si compilas a mano, haz el mismo paso después de `dx bundle`.

## Paquete para Google Play (AAB)

El job "Google Play (AAB)" de CI arma `calculadora-api.aab` con `scripts/android-release.sh`:
toma el proyecto Gradle de dx, pone `versionCode` = 100 + número de ejecución, firma con la
llave de subida y desactiva la minificación (dx no trae reglas de ProGuard para wry). El AAB
queda como artefacto `calculadora-api-play` y en la rama `play-build`; `firma.txt` dice con
qué llave se firmó.

La llave de subida va en cuatro secretos del repositorio (Settings → Secrets and variables →
Actions): `ANDROID_KEYSTORE_BASE64` (el `.jks` en base64), `ANDROID_KEYSTORE_PASSWORD`,
`ANDROID_KEY_ALIAS` y `ANDROID_KEY_PASSWORD`. Sin ellos, CI firma con una llave de prueba
de un solo uso: el AAB sirve para comprobar que se arma, no para subirlo a Play.
Los APK de prueba usan la misma regla: con la llave de subida, cada versión se instala encima de
la anterior; sin ella, cada APK lleva una firma nueva y hay que desinstalar el anterior antes.

## Pantalla de carga (Android)

La app de Android abre con una pantalla de carga: el logo, el nombre y una barra animada.
Dura 1.4 s y se desvanece en 0.4 s, solo con CSS (`.splash` en `main.css`). Solo se arma con
la característica `mobile`; la web no la muestra, porque la página ya tiene su aviso de carga.

## Compilación en GitHub Actions

El flujo `.github/workflows/ci.yml` corre en cada push a `main`, en cada PR y a mano
(*Run workflow*). Para ahorrar minutos de Actions, los jobs
de Android, emulador y Play solo corren a mano o al subir una etiqueta `v*`
(por ejemplo `git tag v0.1.0 && git push origin v0.1.0`):

| Job | Qué hace | Artefacto |
|---|---|---|
| Pruebas | `cargo fmt --check`, `cargo clippy -D warnings`, `cargo test --workspace` | — |
| Web (WASM) | `dx bundle --platform web --release` | `calculadora-api-web` (carpeta estática) |
| Android (APK) | `dx bundle --platform android` para arm64, con el SDK y el NDK del runner | `calculadora-api-android` (APK de depuración) |
| Programa para la skill | `tools/build_cli.sh` para Linux x86_64 y aarch64 (estáticos) y WebAssembly; los prueba con los lanzadores de `skill/scripts` | `calculadora-api-cli` (en `main`, también rama `cli-build`) |

Los artefactos se descargan desde la página de cada ejecución en la pestaña *Actions*.
En cada push a `main` también quedan copias en dos ramas: `web-build` (la versión web) y
`android-build` (`calculadora-api.apk`).
El APK de depuración se instala en un teléfono con `adb install` o abriéndolo en el equipo
(permitiendo apps de origen desconocido). El cruce contra los scripts de Python no corre en
CI porque esos scripts no están en este repositorio.

## Requisitos

- Rust estable (probado con 1.97) desde <https://rustup.rs>.
- Dioxus CLI 0.7.10 (la misma versión que el crate `dioxus` del Cargo.lock; si no coinciden, `dx` avisa que son incompatibles):
  ```bash
  cargo install dioxus-cli --version 0.7.10 --locked
  ```
  `dx doctor` revisa qué falta en la máquina.

## Web

```bash
rustup target add wasm32-unknown-unknown
cd app
dx serve --platform web                                 # desarrollo, con recarga
dx bundle --platform web --release --out-dir ../dist/web  # producción
```

El resultado es una carpeta estática (`index.html`, `.wasm`, `.js` y CSS) que se sirve con
cualquier servidor web.
En CI, `tools/insertar_carga.py` agrega la pantalla de carga, el aviso para navegadores sin
JavaScript (`<noscript>`, en tres idiomas) y el manifiesto con los íconos de `app/web`, que
hacen la web instalable; `tools/prueba_recarga.mjs` revisa en Chrome que se pueda instalar y
que sin JavaScript se vea el aviso.

### Enlaces con los datos cargados

La web lee parámetros en la dirección y los carga en el formulario, con los mismos nombres que
el programa de la skill. Ejemplo: `?tipo=api&valor=40&t=100&ut=F&grupo=crudo` muestra 36.8 °API.
El botón «Copiar enlace», al pie de cada calculadora, arma esta dirección con lo escrito
(`to_query` de cada formulario; la prueba `link_round_trip_on_every_screen` comprueba que el
enlace vuelve a dar los mismos datos). En Android el enlace apunta a la web pública. «Limpiar»
borra los datos y deja las opciones (unidades, grupo, modo).

| Parámetro | Valores |
|---|---|
| `tipo` | `api`, `dr`, `d15`, `d20` |
| `valor`, `t`, `t2` | números (coma o punto decimal); `t2` es la temperatura final, opcional |
| `ut` | `F` o `C` |
| `grupo` | `crudo`, `producto`, `lubricante` |
| `menisco`, `cert-hidrometro`, `cert-termometro` | números con signo |
| `escala` | °C de referencia de la escala del hidrómetro, si no es la de la base (D1298 §10.5, Ec. 10; solo con `d15` o `d20`) |
| `sin-vidrio` | `0`. Con `1` la página avisa que Gravedad API es solo D1298 (hidrómetro de vidrio) y no calcula |

Sin `ut`, la temperatura va en la unidad de la base de la densidad: °F con `api`, `dr` o `d60`
y °C con `d15` o `d20` (la misma regla en Gravedad API y VCF).

Los parámetros desconocidos se ignoran. Si alguno trae un valor que no sirve, la página lo nombra
en un aviso y deja la lectura vacía en lugar de calcular otra cosa.

Con `pantalla=vcf` el enlace abre la pantalla de corrección de volumen, con los nombres de
`vcf` en el programa de la skill: una densidad base (`api`, `dr`, `d60`, `d15` o `d20`),
`grupo`, `t`, `ut`, `p`, `up` (`kpa`, `psig` o `bar`) y `base` (`15C`, `60F` o `20C`). Sin
densidad, la pantalla usa el resultado de Gravedad API. Ejemplo:
`?pantalla=vcf&d15=865.2&t=40&ut=C&p=500&up=kpa&grupo=crudo`.

### Pantallas

La app tiene una pantalla por calculadora. En el teléfono (menos de 900 px de ancho) abre en un
**inicio** con una tarjeta por calculadora; dentro de cada una, la barra de arriba tiene el botón
**Inicio**, y el botón Atrás de Android o del navegador también vuelve al inicio. En computador hay
una barra de pestañas arriba y no hay inicio: se ve Gravedad API. Lo escrito en cada calculadora
se conserva al cambiar de pantalla. Hoy: **Gravedad API** (lectura observada, D1298 §10, y resultado a
condiciones base) y **Volumen (VCF)** (MPMS 11.1 Tipos 1 y 1M desde una densidad base, escrita o
tomada del resultado de Gravedad API sin redondear). Para sumar una calculadora del capítulo 11:
una variante en `form::Screen::ALL`, su ícono, nombre y línea de la norma en `screen_icon`,
`screen_name` y `screen_desc` (`app/src/main.rs`); la pestaña y la tarjeta del inicio salen solas.

**Densidad en línea** (`?pantalla=linea`): densidad medida por densímetro en línea o digital de
laboratorio (ASTM D4052; en crudo, D5002) a su temperatura y presión manométrica, llevada a 60 °F
(MPMS 11.1 Tipo 2, §11.1.6.2) o a 15/20 °C (Tipo 2M, §11.1.7.2), sin corrección de vidrio. Enlace
con los nombres de `linea` de la skill: `tipo` (`kgm3`, `dr` o `api`), `valor`, `t`, `ut`, `p`,
`up`, `grupo` y `base`. Ejemplo: `?pantalla=linea&tipo=kgm3&valor=823.7&t=26.8&ut=C&grupo=crudo&base=15C`.
Sin presión ni medidor, un bloque plegado da el reporte de ASTM D4052 §14: densidad medida y a la
base y densidad relativa con cuatro cifras significativas, mitad hacia arriba, y °API a 0,1.

Con la condición del medidor (opcional: `tm` y `pm`, en las mismas unidades de `ut` y `up`) la
pantalla da además la densidad en el medidor y el CTPL que lleva su volumen a la base (Tipo 3,
§11.1.6.3, o 3M, §11.1.7.3), con el ρ60 sin redondear en el camino. Junto a la presión va la nota
de §11.1.3.4: si la presión de vapor de equilibrio supera la atmosférica, se resta antes de
escribirla (en VCF también).

**Aviso de zona ampliada** (MPMS 11.1 §11.1.2.3). Cuando la densidad a 60 °F y la temperatura
caen fuera de los datos originales de 1980, las tres pantallas lo dicen sin bloquear el cálculo:
extensión de 1980 o de 2000, según las figuras de §11.1.2.3 de cada grupo. Las figuras no traen
cotas: los bordes son aproximados y, donde son dudosos, se toma el lado que avisa. Con presión
se avisa también si el CPL queda fuera de sus datos (20 a 76 °API, 32 a 302 °F, hasta 711 psig)
o del rango de 1984 (0 a 90 °API, −20 a 200 °F, hasta 1500 psig), y siempre en lubricantes, que
no entraron en los datos de compresibilidad (apéndice B).

**Pasos del cálculo.** VCF y Densidad en línea muestran cada paso: qué se calcula, la sección de
MPMS 11.1, los datos usados y el resultado sin redondear con su unidad (t en °F, t* en IPTS-68,
ρ*, α60, Δt, CTL, Fp, CPL, CTPL y, si aplica, volumen y densidad). Sin ecuaciones ni coeficientes
K: se cita la sección donde están. «Copiar pasos» deja un texto con tabuladores que pega en
columnas en Excel, con la versión de la app, la norma y los datos; Gravedad API también lo
tiene. `?pasos=1` abre los pasos de entrada. Pruebas: los intermedios de todos los ejemplos de
§11.1.6.1 y §11.1.7.1, y los de §11.1.7.2 ej. 2 en Densidad en línea.

**Tabla corta** (VCF, solo en la web). Un bloque plegado da el CTPL en la temperatura y la densidad
escritas y en sus vecinas: 5 temperaturas por 3 densidades, con la presión, el grupo y la base de la
pantalla. El paso normal es de 1 °F o 0,5 °C y de 1 °API, 0,001 de densidad relativa o 1 kg/m³; el
fino, diez veces menor, es el de las tablas de MPMS 11.1 §11.1.8. Cada celda se calcula al momento
(§11.1.6.1 o §11.1.7.1) y la que queda fuera del rango sale con «—», sin extrapolar. `?tabla=1` la
abre de entrada. Pruebas: tres celdas de cada tabla de muestra de §11.1.8 (6, 24, 54 y 60, letras A,
B y D).

**Volumen** (opcional, en cualquier unidad). En VCF (`v`), el volumen medido a t y P se lleva a la
base (paso 9 de §11.1.6.1 y §11.1.7.1); la pantalla da también la densidad a t y P en kg/m³ y °API.
En Densidad en línea (`v`, y `ven` = `densidad` o `medidor` para decir dónde se midió), el volumen
sale a la base y en la otra condición (§11.1.6.3 y §11.1.7.3, paso 3). Como pide la adenda 2 de
MPMS 11.1 (2019, §11.1.3.9), volúmenes y densidades se calculan con el CTPL sin redondear; el
CTPL se sigue mostrando a 5 decimales, y multiplicar a mano por él puede dar una diferencia
pequeña. Pruebas: los ejemplos de §11.1.6 y §11.1.7 con los valores de la adenda 2, en el núcleo
y escritos en los formularios.

**Conversiones** (`?pantalla=conversiones`): unidades de API MPMS 11.1-2004 §11.1.5.1. Se
escribe un valor y salen los demás, redondeados como pide §11.1.5.4 y sin redondear:
temperatura (°C y °F), presión manométrica (psig, kPa y bar), densidad a 60 °F en vacío (°API,
DR y kg/m³; agua a 60 °F: 999,016 kg/m³) y α60 (10⁻⁶ 1/°F y 1/°C). Cambia la unidad, no la
temperatura. La temperatura muestra además su equivalente en IPTS-68 (§11.1.5.3) con 4
decimales (§11.1.5.2) y la diferencia. Fuera de los límites de §11.1.2.3 avisa sin bloquear.
Enlace: `t`, `ut`, `p`, `up`, `d`, `ud` (`api`, `dr` o `kgm3`), `a` y `ua` (`F` o `C`). Pruebas:
las 10 temperaturas de §11.1.5.2, 60 °F → 60,0068749 °F, ida y vuelta, y los límites
equivalentes de §11.1.2.3.

La tarjeta **Masa y volumen** es API MPMS 11.5 (2009): parte de °API o DR a 60 °F (11.5.1 y
11.5.2) o de kg/m³ a 15 °C (11.5.3), lleva la densidad a la otra base con el VCF de MPMS 11.1 del
grupo (tablas 6 o 54, redondeado a 5 decimales) y pasa una cantidad entre bbl y gal a 60 °F, m³ y
L a 15 °C, MT, LT, ST, kg y lb, con masas en vacío o en aire (peso de báscula). Muestra también los
factores por unidad de volumen con las 10 cifras de la norma. El cálculo va sin redondear y se
reporta con la tabla 1 de 11.5.1, mitad hacia arriba. Enlace: `md`, `umd` (`api`, `dr` o `d15`),
`grupo`, `q`, `uq` (`bbl`, `gal`, `m3`, `l`, `mt`, `lt`, `st`, `kg` o `lb`) y `masa` (`vacio` o
`aire`). Pruebas (`crates/api_core/tests/mpms11_5_examples.rs`): los ejemplos de 11.5.1 (gasolina de
58,61 °API: VCF 1,00068, factores de §4.4 a §4.20, 361 901 bbl = 42 783,4818 MT) y de 11.5.3
(743,57 kg/m³: VCF 0,99932, 58,74 °API, 10 L = 7,4248 kg en aire).

**Tanque** (`?pantalla=tanque`): tanque cilíndrico vertical en tierra con API MPMS 12.1.1 (2019).
De lo leído en la tabla de aforo (TOV y agua libre) al GOV, GSV, TCV, NSV, volumen de S&W y peso
en aire (NSW) o masa en vacío (NSM), en LT, MT o ST. Bases: 60 °F (bbl, °API o DR), 15 °C o 20 °C
(m³, kg/m³). Corrección por la pared (CTSh, Ec. 2 y 3), que se puede omitir (§9.2.3.6): tanque
aislado o no, temperatura de la tabla y material de la Tabla D.1 o un coeficiente propio. Techo
flotante: ajuste escrito (FRA), ajuste desde la °API de referencia de la tabla (Anexo C.1, solo
60 °F: la °API observada sale de ρ60 × CTPL a la temperatura del tanque, a 0,1) o corrección por
el peso del techo (FRC, Anexo C.2). Con «Buque» (§9.3, Ec. 4) no hay CTSh ni techo y se suma al
TOV la corrección de trimado o escora, en volumen, leída de las tablas del buque. El CTPL sale
de MPMS 11.1 a presión atmosférica y los factores de masa, de MPMS 11.5 con los decimales de la
Tabla 6. Los volúmenes van en cadena sin redondear (§14.2); CTSh, CTPL y CSW entran a 5
decimales y la temperatura de la pared al grado, mitad hacia arriba (§6.2). A 20 °C el peso y la
masa salen del volumen llevado a 15 °C. Enlace: `base` (`60F`, `15C`, `20C`), `tov`, `fw`, `d`,
`ud` (`api`, `dr`, `d15`, `d20`), `grupo`, `tl`, `sw`, `ctsh` (`si`, `no`), `aislado`, `ta`,
`tref`, `mat` (`carbono`, `inox304`, `inox316`, `monel`, `otro`), `alfa` (10⁻⁶ por grado), `techo`
(`no`, `fra`, `ref`, `frc`), `fra`, `apiref`, `bblapi`, `peso`, `masa` (`aire`, `vacio`), `ton`
(`lt`, `mt`, `st`), `tipo` (`tierra`, `buque`) y `trim`. Pruebas
(`crates/api_core/tests/mpms12_1_1_examples.rs`): el ejemplo A.3 completo, los casos del Anexo B y
puntos de las Tablas B.1 y B.2, los Anexos C.1 y C.2, el buque del ejemplo A.4 y tres tanques
comparados con `tank_12_1.py`. A.4 imprime GOV 34 940,13 bbl pero su GSV sale de 34 940,03: con
el GOV impreso, GSV = 34 471,58 bbl. C.2
imprime 179 335,26 gal, pero con sus propios datos la cuenta da 179 342,57 gal (−4270,06 bbl): se
prueba la cuenta correcta.

**Agua y etanol** (`?pantalla=agua-etanol`): tres modos en una pantalla, con la base (60 °F,
15 °C o 20 °C), la temperatura, la presión manométrica y el volumen observado en común.

- **Agua** (API MPMS 11.4.1-2018): densidad a t (Ec. 1, Patterson y Morris), densidad de
  referencia de la Tabla 1, CTL, F y CPL (Ec. 7, Tanaka), CTPL, densidad a t y P y volumen a la
  base; o el CTDW de una calibración con agua (Ec. 12). Con la discriminación de la Tabla 2:
  temperatura a 0,05 °C, Δp a 1 kPa, densidades a 0,001 kg/m³ y factores a 6 decimales, con la
  mitad hacia arriba. Avisa fuera de 1 a 40 °C (§5) y por encima de 800 kPa (§6.4); fuera de 0 a
  100 °C da error, también en el CTDW, porque el agua no es líquida a presión atmosférica.
- **Etanol** (API MPMS 11.3.3-2019): CTL con MPMS 11.1 como aplicación especial y el α60 del
  grado (99+ % o 95 a 99 %; con base métrica, el α en 1/°C de la norma), CPL del Anexo E con
  P0 = 0 manométrica, CTPL a 5 decimales, volumen y densidad.
- **Mezcla** (API MPMS 11.3.4-2019): con la densidad de la mezcla, escenario 4 (§6.5: la
  densidad de la gasolina base sale por iteración); o con la densidad de la gasolina base. α en
  exceso (Ec. 3), α60 de la mezcla (Ec. 4), volumen en exceso (Ec. 5 y 6), Fs proporcional (Ec. 8)
  y CTPL; otras bases con §5.3.
- **Mezcla, escenarios 1 a 3** (§6.2 a §6.4), para quien mezcla y mide: con el etanol y la gasolina
  base medidos (1); con el etanol, la mezcla y la densidad de la gasolina base (2), o con el
  etanol, la mezcla y la densidad de la mezcla a t y P (3). Dan volumen y densidad a 60 °F de la
  mezcla, % de etanol y volumen (y en el 3, densidad) de la gasolina base, sin redondear (§5.4).
  En el 3, si la densidad de la gasolina base sale fuera de 700 a 800 kg/m³ hay error y no
  resultado: con los 750 que pone la norma el volumen converge, pero no cuadra con la masa.

Enlace: `modo` (`agua`, `etanol`, `mezcla`), `base`, `t`, `ut` (`C`, `F`), `p`, `up` (`kpa`,
`psi`, `bar`), `v`, `calc` (`densidad`, `ctdw`), `baro`, `tp`, `tm`, `grado` (`99`, `95`), `d`, `td`
(`base`, `obs`), `pct`, `de`, `dm` y `conocida` (`mezcla`, `bob`, `esc1`, `esc2`, `esc3`); en los escenarios 1 a 3, además, `ve`,
`te`, `pe` (etanol), `vb`, `tb`, `pb`, `db` (gasolina base) y `dobs` (densidad de la mezcla a t y P;
su volumen, temperatura y presión son `v`, `t` y `p`). Pruebas
(`crates/api_core/tests/mpms11_4_1_examples.rs`, `mpms11_3_3_examples.rs` y
`mpms11_3_4_examples.rs`): Tabla 1 y ejemplos §8.1 a §8.4 de 11.4.1 con algunas filas del Anexo
A; ejemplos de §4.1, §4.2 y del Anexo E de 11.3.3; ejemplo de §6.5, el de §5.3 y casos de la Tabla
C.6 de 11.3.4, más filas de la Tabla B.1; ejemplo de §6.2 a §6.4 (Tablas 3 a 7) y cuatro de los 50
casos de las Tablas C.1 a C.5 (los 50 se comprobaron aparte).

Erratas que la calculadora corrige:
- 11.4.1 §8.2 imprime la densidad del probador como 999,500; es 996,500 (el CTDW impreso la usa).
- 11.3.4 Ec. 6 da el volumen en exceso en porcentaje; los Anexos B y C lo usan como fracción.
- 11.3.4 Ec. 7 imprime 0,563134 y 1,92284×10⁻³; la Tabla C.6 solo se reproduce con los de
  11.3.3 (0,562134 y 1,92283×10⁻³), que son los que se usan.
- 11.3.4 §5.3 imprime ρ15 = 779,358, el mismo valor que a 20 °C; con la Ec. 10 da 783,868.
- 11.3.4 Tabla C.4, caso 50, imprime 18,99354 % de etanol; es 1,899354, como en C.3 y C.5. En la
  Tabla C.5, el caso 2 trae los valores de la octava vuelta, que aún no cumple el criterio de 10⁻⁷.
- 11.3.3 Anexo E imprime una vez el CPL como 1,00518 (es 1,005518) y «100000» por 10 000 gal.

**Medidor** (`?pantalla=medidor`): tiquete de medición con API MPMS 12.2 (2021), método discreto.
Del volumen indicado (escrito o lecturas de apertura y cierre, Ec. 10) con el MF a GV, ISV, GSV
(Ec. 13), NSV (Ec. 17) y SWV (Ec. 18). Bases: 60 °F (bbl, °API o DR), 15 °C o 20 °C (m³,
kg/m³); la densidad puede ser la de la base u observada (kg/m³ a su temperatura y presión,
llevada a la base con MPMS 11.1 Tipo 2 o 2M). CTL y CPL de MPMS 11.1 por separado a 6
decimales, MF a 4, CSW a 5 y %S&W a 3 (Tabla 7); volúmenes a 0,01 bbl o 0,001 m³ (Tabla 8), cada
uno redondeado antes del siguiente. RHObWA sin redondear y densidad de precio a 0,1 (§8). Debajo,
la repetibilidad de una prueba por rango fijo (§12.3, 5 corridas en 0,05 % o 3 en 0,02 %) con los
IMF o los pulsos de cada corrida y el MF promedio de los IMF (Ec. 20). En la prueba, `probador` = `tanque` es un
tanque atmosférico: CPSp y CPLp van en 1 (§10.5). El método continuo no está. Si el contador dio la vuelta
(cierre menor que la apertura), `vuelta` es la lectura en la que vuelve a cero e IV = vuelta − MRo
+ MRc. Enlace: `base`, `iv` o `mro`, `mrc` y `vuelta`, `mf`, `d`, `ud` (`api`, `dr`, `d15`, `d20`, `obs`), `td`, `pd`, `grupo`, `t`, `p`, `up`
(`psi`, `kpa`, `bar`), `sw`, `corridas` y `tipo` (`imf`, `pulsos`). Pruebas
(`crates/api_core/tests/mpms12_2_examples.rs`): el tiquete D.1 (titulado crudo, pero sus números
salen con las tablas de productos y sin la corrección del vidrio, como anota la ficha), GSV
discretos de la Tabla B.1 y la repetibilidad de las Tablas F.1 y F.2.

**Probador** (`?pantalla=probador`): volumen base de un probador por extracción de agua con API
MPMS 12.2.4 (1997, R2022), en in³, °F y psig. Modo `pasada`: los llenados de las medidas de
prueba (`llenados`, un renglón por medida con BMV, SR, Ttm y CTDW; sin el CTDW se calcula con
MPMS 11.4.1 §6.7 desde Tp y Ttm; un quinto número es el Gcm de esa medida y, en ese renglón, un CTDW de 0 se
calcula), `gcm`, `tp`, `pp`, `gc`, `pared` (`simple`, `doble`, `tanque`), `id`, `wt` y `e` dan BMVa, CCTS y WD de cada llenado y WDz, CPSp,
CPLp y WDzb. Modo `bpv`: los volúmenes aceptados (`volumenes`; `tipo=bi` suma ida y vuelta; con `tipo=tanque`,
`corridas` lleva WDzb y las dos lecturas de escala, SRu y SRl, por renglón, `objetivo` el BPV buscado y `escala` su unidad, §12.2.3) dan
el rango (§9.4), si está dentro de 0,020 % y el BPV en in³, galones y barriles. El CTDW es dato
(MPMS 11.2.3) o, si se deja vacío, se calcula con MPMS 11.4.1, que puede diferir en la sexta cifra
(en el ejemplo 1, 0,999939 frente a 0,999932). No cubre los probadores de volumen pequeño con
detectores externos (el modo `gravimetrico`, sí). Pruebas: ejemplos 1, 2 y 4 de §13 en el núcleo y en la
pantalla, y el BPV del 3.

Probador, Estadística y Medición marina muestran también los pasos del cálculo de cada modo, con
sección, datos y resultado sin redondear, y «Copiar pasos»; las pruebas comprueban que cada paso
redondeado da lo que imprime la norma (§13 de 12.2.4, §5.5.5.4 y B.1 de 13.3, Anexos A y F de
17.9 y A.3.1 de 17.4).

**Estadística** (`?pantalla=estadistica`): límites de control de los factores de medidor con API MPMS 13.2 (2018), Anexo C, e incertidumbre con API MPMS 13.3 (2017). Modos: `xmr` (gráfico XmR con los MF en orden, `mf`), `rango` (MF y rango de sus corridas, `mf`, `rr` y `n`), `corridas` (factores de prueba, un MF por renglón, `pruebas`), `tipoa` (valores repetidos, `valores`), `porrango` (rango `w` de `nv` valores, Anexo E) y `combinada` (`componentes`: c, u y grupo de correlación por renglón; `k`, 2 si falta). Pruebas: §5.5.5.4 ejemplos 1 a 3 y Anexo B.1 de 13.3 en la pantalla; el factor de Student de 13.2 en el núcleo; los límites de las Tablas C.4 a C.6 se comprobaron fuera del repositorio, porque salen de la Tabla 3 entera de la norma.

**Medición marina** (`?pantalla=marina`): factor de experiencia del buque con API MPMS 17.9 (2019) y fórmula de cuña con API MPMS 17.4 (2016). Modos: `primario` (`viajes`: TCV del buque menos OBQ o ROB y TCV de tierra por renglón, o el del buque completo con el OBQ o ROB como tercer número; un viaje de relación menor de 0,98 o mayor de 1,02 no entra, §5.2; banda de ±0,30 % y al menos 5 viajes que califican), `alterno` (`relaciones` buque / tierra, prueba de Dixon al 90 % del Anexo F), `cuna` (`u`, `d`, `trim`, `lbp`, `s`, `l`, `tv` y `proa`; da F, el sondeo ajustado A, el largo de la cuña, A / 2 para la tabla y el volumen en cadena, §7) y `simple` (`trim`, `lbp`, `a`, `w` y, opcional, `lt` para revisar que haya cuña, fórmula C.3). Pruebas: Anexos A y F de 17.9 y A.3.1 y C.3 de 17.4 en la pantalla y en el núcleo. En A.3.1 el cálculo en cadena da 132,12 bbl; la norma imprime 131,98 con redondeos intermedios.

**Aforo de tanques** (`?pantalla=aforo`): API MPMS 2.2A (2019), en ft, in y °F. Modos: `intervalo` (`vl1`, `vh1`, `vl2`, `vh2`: volúmenes de la tabla anterior y la nueva a los mismos dos niveles; da los años hasta la próxima calibración, Tabla A.1), `circunferencia` (`c`, `t`, `cinta`; `salto` = `no`, `platina` o `traslapo` con `ns`, `es`, `as` y `dn`; `g1`, `h1`, `g2`, `h2`), `anillos` (`anillos`: circunferencia interior, espesor y alto por renglón; `g`), `cinta` (`ct`, `cm`, `cert`, `tc`), `lamina` (`v`, `tl`, `ta`, `aislado`, `tt`) e `inclinacion` (`inc`). No arma la tabla de aforo completa: faltan el fondo, los desplazadores y el techo. Pruebas: Tabla A.2, Anexo B y Anexo D en el núcleo y en la pantalla. En B.1.6 la norma imprime 210,4405 ft para un anillo cuyos propios datos suman 210,4403.

**Conciliación** (`?pantalla=conciliacion`): API MPMS 23.1 (2016), en la unidad que se escriba. Modos: `periodo` (`bi`, `r`, `ci`, `d`; `contra` = `recibos` o `entregas`; `signo` = `negativa` o `positiva` para la pérdida), `acumulado` (`periodos`: cantidad y L/G por renglón, en la misma unidad; da la suma acumulada y la móvil), `limites` (`lg` en %, y `nuevos` para comparar periodos nuevos con los límites de la historia), `factores` (`mf`: límites con rangos móviles para menos de 24 factores y con la desviación estándar desde 24) y `tendencia` (`xy` por renglón y `x` para proyectar). Avisa los puntos fuera de los límites y cinco seguidos de un lado de la media o en una dirección (§4.5.7). Pruebas: Tablas 1, 2, A.1, A.2 y A.3 y la recta de A.2, en el núcleo y en la pantalla. En la recta la norma imprime 51,9 para el corte porque redondea antes la pendiente; sin redondear da 52,0. Los límites que siguen una tendencia (§4.8.4) no están: la norma no trae ejemplo.

**Masa por presión** (`?pantalla=masa-presion`): API MPMS 16.2 (1994, R2012). La unidad de presión, `up` (`pa`, `kpa`, `mbar`, `bar`; `inh2o`, `psi`), decide el sistema: m, m³, kg/m³ y kg, o ft, ft³, lb/ft³ y lb. Modo `masa`: `p1`; `dens` = `p2` (con `p2` y `h`) o `dato` (con `d`); `techo` = `fijo` (con `p3`, `ht` y `dv`) o `flotante` (con `wr`); opcionales `da`, `g`, `hb`, `ho`; y los volúmenes de la tabla de aforo `v`, `yb` y `vw` (`uv` = `ft3` o `bbl`). Sin `v` da la densidad y el nivel, con los que se lee la tabla. Modo `exactitud`: `ep`, `ea` y `eg`. Pruebas: ejemplo D.2 en Pa y en pulgadas de agua y Tabla A-2, en el núcleo y en la pantalla. Erratas de la norma: imprime 10,000 kg donde sus datos dan 1 000 000 kg, y 1067.391 ft² en la lista de datos donde el cálculo usa 1076.391 ft².

**Carga a camión** (`?pantalla=camion`): API MPMS 18.2 (2016), solo crudo, en bbl, °F y psig. Modo `estatico`: `lo`, `lc` y `dl` (niveles y su ±), `lt`, `ltc` y `dlt` (tabla de aforo en bbl por unidad de nivel), `lw` y `dlw` (agua libre). Modo `dinamico`: `ivo`, `ivc`, `div`, `mf` y `dmf`. Los dos: `api`, `t`, `p` y `sw` con sus ± `dapi`, `dt`, `dp` y `dsw`, y `meta` para comparar con un máximo en %. CTL y CPL salen de MPMS 11.1-2004; las incertidumbres, del Anexo B. Pruebas: ejemplos 1 y 2 de §13.2, en el núcleo y en la pantalla. La ecuación impresa para el ± del GOV no lleva la lectura del agua libre, pero el ±0,42 bbl del ejemplo 1 solo sale con ella: se incluye, y con `dlw=0` queda la ecuación impresa. Erratas de la norma: 10.010147 ft donde 10 ft 1 1/4 in son 10,104167 ft, y 178.38 bbl donde sus factores dan 174,38.

**Evaporación** (`?pantalla=evaporacion`): API MPMS 19.1 (2017, R2022), en ft, °F, psia y lb/año. Tanque: `modo` = `vertical` (`dv`, `hs`, `hlx`, `hln`, `hl`, `techo` = `cono`, `domo` o `plano`, `hr`) u `horizontal` (`lh`, `dh`). Temperatura: `aislado` = `no` (`tmax`, `tmin`, `sol`, `abs`, `tb`), `si` (`tbi`) o `ciclos` (`tbi`, `nhc`, `tbx`, `tbn`). Producto: `prod` = `crudo` o `refinado`, `mv`, y `pv` = `ab` (`a`, `b`) o `valor` (`pva`, `pvx`, `pvn`). Movimiento: `mov` = `q` (`q`) o `hq` (`hq`). Venteos: `pbx`, `pbn` (sin signo es vacío; con `%2B`, presión), `pa` y `junta` = `sold` o `pern`. `wl` da la pérdida también en barriles. La app no trae las tablas de MPMS 19.4: el peso molecular, las constantes de presión de vapor, la absortancia y el clima se escriben. Sin la presión de vapor da las temperaturas con las que se busca. Pruebas: cada paso del ejemplo §5 redondeado da el valor impreso; las pérdidas impresas (309, 1651 y 1960 lb/año) salen con esos intermedios de una a tres cifras, y sin redondear dan 316, 1664 y 1980 lb/año, 1 % más.

**Placa de orificio** (`?pantalla=orificio`): API MPMS 14.3 (AGA 3), placa concéntrica con tomas en las bridas. `u` = `usc` (in, psia, in H₂O a 60 °F, °F, lb/ft³; da lb/h y ft³/h) o `si` (mm, kPa, °C, kg/m³; da kg/h y m³/h). Modo `caudal`: `fluido` = `gr` (gas con `gr`, `zs` y `zf`; opcionales `pb`, `tb` y `zb` para la base del contrato), `gas` o `liq` (con `rho` y, si se quiere el volumen a la base, `rhob`); `d`, `dt`, `mp` y `mt` (`304`, `316`, `monel` o `carbono`), `dp`, `p` absoluta, `toma` = `arriba` o `abajo`, `t`, `mu` y `k`. Modo `incertidumbre`: `ufl` = `gas` o `liq`, `beta`, `re`, `udp`, `up` y los ± `ed`, `edt`, `edp`, `erho`, `ep`, `ez`, `et` y `eg`. Las compresibilidades se escriben: MPMS 14.2 (AGA 8) no está en la app. Pruebas: los ejemplos de 14.3.4 §5.3.7, 14.3.3 Anexo C y 14.3.1 Tablas 6 y 7, en el núcleo y en la pantalla, y siete de los 72 casos de 14.3.4 §5.4; los 72 se comprobaron aparte, todos dentro de 16 ppm (la norma acepta 50). La Tabla 6 imprime 0,5728 porque redondea antes el ± del coeficiente de descarga; el resultado, ±0,57 %, es el mismo.

**Gas natural** (`?pantalla=gas-natural`): API MPMS 14.5 (GPA 2172, 2009, R2020). `u` = `usc` (Btu/ft³ a 14,696 psia y 60 °F, psia) o `si` (MJ/m³ a 101,325 kPa y 15 °C, kPa). Modo `gas`: `comp`, un renglón por componente (`nombre % Hv G b relación`; el nombre y la relación gas/líquido son opcionales), `pb`, y `agua` = `seco`, `base`, `flujo` (`tf` y `pf`), `lb` (`lb`, en lb por millón de ft³) o `mol` (`mol`, en % mol). Modo `c6`: `comp` con los componentes pesados, que salen como uno solo. Modo `humedad`: `hv`, `paso` = `seco` o `humedo` (de dónde se parte), `pb`, `agua2` = `base` o `lb` (`lb2`). La app no trae las propiedades de GPA 2145: se escriben, y el botón «Copiar enlace» guarda la composición. La compresibilidad es la del método simple; el riguroso no está, porque pide la tabla completa de segundos coeficientes viriales. Pruebas: los ejemplos B.1 a B.10 y los cuatro del Anexo C dan el valor impreso; los de catorce componentes se comprobaron aparte, renglón por renglón, y en el repo van con los menores juntos en uno. Notas de la norma: en B.3 imprime 0,01744 para el agua, que da 0,017447; B.5 y B.6 usan el agua de la correlación sin la corrección de la base que pone la Tabla C.3; y en el segundo caso de B.10 la tabla repite 22,975 ft³/gal donde el cálculo da 22,456, como dice más abajo.

**Probador, modo `gravimetrico`**: API MPMS 4.9.4 (2010, R2021), Anexo A. `sis` = `usc` (in, psig, °F, ft) o `si` (mm, kPag, °C, m); `pg` = `interno`, `externo`, `doble` (doble pared) o `tanque`; `sent` = `uni` o `bi` (ida y vuelta en renglones seguidos); `elev`, `dpes` y `dref` (densidad de las pesas de campo y de referencia, g/cm³; vacía, 8,0); `gcg`, o `gag` y `glg` con detectores externos, en 10⁻⁶ /°F o /°C; `idg`, `wtg` y `eg`. Un renglón por pasada: `gin` (masa, Ta, Tp, Pp, K y tiempo), `gex` (masa, Ta, Td, Tp, Pp, K y tiempo) o `gta` (masa, Ta, T y K), con la masa en g, la conductividad K en µS/cm (0, destilada) y el tiempo en s, opcional. `bpvant`, BPV anterior en gal o L. Revisa el rango de 0,020 %, el número de corridas y el cambio de caudal de 25 %. Pruebas: cada valor impreso de los Anexos B (SI) y C (USC). En el Anexo B, el CTS impreso (1,000284) sale con Ga = 34,56 y Gl = 11,16 ×10⁻⁶ /°C, los del Anexo C por 1,8; con los que imprime, redondeados a 34,6 y 11,2, da 1,000285 y el BPV baja 0,15 mL (0,0001 %). El Anexo F (tanque) no es coherente consigo mismo: el llenado 2 repite los resultados del 1 con otra masa y el volumen impreso queda 0,1 mL por encima del que dan sus datos; se comprueban sus factores.

**Medidor maestro** (`?pantalla=medidor-maestro`): API MPMS 12.2.5 (2001, R2016), en bbl, °F y psig. `liq` = `crudo` o `producto` (con `api` a 60 °F) o `agua`; `nkf`, factor K nominal. Modo `mmf`: `pat` = `interno` (`bpvm`, `gc`, `id`, `wt`, `e` y `rin`: Tmp, Pmp, pulsos, Tmm y Pmm por renglón), `externo` (`ga` y `gl` en vez de `gc`, y `rex`, con Td después de Pmp) o `tanque` (`gc` y `rta`: volumen, Tmp, pulsos, Tmm y Pmm); `met` = `factores` o `datos`. Modo `corridas`: `mi` y `mf`, `tipo` = `uni` (`runi`) o `bi` (`rbi`, ida y vuelta en renglones seguidos) con pulsos, Tmm, Pmm, Tp y Pp; `pared` = `simple` (`idp`, `wtp`, `ep`) o `doble`, y `gcp`. Modo `bpv`: `juegos`, volumen y caudal por renglón. Los coeficientes de dilatación van en 10⁻⁶ /°F. Revisa los rangos de 0,020 %, el número de corridas y de juegos y el cambio de caudal de 25 %. Pruebas: los cuatro ejemplos de §13, con los 135 cálculos de sus doce juegos comprobados aparte. Con los factores combinados que imprime la norma, la cadena da cada valor impreso. La app usa CTL y CPL de MPMS 11.1-2004 y los ejemplos son de 2001, con las tablas de 1980: por eso con crudo y gasolina un factor cambia a lo sumo en 0,000003 y un volumen en 0,0002 bbl; con agua da lo impreso.

### Publicación en GitHub Pages

El trabajo `pages` de CI publica la versión web en `https://willyto3.github.io/calculadora-api/`
con cada push a `main`, pero solo si Pages está activado en el repositorio. Para activarlo
(la deja pública para cualquiera): Settings > Pages > Build and deployment > Source:
**GitHub Actions**. El trabajo pasa las rutas de dx (`/./assets/…`) a relativas, porque el
sitio se sirve desde `/calculadora-api/`.

## Android

1. Instala Android Studio (o solo las command-line tools) con: Android SDK Platform 34 o
   superior, Build-Tools, Platform-Tools y el **NDK** (Side by side). Java 17 o superior.
2. Variables de entorno (ajusta las rutas a tu instalación y versión del NDK):
   ```bash
   export ANDROID_HOME="$HOME/Android/Sdk"
   export ANDROID_NDK_HOME="$ANDROID_HOME/ndk/<versión>"
   export JAVA_HOME="/ruta/al/jdk"
   ```
3. Targets de Rust:
   ```bash
   rustup target add aarch64-linux-android armv7-linux-androideabi x86_64-linux-android i686-linux-android
   ```
4. Compilar y probar:
   ```bash
   cd app
   dx serve --platform android                     # en un emulador o teléfono conectado por adb
   dx bundle --platform android --release --target aarch64-linux-android \
     --package-types apk --out-dir ../dist/android
   ```
   `dx` activa la feature `mobile` del crate y genera el proyecto Gradle. Sin
   `--package-types apk`, `dx bundle` genera un `.aab` (formato de Play Store). Sin
   `--target`, compila para la arquitectura de la máquina (en un PC x86_64 eso solo sirve
   en emulador). Sin firma, el `--release` produce un APK firmado con la llave de depuración.
5. Para un APK firmado (Play Store), agrega a `app/Dioxus.toml` la sección `[bundle.android]`
   con `jks_file`, `jks_password`, `key_alias` y `key_password`. **No subas el keystore ni las
   contraseñas al repositorio**: usa un archivo local fuera de git.

Identificador de la app: `com.blackdogsolutions.calculadoraapi`, `min_sdk = 24`
(Android 7.0).

## Notas sobre las normas

Este código implementa ecuaciones y procedimientos de normas con licencia; no reproduce su
texto. Para el texto, las tablas completas o dudas de interpretación, consulta la copia
licenciada en la biblioteca de normas del equipo y las fichas de la skill
normas-crudo-api-astm (`API-MPMS-11.1-2004.md`, `ASTM-D1298-24.md`).
