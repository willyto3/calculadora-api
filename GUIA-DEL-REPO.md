# Guía del repo — Calculadora API

Lo propio de este repo: cómo se trabaja, dónde está cada cosa y cómo se publica. Lo técnico
(normas, estructura, compilación, enlaces) está en el [`README.md`](./README.md); el producto, en
[`PRODUCT.md`](./PRODUCT.md), y el diseño, en [`DESIGN.md`](./DESIGN.md). El trabajo abierto está en
[`PENDIENTES.md`](./PENDIENTES.md), las ideas en [`MEJORAS-FUTURAS.md`](./MEJORAS-FUTURAS.md), lo
cerrado en [`COMPLETADOS.md`](./COMPLETADOS.md) y las decisiones en
[`docs/decisiones.md`](./docs/decisiones.md).

## Para seguir desde cualquier sesión

Willy trabaja desde dos cuentas, `[personal]` y `[team]`. Desde el 28 de diciembre de 2026, la
cuenta `[team]` lleva este repo y la `[personal]` no lo toca. Se trabaja a veces sin el chat donde nació,
así que este repo tiene que bastar para retomarlo: lo que no esté aquí no lo sabe la otra sesión.

- **Al empezar:** leer esta guía, `docs/decisiones.md` y `PENDIENTES.md`, traer `main` al día y
  revisar los issues y pull requests abiertos. No basta con lo que recuerde el chat.
- **Listas:** cada punto está en una sola. En `PENDIENTES.md`, lo que está en curso, lo que
  espera una decisión de Willy y lo que falta comprobar; en `MEJORAS-FUTURAS.md`, las ideas que no
  urgen; en `COMPLETADOS.md`, lo cerrado.
- **Tareas:** antes de empezar un punto, abrir un issue asignado a quien lo hace, para no repetir
  trabajo. El issue lleva solo el título y el enlace a la lista, sin copiar el detalle, y lo cierra el
  pull request.
- **Punto tomado:** un issue o pull request abierto quiere decir que ese punto ya se está trabajando en
  otra conversación. No se empieza de nuevo.
- **Las dos cuentas de Willy:** usan el mismo usuario de GitHub, así que la asignación no dice cuál
  trabaja el punto. Como la cuenta `[team]` lleva el repo, el título del issue empieza por `[team]`.
- **Cambios:** en una rama corta desde `main` y con pull request. Las aprobaciones las hace Willy:
  nada se une sin su visto bueno. Nadie hace push directo a `main`: ese push publica la web.
- **Al terminar:** en el mismo pull request, pasar el punto de su lista a `COMPLETADOS.md`, anotar
  en `docs/decisiones.md` lo que la otra sesión deba saber y actualizar el `README.md` si cambió algo
  de lo que describe.
- **Novedades de la app:** si el cambio se ve en la app, el mismo pull request agrega su línea al
  principio de `app/src/news.rs`, en español, inglés y portugués, escrita para quien usa la app (qué
  cambió para él, sin detalles técnicos). Se marca si es solo de la web o solo de Android y, si habla
  de una calculadora, cuál: en Android no se anuncian las calculadoras que aún no están activas.
  `COMPLETADOS.md` sigue siendo el registro por pull request.

## Qué va en el repo y qué en Drive

- **En el repo:** el código, sus pruebas, la guía, las listas de trabajo, las decisiones y lo
  público de la ficha de Play (`play/`). Es la única copia: no se duplica en Drive.
- **En la carpeta de Drive «Calculadora API»,** dentro de «02 Black Dog Solutions»: lo que no va
  en un repo público o que el repo no guarda, con un `LEEME.md` que dice qué es cada archivo. Hoy:
  el APK vigente para teléfono y para emulador, la hoja de ruta con el análisis de licencias de las
  normas y la calculadora anterior en Python, que solo sirve para la prueba cruzada
  (`tools/cross_check.py`). Al publicar una versión se reemplaza el APK de esa carpeta.
- **En ninguno de los dos:** llaves de firma y contraseñas. La llave de subida de Play va solo en
  los secretos de Actions.
- Si la carpeta de Drive no está disponible en la sesión, decirlo antes de tocar algo que dependa
  de ella.

## Normas y cálculos

- Cada cálculo sale de una norma: ASTM D1298-24 (API MPMS 9.1) y API MPMS 11.1-2004 por ahora. Se
  cita la norma y la sección (por ejemplo «MPMS 11.1-2004 §11.1.6.2») en el código, en la pantalla
  y en los pull requests. Las unidades van en todo resultado.
- No se inventan coeficientes, constantes ni valores de tablas. Si falta un dato de la norma, se
  dice y se pide el documento.
- Todo cálculo nuevo entra con pruebas en `crates/api_core/tests/norm_examples.rs` que usan los
  ejemplos publicados en la norma, y el pull request dice con cuáles coincide.
- Los supuestos y redondeos se escriben donde se ven: en «Pasos del cálculo», en Ayuda y en el
  `README.md`.
- Las normas tienen licencia. El código implementa sus ecuaciones pero **no copia su texto ni sus
  tablas completas**, y los PDF no entran al repo.

## Lo que no va en el repo

