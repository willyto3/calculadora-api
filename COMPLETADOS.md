# Completados

Trabajo cerrado, lo más reciente primero. Lo que sigue abierto está en
[PENDIENTES.md](PENDIENTES.md) y las ideas, en [MEJORAS-FUTURAS.md](MEJORAS-FUTURAS.md).

Cada pull request agrega aquí una línea con lo que cerró. El detalle queda en el propio pull
request o en el commit. Fechas de los commits (UTC).

---

## Del 17 al 26 de diciembre de 2026

| Fecha | Qué quedó | Versión | Referencia |
|---|---|---|---|
| 27 dic | Capturas del CI con límite: cada una tiene 60 s y un segundo intento; si Chrome no responde, queda un aviso en la corrida y siguen las demás | — | PR 63 |
| 26 dic | Calculadora 15, Pérdidas por evaporación en techo fijo (MPMS 19.1, 2017, R2022): pérdida en reposo y de trabajo, tanque vertical u horizontal, aislado o con ciclos de calentamiento, producto volátil o no y venteos; las propiedades de MPMS 19.4 las escribe quien calcula; cada paso del ejemplo §5 da el valor impreso | 0.11.0 | PR 60 |
| 26 dic | Calculadora 14, Carga de crudo a camión (MPMS 18.2, 2016): GOV o GV, GSV y NSV con su incertidumbre, por niveles o con medidor, factores con su ±, qué pesa más en el ± del neto y comparación con un máximo; pasan en la pantalla los ejemplos 1 y 2 de §13.2 | 0.11.0 | PR 56 |
| 26 dic | Calculadora 13, Masa por presión hidrostática (HTG, MPMS 16.2, 1994, R2012): densidad con dos sensores o escrita, nivel, área equivalente, masa sobre y por debajo del sensor, techo flotante, masa aparente en aire y exactitud; pasan en la pantalla el ejemplo D.2 en Pa y en pulgadas de agua y la Tabla A-2 | 0.11.0 | PR 54 |
| 26 dic | Calculadora 12, Conciliación de oleoductos (MPMS 23.1, 2016): pérdida o ganancia de un periodo, suma acumulada y suma móvil, límites de control con las señales de §4.5, límites con rangos móviles para pocos factores de medidor y recta de mínimos cuadrados con correlación; pasan en la pantalla las Tablas 1, 2, A.1, A.2 y A.3 y la recta de A.2 | 0.11.0 | PR 62 |
| 26 dic | Calculadora 11, Aforo de tanques (MPMS 2.2A, 2019): intervalo de recalibración, circunferencia medida a interior, volumen por pulgada de cada anillo, cinta de trabajo, temperatura de la lámina e inclinación; pasan en la pantalla la Tabla A.2, el Anexo B (B.1.1 a B.1.8 y Tabla B.2) y los dos casos del Anexo D | 0.11.0 | PR 52 |
| 28 dic | La guía y las decisiones dicen que la cuenta `[team]` lleva este repo y la `[personal]` no lo toca, y que desde ese día los commits, las ramas, el código y los documentos no nombran al asistente ni llevan líneas de atribución | — | PR 74 |
| 27 dic | Pruebas de MPMS 13.2 en los casos de la revisión de la 0.10.0: t de Student al 99,7 % con forma cerrada (ν = 2), decreciente hasta la normal, límites por rango con tres MF y con n = 2, y en la pantalla el factor con dos MF (94,90097), n fuera de 2 a 10, un MF sin rango y una prueba de una sola corrida | — | PR 59 |
| 27 dic | Ficha de Play en inglés y portugués (nombre, descripción breve dentro de 80 caracteres y completa) y gráfico destacado en los dos idiomas; la ficha en español suma «Compartir» y las calculadoras que vienen | — | PR 58 |
| 27 dic | Medidor: vuelta del contador (IV = vuelta − MRo + MRc cuando el cierre es menor), con aviso si falta y su dato en los pasos. Probador: CTDW calculado con MPMS 11.4.1 §6.7 cuando el renglón trae tres números, con paso, nota y aviso fuera de 1 a 40 °C; la introducción dice que no cubre los de volumen pequeño con detectores externos | 0.10.10 | PR 57 |
| 27 dic | Web sin `'unsafe-eval'` en la política de contenido: historial, almacenamiento, foco, portapapeles, tema y título pasan por `app/src/puente.js`, que wasm-bindgen importa como módulo (en Android corre con `document::eval`); una prueba impide `document::eval` y `document::Title` fuera del puente | 0.10.9 | PR 61 |
| 27 dic | «Copiar enlace» y «Limpiar» al pie de las diez calculadoras (el enlace vuelve a dar los mismos datos en cada pantalla; en Android apunta a la web pública), web instalable (manifiesto e íconos) y aviso en tres idiomas cuando el navegador no tiene JavaScript; la prueba de Chrome en CI revisa que se pueda instalar y el aviso | 0.10.7 | PR 55 |
| 27 dic | Programa de línea de comandos de la skill de normas en el repo (`crates/api_cli`, lanzadores, `build_cli.sh` y `pack_skill.sh`), con sus pruebas y un trabajo de CI que lo compila para Linux y WebAssembly y lo deja en la rama `cli-build`. Revisado: el APK no pide el permiso DUMP (es la protección del receptor de androidx.profileinstaller) | — | PR 51 |
| 26 dic | Web sin conexión: service worker con una copia por versión (la página por la red primero, los archivos desde la copia), que borra la copia anterior al activarse; registrado con un script que entra en la CSP por su huella; prueba en CI con el servidor apagado y con una versión nueva | 0.10.6 | PR 50 |
| 26 dic | Pasos del cálculo en Probador, Estadística y Medición marina (todos los modos), con sección, datos, resultado sin redondear y «Copiar pasos»; cada paso redondeado da lo que imprime la norma | 0.10.5 | PR 49 |
| 26 dic | Puntos bajos de la revisión de la 0.10.0 (código): cada error ligado a su campo y región viva corta con el resultado; barra del resultado con IntersectionObserver y ARIA del menú «Más»; aviso de enlace que se puede cerrar; campo vacío distinto de texto ilegible; valores de los mensajes de rango redondeados; título de la página por calculadora; «Copiado» que se borra al cambiar los datos; Volver a la pantalla del enlace con `ayuda=1`; textos en inglés y portugués sin español, tuteo parejo y mensajes propios de cada modo en Estadística y VEF; Ayuda de Android con su alcance; Tipo A sin «inf» con promedio cero; pared del probador más gruesa que el tubo, etanol con presión absurda y agua fuera de 0 a 100 °C como error; etanol con volumen 0; sin «-0,00»; IMF de la repetibilidad a 6 decimales; temperatura del medidor pedida si solo hay presión; enlaces sin `ut` con la unidad de la base de la densidad; valor que llega de Gravedad API con el separador del idioma; redondeo de 11.3.3 y 11.3.4 por la regla anotada; pasos del Medidor que dicen por qué CTL o CPL van en 1; aviso de presión negativa tomada como 0; «Sin redondear» del Probador con el valor antes de redondear; tablas de Tanque, Agua y etanol apiladas por debajo de 380 px y unidad entera en su fila; prueba del emulador que toca por texto y falla sin 32,0 °API; README, guía y decisiones al día; descripción de la web con las diez calculadoras; borrador de la política de privacidad | 0.10.4 | PR 48 |
| 26 dic | Compartir en Android (Gravedad API y VCF): imagen con la gota, los datos, el resultado con sus unidades, la norma con su tabla y la fecha, más una línea de texto con el resultado, por el menú de compartir del teléfono | 0.10.3 | PR 47 |
| 25 dic | CI más seguro: cada acción fijada a su identificador exacto, escritura en el repo solo en los trabajos que publican, secretos de firma solo en los que firman, APK de prueba firmados sin llave guardada en caché, APK sin modo depurable y biblioteca sin información de depuración, límites de tiempo y de corridas simultáneas, y política de contenido (CSP) en la web | 0.10.2 | PR 46 |
| 25 dic | Accesibilidad y velocidad medidas en CI con axe, Lighthouse, teclado, zoom al 200 %, 320 px y movimiento reducido (`tools/medir_accesibilidad.mjs`, antes y después): axe pasa de 4 reglas con fallas a ninguna (desplegables de Tanque y de unidad con nombre, encabezado de unidades en Conversiones, Ayuda como contenido principal); ícono de la pestaña (quita el 404 de la consola); menú «Más» con desplazamiento en teléfono horizontal | 0.10.1 | PR 44 |
| 25 dic | Arreglos de la revisión de la 0.10.0 (el crítico, los 5 altos y 13 de los 14 medios): rótulos de la cuña de 17.4 como en la norma, con pruebas que siguen los rótulos; veredicto del BPV con ida, vuelta, viaje y 3 corridas; t de Student con dos MF; U y u_c con cifras significativas; datos imposibles rechazados; enlaces con datos malos sin calcular; aviso de cómo se leyó una cantidad como «10,000»; GOV negativo; unidad de densidad que no va con la base; recarga tras un enlace; cambio de base, escala o unidad; pasos del Medidor con hidrómetro; «Copiar pasos» de Gravedad API con datos; teclado con signo en el iPhone; Atrás en Android 16 | 0.10.1 | PR 45 |
| 24 dic | Calculadora 10, Medición marina: VEF por el método primario y el alterno de Dixon (MPMS 17.9) y cuña de OBQ y ROB con la fórmula simplificada (MPMS 17.4); pasan en la pantalla los Anexos A y F de 17.9 y A.3.1 y C.3 de 17.4 | 0.10.0 | PR 42 |
| 24 dic | Calculadora 9, Estadística: límites de control de factores de medidor (MPMS 13.2: XmR, rango de las corridas y factores de prueba) e incertidumbre (MPMS 13.3: Tipo A, por rango, combinada y expandida); pasan en la pantalla los ejemplos 1 y 2 de §5.5.5.4 y el Anexo B.1 | 0.10.0 | PR 41 |
| 24 dic | Calculadora 8, Probador: volumen base por extracción de agua (MPMS 12.2.4), pasada y BPV con repetibilidad; pasan los ejemplos 1 y 2 de §13 en la pantalla | 0.10.0 | PR 40 |
| 24 dic | Barra de pestañas con botón «Más»: fijas Gravedad API, VCF y Densidad en línea, más la abierta; el resto en un menú con el nombre y la norma de cada una, que se usa con teclado | 0.9.3 | PR 39 |
| 24 dic | Núcleo: fórmula de cuña para OBQ y ROB (API MPMS 17.4, Anexo C) y la simplificada (C.3). Pasan A.3.1 (132,12 bbl en cadena; la norma imprime 131,98 con redondeos intermedios) y C.3. Sin pantalla todavía | 0.9.2 | PR 38 |
| 24 dic | Núcleo: factor de experiencia del buque (API MPMS 17.9) por el método primario (banda de ±0,30 %) y el alterno (Dixon al 90 %). Pasan los Anexos A, B y F. Sin pantalla todavía | 0.9.2 | PR 37 |
| 24 dic | Núcleo: incertidumbre de medición (API MPMS 13.3): estándar normal, rectangular, triangular, Tipo A y por rango, combinada con grupos correlacionados y expandida. Pasan los ejemplos 1 a 3 de §5.5.5.4 y el Anexo B.1. Sin pantalla todavía | 0.9.2 | PR 36 |
| 24 dic | Núcleo: límites de control de los factores de medidor (API MPMS 13.2, Anexo C) por desviación estándar, por rango de las corridas y con gráfico XmR. Pasa el factor de Student del Anexo C; las Tablas C.4 a C.6 se comprobaron con los datos de la Tabla 3 fuera del repositorio. Sin pantalla todavía | 0.9.2 | PR 35 |
| 24 dic | Núcleo: volumen base de un probador por extracción de agua (API MPMS 12.2.4): llenados, pasadas, CPS y CPL del agua, rango y BPV. Pasan los ejemplos 1 y 2 de §13. Sin pantalla todavía | 0.9.2 | PR 34 |
| 24 dic | Medidor: prueba del medidor (MPMS 12.2 §9.5, §10.5 y §12) con probador de detectores internos, desplazador cautivo, doble pared o tanque y con medidor maestro; factor compuesto (CMF, CPL = 1), medidor compensado (CTL o CPL = 1) y lectura de hidrómetro en el tiquete. Pasan los tiquetes D.2, D.3 y D.4, las pruebas E.1, E.2 y E.4, y la E.3 en lo que la figura es coherente | 0.9.2 | PR 33 |
| 24 dic | Núcleo con la norma de cada cálculo en un solo lugar: regla de redondeo por norma, cita (norma y sección) de cada resultado y de cada límite; Tanque y Medidor dicen qué límite de MPMS 11.1 se pasó y su sección | 0.9.2 | PR 32 |
| 24 dic | Gravedad API: hidrómetro con la escala referida a otra temperatura (ASTM D1298 §10.5, Ec. 10). Densidad en línea: reporte de ASTM D4052 §14 con cuatro cifras significativas | 0.9.1 | PR 31 |
| 24 dic | Calculadora 7, Medidor: tiquete de medición con MPMS 12.2 (método discreto, Tablas 7 y 8) y repetibilidad de la prueba por rango fijo (§12.3); pasan el tiquete D.1, la Tabla B.1 y las Tablas F.1 y F.2 | 0.9.0 | PR 30 |
| 24 dic | Tanque: cisterna de buque (MPMS 12.1.1 §9.3, Ec. 4: trimado o escora, sin CTSh ni techo) y ajuste del techo flotante desde la °API de referencia de la tabla (Anexo C.1); pasan los ejemplos A.4 y C.1 | 0.8.6 | PR 29 |
| 23 dic | «Novedades» en la Ayuda: lo nuevo de cada versión para quien usa la app, en los tres idiomas; en Android sin las calculadoras inactivas | 0.8.5 | PR 28 |
| 23 dic | Gravedad API: el botón «Calcular VCF con este resultado» baja entre el subgrupo y «Otras densidades» | 0.8.4 | PR 27 |
| 23 dic | Vista compacta en el teléfono (campos de 44 px, menos aire, °F/°C en la fila de las temperaturas), tipo de lectura y grupo en una fila donde caben, y barra del resultado que se abre para ver también la DR 60/60 °F | 0.8.3 | PR 26 |
| 23 dic | App de Android con solo Gravedad API y VCF activas; las demás como «Próximamente». Ficha y gráfico de Play anuncian solo esas dos | 0.8.2 | PR 25 |
| 23 dic | Lo escrito se conserva al recargar (en la pestaña), pantalla de carga mientras baja la app y la publicación reintenta sola si GitHub no encuentra el artefacto | 0.8.1 | PR 24 |
| 23 dic | Calculadora 6, Agua y etanol: agua (MPMS 11.4.1, con CTDW), etanol combustible (11.3.3) y mezclas gasolina-etanol (11.3.4, escenario 4), con los ejemplos de cada norma | 0.8.0 | PR 23 |
| 23 dic | Al recargar la página, la app se queda en la calculadora abierta y Atrás sigue volviendo al inicio | 0.7.2 | PR 22 |
| 23 dic | Logo con solo la gota, sin el texto «API Gravity ASTM D 1298», en la web, el ícono de Android y las imágenes de Play | 0.7.1 | PR 21 |
| 23 dic | Calculadora 5, Tanque en tierra (MPMS 12.1.1): CTSh, techo flotante, GSV, NSV y peso o masa, con el ejemplo A.3 y los anexos B y C.2 | 0.7.0 | PR 20 |
| 23 dic | Unidades completas en tableta y computador: el desplegable toma el ancho de su opción más larga | 0.6.3 | PR 18 |
| 22 dic | VCF: la base del volumen sigue a la densidad base y el grupo muestra la tabla exacta (6, 24, 54 o 60); sin tabla, solo el nombre del grupo | 0.6.2 | PR 17 |
| 22 dic | Masa y volumen (API MPMS 11.5) en Conversiones, con los ejemplos de 11.5.1 y 11.5.3; encabezado IPTS-68 con §11.1.5.2 | 0.6.2 | PR 15 |
| 22 dic | Pantalla de inicio en el teléfono (una tarjeta por calculadora, botón Inicio y Atrás al inicio); en computador siguen las pestañas | 0.6.1 | PR 13 |
| 22 dic | Calculadora 4, Conversiones: unidades de MPMS 11.1 §11.1.5.1 y paso a IPTS-68 (§11.1.5.3) | 0.6.0 | PR 11 |
| 22 dic | Sección Autor con el texto aprobado y solo el enlace a willycorzo.com; `?ayuda=1` abre la ayuda | 0.5.6 | PR 7 |
| 22 dic | Pasos del cálculo educativos en VCF y Densidad en línea (sección, datos y resultado sin redondear) y botón «Copiar pasos» para Excel en las tres pantallas. Intermedios iguales a los ejemplos de §11.1.6.1 y §11.1.7.1 | 0.5.6 | PR 9 |
| 22 dic | Aviso de zona ampliada de MPMS 11.1 §11.1.2.3 (CTL de las figuras, CPL del apéndice B), sin bloquear | 0.5.5 | PR 5 |
| 22 dic | Densidad en línea con condición del medidor (tipos 3 y 3M), nota de presión de vapor, resultados con «@», volumen a la base en VCF y Densidad en línea y densidad a t y P. Pasan los 90 ejemplos de §11.1.6 y §11.1.7 con los valores de la adenda 2 | 0.5.4 | PR 3 |
| 22 dic | Guía del repo, listas de trabajo y registro de decisiones, para seguir el proyecto desde cualquier sesión | — | PR 1 |
| 22 dic | Tema con iconos (pantalla, sol y luna) en el encabezado y en Ayuda, con nombre visible en el teléfono | 0.5.3 | `3afb6b3` |
| 22 dic | En Gravedad API, el aviso de temperaturas va justo debajo de las temperaturas | 0.5.2 | `c30e948` |
| 22 dic | En el teléfono la pestaña activa queda a la vista | 0.5.1 | `b3ec638` |
| 22 dic | Calculadora 3, Densidad en línea (MPMS 11.1 Tipos 2 y 2M, también D4052). Coincide con §11.1.6.2 ej. 1, 3 y 4 y §11.1.7.2 ej. 1, 2 y 4; el ej. 10 da error de rango | 0.5.0 | `2669a5a` |
| 21 dic | Computador: controles de 40 px, cabe sin desplazamiento a 1366 × 650, idioma y tema en el encabezado | 0.4.5 | `b58c04e`, `1ca41ac` |
| 21 dic | Botón que envía el resultado de Gravedad API al VCF, nombre exacto de la tabla y Gravedad API solo con hidrómetro de vidrio | 0.4.4 | `cd90e6e` |
| 21 dic | Gravedad API y VCF en dos pantallas con pestañas | 0.4.0 a 0.4.3 | `187a43b` a `bfe44e0` |
| 21 dic | Tres columnas en pantallas anchas y orden lectura, VCF y resultado | 0.3.8, 0.3.9 | `b4b13ce`, `113dbd3` |
| 21 dic | Promedio de temperaturas redondeado a 0,1 (D1298-24 §10.1) | 0.3.8 | `635afa7` |
| 21 dic | ρ60 recortado en el límite del grupo da error de rango (MPMS 11.1 §11.1.6.2 pasos 6 y 7). La web carga los datos desde la dirección | 0.3.6, 0.3.7 | `4e1dabd`, `faf4a20` |
| 21 dic | Publicación en GitHub Pages | — | `f7de0d8`, `492872f` |
| 21 dic | Sección «Autor» en Ayuda | 0.3.3 a 0.3.5 | `85f29c1`, `18cc6ad` |
| 20 dic | Firma estable de los APK de prueba, barra de resultado fija, pantalla de Ayuda y una sola pantalla de carga | 0.2.0 a 0.3.2 | `aa4d24a` a `7f514c2` |
| 20 dic | Guía de diseño de Black Dog Solutions, diseño compacto en el teléfono e idioma del equipo | — | `0721b3b`, `1792ed9` |
| 20 dic | Inglés y portugués; modo oscuro del equipo también en Android | — | `4ebfe0e`, `530bf15` |
| 20 dic | AAB para Google Play en CI, recursos de la ficha de Play y jobs de Android solo a mano | — | `dc45cad`, `294682b`, `04d65f4` |
| 19 dic | Logo, ícono de Android, pantalla de carga y prueba en el emulador (Android 16) | — | `2f8ab51` a `1c54a43` |
| 18 dic | Certificado del termómetro, temperatura inicial y final, espacio para el logo, D1298 primero y cuadrícula de lectura | — | `8265366` a `4e38295` |
| 18 dic | Web compilada en CI, con `dx` igual a Dioxus 0.7.10, y rama `web-build` | — | `6a897ab`, `7c04e4a` |
| 17 dic | Primera versión: núcleo D1298-24 §10 y MPMS 11.1-2004, app Dioxus y CI | 0.1.0 | `baa7ae4` |