El repo es público: no subir claves, keystores ni contraseñas (la llave de subida de Play va en los
secretos de Actions), datos de clientes, texto de las normas, datos personales ni documentos
internos. Las capturas, APK y pruebas de cada versión se descargan de las ramas de CI; no se
versionan en `main`.

## Ramas y commits

- `main` es producción: con cada push, CI publica la web en GitHub Pages y deja copias en las ramas
  `web-build` y `android-build`. Los cambios van en una rama corta (`feat/`, `fix/`, `docs/`) y se
  unen desde el pull request cuando Willy lo aprueba.
- Commits en inglés, en imperativo y con la versión cuando cambia (`…; version 0.5.3`). Autor: Willy
  Corzo Lubo con el correo noreply de GitHub. Comentarios y documentación en español.
- Desde el 28 de diciembre de 2026, ni los commits, ni las ramas, ni el código, ni los documentos
  nombran al asistente que ayuda a escribirlos, y los commits no llevan líneas de atribución
  (`Co-Authored-By`). El historial anterior se deja como está.
- La versión está en `Cargo.toml` (`[workspace.package] version`): el APK toma de ahí
  `versionName`, y `versionCode` sube con cada ejecución de CI, siempre. Antes de la 1.0 la versión
  sube despacio:
  - el segundo número sube solo con una calculadora nueva (Probador, Estadística y Medición
    marina subieron juntas a la 0.10.0; GLP y LGN, cuando se haga, será la siguiente);
  - todo lo demás sube el tercero, que puede pasar de 9 (0.6.10);
  - los cambios que se publican juntos comparten una sola versión;
  - la 1.0.0 queda para la salida en Google Play;
  - lo ya publicado no se renumera.

## Cómo se publica una versión

1. Push a `main` (vía pull request): corren pruebas, web y Pages. Las capturas de la web quedan en
   la carpeta `capturas/` de la rama `web-build`.
2. Para Android, correr el flujo a mano (*Run workflow* en Actions, o
   `gh api -X POST repos/willyto3/calculadora-api/actions/workflows/ci.yml/dispatches -f ref=main`):
   arma el APK de arm64 (rama `android-build`), lo prueba en el emulador (rama `android-emulator`,
   con capturas, `notas.txt` y `errores.txt`) y arma el AAB de Play (rama `play-build`).
3. Revisar que `errores.txt` esté vacío, que `notas.txt` diga que Atrás funciona en cada pantalla y
   que la firma del APK sea la misma de la versión anterior (si cambia, el teléfono pide
   desinstalar).
4. Si un job falla por la red (por ejemplo, un 429 de Maven Central), se vuelven a correr solo los
   jobs fallidos.

Los APK de prueba se firman con la llave de subida si están sus secretos. Sin ellos, cada corrida
crea una llave que no se guarda: ese APK no se instala encima del anterior, hay que desinstalar
primero. Con la llave de subida cargada, todos llevan la misma firma y se instalan encima.

Cada acción de `ci.yml` va fijada a su identificador exacto, con la versión en un comentario. Las
versiones nuevas las propone Dependabot (ver abajo). Para actualizar una a mano, se busca el
identificador de la etiqueta nueva (`git ls-remote` del repositorio de la acción) y se cambia en
todos los lugares donde aparece. Solo los trabajos que publican en ramas
o en Pages tienen permiso de escritura, y no compilan nada.

Además de Pages, hay una copia privada de la web en una página de la cuenta `[team]`. No se
actualiza sola: se rehace desde la rama `web-build` cuando Willy lo pide.

## Librerías y acciones al día

Dependabot (`.github/dependabot.yml`) revisa cada lunes a las 7:00, hora de Bogotá, las librerías de
Rust y las acciones de `ci.yml`, y abre pull requests. Se unen como cualquier otro: con las pruebas en
verde y el visto bueno de Willy.

- Las versiones menores y los parches llegan agrupados. Cada versión mayor llega en su propio pull
  request.
- **Dioxus** y lo que va atado a su versión llegan juntos y aparte. En esa misma rama se cambia
  `DIOXUS_CLI_VERSION` en `ci.yml`, porque `dx` tiene que ser de la misma versión que el crate.
- Las pruebas de un pull request no arman Android. Si cambia una librería que usa la app de Android, se
  corre el flujo a mano en esa rama antes de unir.

## Cómo sumar una calculadora

Una pantalla por calculadora, con su pestaña arriba (ver el orden en `docs/decisiones.md`):

1. El cálculo en `crates/api_core` (un módulo por norma), con sus pruebas de la norma.
2. La variante en `form::Screen` (`app/src/form.rs`), su formulario y sus parámetros de enlace.
3. La pestaña en `NavBar` y la pantalla en `app/src/main.rs`; los textos en los tres idiomas en
   `app/src/i18n.rs`.
4. Capturas en CI (`.github/workflows/ci.yml`) y el toque en `scripts/emulator-smoke.sh`.
5. Comprobar que cabe sin desplazamiento a 1366 × 650 en computador y que en el teléfono la pestaña
   activa queda a la vista.
6. Su ejemplo en la guía de estudio (`docs/guia-de-estudio/`), con datos propios. Lo revisa
   `app/src/guide_tests.rs`.
