# Decisiones

Lo que ya se decidió y sigue vigente, para que cualquier sesión parta de lo mismo. El trabajo
abierto está en [`PENDIENTES.md`](../PENDIENTES.md).

## Cómo anotar una decisión

Una fila por decisión, la más reciente arriba, en el mismo pull request que la aplica. Si una
decisión cambia, se agrega la nueva y en la anterior se escribe «reemplazada por» y la fecha. El
motivo se anota solo si consta; si no, se deja «no consta». «Willy» en Referencia quiere decir que
la decidió él en la conversación.

## Producto y plataforma

| Fecha | Decisión | Motivo | Referencia |
|---|---|---|---|
| 2026-12-22 | Versiones antes de la 1.0: el segundo número sube solo con una calculadora nueva (0.7.0 GLP y LGN, 0.8.0 agua y etanol); lo demás sube el tercero, que puede pasar de 9; los cambios publicados juntos comparten versión; la 1.0.0 es la salida en Google Play. Lo publicado no se renumera y el `versionCode` sigue subiendo | Las versiones subían tan rápido que se acababan los números antes de la 1.0 | Willy (pidió que suban más despacio) |
| 2026-12-21 | Una sola app que crece por módulos con los cálculos de las normas API, gratuita y de estudio, para publicar en Google Play | Que haga «todos los cálculos de API» que presentan las normas | Willy |
| 2026-12-21 | Se sigue con Rust. La comparación de VCF con Rattle y Python dio el mismo CTPL a 5 decimales; Rattle se vuelve a probar cuando esté más avanzado | Rattle aún no demostraba nada propio | Willy |
| 2026-12-21 | La web pública va en GitHub Pages | Willy la eligió entre las opciones de publicación | Willy, `f7de0d8` |
| 2026-12-20 | El repo es público | Minutos de Actions gratis | Willy |
| 2026-12-20 | Español, inglés y portugués; abre en el idioma del equipo y se cambia en la app. Claro u oscuro según el equipo, con opción en la app | No consta | Willy, `4ebfe0e`, `1792ed9` |
| 2026-12-20 | Los jobs de Android, emulador y Play corren solo a mano o con una etiqueta `v*` | Ahorrar minutos de Actions | `04d65f4` |
| 2026-12-20 | Los APK de prueba se firman con una llave creada por CI y guardada en la caché de Actions, una por arquitectura | Que cada APK se instale encima del anterior sin desinstalar | `7f514c2` |
| 2026-12-20 | Sigue la Guía de diseño de Black Dog Solutions en modo Operar (ver `DESIGN.md`) | No consta | `0721b3b` |
| 2026-12-18 | `dx` (Dioxus CLI) va en la misma versión que el crate `dioxus` del `Cargo.lock`: hoy 0.7.10 | Con versiones distintas `dx` no compila la web | `6a897ab` |
| 2026-12-18 | Se compila en GitHub Actions | En el entorno de trabajo no se pueden instalar los targets de Rust ni el SDK de Android | Willy |
| 2026-12-17 | Todo en Rust: núcleo de cálculo sin dependencias (`api_core`) y app en Dioxus 0.7 para web (WASM) y Android | Willy quería probar Rust y una sola base para web y Android | Willy, `baa7ae4` |

## Calculadoras y pantallas

| Fecha | Decisión | Motivo | Referencia |
|---|---|---|---|
| 2026-12-24 | API MPMS 12.2.4 en el núcleo, sin pantalla: el CTDW es dato (la norma lo toma de MPMS 11.2.3) y la mitad se redondea hacia arriba (§7.1). Las pantallas de los módulos nuevos esperan la decisión de la barra de pestañas | Pedido: módulos de MEJORAS-FUTURAS.md con ejemplos en la biblioteca | Decisión mía dentro de «continuas después con lo que más puedas» (Willy, 24 dic); se puede cambiar |
| 2026-12-24 | Prueba del medidor en Medidor: una corrida o los promedios (método de datos promedio, Ec. 23) y, aparte, el promedio de los IMF (factor intermedio); acero con los valores por defecto de las Tablas 5 y 6, que se pueden reemplazar; densidad de la prueba en kg/m³ a la base (RHOb), como en las figuras. Con medidor maestro el acero no entra. Las figuras tienen erratas: en E.2, la corrida 5 da un IMF 1×10⁻⁶ distinto (sus CTLp y CTLm no salen de su densidad); en E.3 los pulsos cambian entre tablas y el CPLm no sale de MPMS 11.1, así que solo se comprueban CTSp, CTLp, GSVp, IVm y CTLm. El método continuo queda sin ejemplo comprobable | Pedido: completar 12.2 con los ejemplos D.2 a E.4 | Decisión mía dentro de «continuas después con lo que más puedas» (Willy, 24 dic); se puede cambiar |
| 2026-12-24 | `api_core::norm` reúne el nombre y la edición de cada norma, su regla de redondeo (mitad al par en 11.1; mitad hacia arriba en 11.4.1, 11.5, 12.1.1 y 12.2; 11.3.3 y 11.3.4 como 11.1, supuesto porque no lo dicen) y la cita de cada resultado (`Cited`) y de cada límite de rango (`RangeError::cite`). Los redondeos de 12.1.1 y 12.2 pasan por ahí y dan los mismos números: todas las pruebas con ejemplos siguen igual. Tanque y Medidor muestran ahora el límite de MPMS 11.1 que se pasó, con su valor y su sección, en lugar del aviso general | Pedido: redondeo por norma, error con norma y sección, cita en cada resultado | Decisión mía dentro de «continuas después con lo que más puedas» (Willy, 24 dic); se puede cambiar |
| 2026-12-24 | La Ec. 10 de D1298 (§10.5) entra como «Referencia de la escala del hidrómetro» en las correcciones de Gravedad API, solo con lecturas en kg/m³, aplicada a la lectura ya corregida por menisco y certificado y antes del HYC. Se usa como está impresa (el término cuadrático restando dentro del corchete, como anota la traducción). La norma no trae ejemplo numérico: se prueba la ecuación y el orden | §10.5 dice «corregir la lectura de su escala»; el HYC es de la escala de la base | Decisión mía dentro de «avanza lo más que puedas» (Willy, 24 dic); se puede cambiar |
| 2026-12-24 | El reporte de D4052 (§14) en Densidad en línea va en un bloque plegado, solo sin presión ni medidor: densidad medida y a la base y DR con 4 cifras significativas, mitad hacia arriba, y °API a 0,1. No cambia el resultado principal (0,1 kg/m³, que da lo mismo entre 100 y 999,9 kg/m³) | D4052 es de laboratorio, a presión atmosférica | Decisión mía; se puede cambiar |
| 2026-12-24 | Medidor (MPMS 12.2) como calculadora 7, solo en la web (en Android, «Próximamente»): tiquete por el método discreto, con IV escrito o lecturas, densidad de la base u observada (sin corrección del vidrio: la de un hidrómetro se corrige antes en Gravedad API), y la repetibilidad por rango fijo. Quedan fuera el método continuo, el CMF, los medidores compensados, el CTS y CPS del probador y el cálculo de IMF por corrida | Lo que se puede comprobar con ejemplos de la norma en texto (D.1, B.1, F.1 y F.2); D.2 a D.4 y E.1 a E.4 son figuras | Decisión mía dentro de «avanza lo más que puedas» (Willy, 24 dic); se puede cambiar |
| 2026-12-24 | El ejemplo D.1 de 12.2 se prueba con las tablas de productos y sin corrección del vidrio: solo así da sus números (849,139 kg/m³, GSV 15 793,202 m³), aunque se titula crudo con hidrómetro | Nota de la ficha API-MPMS-12.2-2021 | Ficha |
| 2026-12-24 | El buque va en la misma pantalla Tanque, con «Medición en: Tanque en tierra / Buque». En buque se esconden la pared y el techo (§9.2.3.7) y se pide la corrección de trimado o escora en volumen, ya leída de las tablas del buque; la app no calcula la cuña ni la escora desde los calados | La secuencia de §9.3 es la de tierra sin CTSh ni techo; la corrección sale de las tablas propias de cada buque | Decisión mía dentro de «avanza lo más que puedas» (Willy, 24 dic); se puede cambiar |
| 2026-12-24 | En el ejemplo A.4 la prueba sigue el GOV que imprime la norma (34 940,13 bbl) y da GSV 34 471,58; el GSV impreso (34 471,48) sale de 34 940,03, errata ya anotada en la ficha | Que el ejemplo se compruebe con su propia cadena de datos | Ficha API-MPMS-12.1.1-2019 |
| 2026-12-24 | FRA desde la °API de referencia (Anexo C.1): la °API observada sale de ρ60 × CTPL a la temperatura del tanque (MPMS 11.1-2004), redondeada a 0,1 como la leería la tabla; FRA = −(°API obs − °API ref) × bbl por °API. Solo con base 60 °F, la única que trae el ejemplo | El ejemplo usó la Tabla 5A de 1980; con 11.1-2004 da la misma 42,4 °API y el mismo −181,97 bbl | Decisión mía; se puede cambiar |
| 2026-12-22 | El α60 medido (MPMS 11.1 §11.1.5.2) y el VCF con α60 dado (tablas C) pasan juntos a mejoras futuras | Para crudo la diferencia con el grupo queda dentro de la precisión de la norma (ejemplo de §11.1.5.2 a 104 °F: CTL 0,98023 contra 0,97995; §11.1.4: ±0,05 % a 100 °F); sirve para productos puros o por acuerdo entre las partes (§11.1.2.4.4) | Willy |
| 2026-12-22 | GLP y LGN (MPMS 11.2.2, 11.2.4 y 11.2.5) pasa al final de la lista de calculadoras | 11.2.4 necesita su Tabla 2 de coeficientes entera y 11.2.5 su Tabla 1, y el repo es público; falta saber si API pide permiso para eso | Willy |
| 2026-12-23 | Tanque en tierra (MPMS 12.1.1) como calculadora 5, con bases 60 °F, 15 °C y 20 °C; buque y el FRA desde la API de referencia (C.1) después | Willy eligió tanque y aprobó la lista de entradas y resultados, con 20 °C incluida | Willy |
| 2026-12-23 | Tanque: CTSh, TSh y CSW con mitad hacia arriba (§6.2); el CTPL con el redondeo de MPMS 11.1; volúmenes en cadena sin redondear (§14.2) y factores de masa con los decimales de la Tabla 6, como el ejemplo A.3 | Así salen A.3 y el script; §6.2 pide «5 o más sube» | Claude |
| 2026-12-23 | Tanque a 20 °C: peso y masa con la masa del volumen llevado a 15 °C (densidad a 20 °C de MPMS 11.1); el material usa la Tabla D.1 (acero al carbono 0,0000112/°C, aunque la Tabla B.2 se hizo con 0,00001116) | La norma solo da la densidad en aire a 15 °C (Ec. 14) | Claude |
| 2026-12-23 | Anexo C.2: se prueba la cuenta correcta (−4270,06 bbl), no la que imprime el ejemplo (−4269,89) | Con los datos del propio ejemplo, 1 215 000 / (6,858 × 0,98786) = 179 342,57 gal | Claude |
| 2026-12-22 | En VCF la base del volumen sigue a la densidad base (60 °F para °API, DR y kg/m³ a 60 °F; 15 o 20 °C para las métricas), salvo que se elija a mano o venga en el enlace; así el grupo muestra la tabla exacta | Willy vio que el grupo seguía saliendo con «tablas A, B y D» | Willy |
| 2026-12-22 | MPMS 11.5 va dentro de Conversiones, en una tarjeta «Masa y volumen»: parte de °API o DR a 60 °F (11.5.1 y 11.5.2) o de kg/m³ a 15 °C (11.5.3), con el VCF de MPMS 11.1 del grupo (tablas 6 o 54). Masas en vacío o en aire; bbl y gal a 60 °F, m³ y L a 15 °C. Cálculo sin redondear y reporte con la tabla 1 de 11.5.1, mitad hacia arriba (§5.2); el kg, que no está en la tabla, a 0,1 kg como la libra. En aire, cada volumen usa la densidad en aire de su base (11.5.1 a 60 °F, 11.5.3 a 15 °C) | Orden acordado de las calculadoras: Conversiones lleva 11.5 y las unidades básicas en una sola pantalla. Pasan los ejemplos de 11.5.1 (58,61 °API) y 11.5.3 (743,57 kg/m³) | Willy (alcance), Claude (detalle) |
| 2026-12-22 | En el teléfono (menos de 900 px) la app abre en un inicio con una tarjeta por calculadora (ícono, nombre y norma) y cada calculadora tiene una barra fija con el botón Inicio; Atrás vuelve al inicio. En computador siguen las pestañas | Con cuatro calculadoras las pestañas ya no caben en el teléfono (Conversiones quedaba escondida) y faltan GLP y LGN, y agua y etanol. Willy eligió la pantalla de inicio entre esta y una lista desplegable | Willy |
| 2026-12-22 | No se generan las tablas completas de §11.1.8; la tabla pequeña alrededor del valor escrito, en VCF, pasa a mejoras futuras | La norma deja las tablas como formato impreso de comodidad y el cálculo directo es la forma prevista; son millones de valores y su publicación complica la revisión de licencia. En el repositorio solo se prueban valores sueltos de las páginas de ejemplo | Willy |
| 2026-12-22 | Volúmenes y densidades finales con el CTPL sin redondear; en pantalla el CTPL sigue a 5 decimales | La adenda 2 (2019) de MPMS 11.1, §11.1.3.9, cambió a CTPL sin redondear y actualizó los ejemplos; multiplicar a mano por el CTPL mostrado da una diferencia pequeña, por eso la pantalla lo dice junto al resultado | Claude, avisado a Willy |
| 2026-12-22 | Claro, oscuro o según el equipo se elige con iconos (sol, luna, pantalla); el idioma sigue en texto | Willy lo aprobó | Willy, `3afb6b3` |
| 2026-12-22 | El aviso de que las dos temperaturas difieren más de 0,05 °C (D1298-24 §9) va justo debajo de las temperaturas | Donde estaba se veía desconectado | Willy, `c30e948` |
| 2026-12-22 | Densidad en línea: densidad medida a t y P manométrica → base, MPMS 11.1-2004 Tipo 2 (60 °F, §11.1.6.2) y Tipo 2M (15 y 20 °C, §11.1.7.2), sin corrección de vidrio. Cubre el densímetro digital de laboratorio (ASTM D4052) con presión 0; en crudo la norma es D5002 | Tercera calculadora del orden | Willy, `2669a5a` |
| 2026-12-21 | En computador los controles miden 40 px y cada pantalla cabe sin desplazamiento a 1366 × 650; idioma y tema van en el encabezado. En el teléfono los controles siguen en 48 px | Ocupaba más de una pantalla | Willy, `b58c04e` |
| 2026-12-21 | El resultado muestra el nombre exacto de la tabla histórica (§11.1.3.7): 5, 23, 53 y 59 para lecturas; 6, 24, 54 y 60 para VCF; letra A crudo, B productos, D lubricantes. En Densidad en línea solo sin presión | En el gremio se nombran por la tabla | Willy, `cd90e6e` |
| 2026-12-21 | Botón «Calcular VCF con este resultado» que pasa el resultado de Gravedad API sin redondear | Encadenar los dos cálculos | Willy, `cd90e6e` |
| 2026-12-21 | Gravedad API es solo ASTM D1298 con hidrómetro de vidrio: siempre aplica la corrección del vidrio (HYC, §10.4) y no tiene casilla para quitarla. Un enlace con `sin-vidrio=1` muestra un aviso y no calcula | D1298 solo usa hidrómetro de vidrio | Willy, `cd90e6e` |
| 2026-12-21 | Una pantalla por calculadora, con pestañas arriba en web y en Android | La pantalla de API solo necesita la lectura observada y el resultado | Willy |
| 2026-12-21 | Orden de las calculadoras del capítulo 11: 1 Gravedad API (D1298 y 11.1), 2 VCF (11.1), 3 Densidad en línea (11.1, con D4052), 4 Conversiones (11.5 más unidades básicas, en una sola), 5 GLP y LGN (11.2.2, 11.2.4 y 11.2.5), 6 Agua y etanol (11.4.1, 11.3.3 y 11.3.4) | No consta | Willy |
| 2026-12-21 | Fuera del rango de MPMS 11.1 el cálculo da error y no extrapola; si ρ60 queda recortado en el límite del grupo sin converger, también es error (§11.1.6.2, pasos 6 y 7) | La norma no define el caso | `4e1dabd`, `faf4a20` |
| 2026-12-18 | La lectura lleva temperatura inicial y final (D1298-24 §9) y se usa su promedio | No consta | Willy, `699b159` |

## Redondeo

| Fecha | Decisión | Motivo | Referencia |
|---|---|---|---|
| 2026-12-21 | El promedio de las dos temperaturas corregidas se redondea a 0,1 °C (D1298-24 §10.1), o a 0,1 °F si se leyó en °F; la mitad exacta va al par (MPMS 11.1-2004 §11.1.5.4). Con una sola temperatura no se redondea | Willy eligió 0,1 °C | Willy, `635afa7` |
| 2026-12-17 | Cálculo en doble precisión sin redondear intermedios; solo el CTPL se redondea, a 5 decimales (MPMS 11.1-2004 §11.1.5.4). Al mostrar: 0,1 °API, 0,0001 de densidad relativa y 0,1 kg/m³, con mitad al par | Lo que pide la norma | `baa7ae4` |

## Por decidir

- **Pestañas con más de siete calculadoras.** Con siete ya llenan los 1056 px del ancho útil
  (en español sobran unos 10 px). Propuesta: dejar fijas las tres más usadas (Gravedad API, VCF y
  Densidad en línea) más la abierta, y llevar el resto a un botón «Más ▾» al final de la fila,
  que abre una lista con el nombre y la norma de cada una (como las tarjetas del inicio). No suma
  alto, aguanta cualquier número de calculadoras y en el teléfono no cambia nada (allí está el
  inicio). Alternativa: agrupar por capítulo (Densidad y VCF · Cantidades · Otros fluidos) con un
  menú por grupo.
- **Qué agregar a Densidad en línea:** botón para enviar el resultado al VCF, comprobación de dos
  determinaciones (D4052: dentro de 0,0002 g/mL) o nada.
- **Licencia de las normas antes de publicar en Play:** ninguna norma revisada trae excepción para
  uso educativo o gratuito, y API pide permiso escrito para incorporar su material. Falta preguntarle
  a API si una app propia que implementa los procedimientos, sin su texto ni sus tablas, lo necesita.
- **Trailers de atribución en los commits:** en este repo los commits llevan una línea
  `Co-Authored-By`; en PortfolioV2 se decidió no usarlas. Falta definirlo aquí.
| 2026-12-22 | Aviso de zona ampliada (§11.1.2.3) sin bloquear, con los límites leídos de las figuras que mandó Willy; donde un borde es dudoso, se toma el lado que avisa. La franja de 50 a 100 °API (productos, 85) entre 150 y 200 °F es extensión de 1980. CPL con los números del apéndice B | La norma pide usar con precaución lo calculado en las zonas ampliadas, sin datos para su incertidumbre; las figuras no traen cotas | Willy (figuras), Claude (lectura) |
| 2026-12-22 | App educativa: «Pasos del cálculo» completos en las tres pantallas, empezando por VCF, con botón para copiarlos con tabuladores | Que cualquiera pueda comprobar el cálculo paso a paso contra una hoja de cálculo. Texto propio: sección, datos y resultado sin redondear; sin ecuaciones ni coeficientes K hasta revisar la licencia de API | Willy |
| 2026-12-23 | Logo con solo la gota, sin el texto «API Gravity ASTM D 1298», en la web, el ícono de Android y las imágenes de Play. El gráfico de Play dice «Medición de hidrocarburos líquidos», como el inicio | La app ya cubre más que ASTM D1298 y no solo crudo | Willy |
| 2026-12-23 | Calculadora 6, Agua y etanol: una pantalla con tres modos (agua 11.4.1, etanol 11.3.3 y mezcla 11.3.4 con el escenario 4); los escenarios 1 a 3 quedan para después | El escenario 4 cubre a quien recibe la mezcla; los otros son para quien mezcla | Willy |
| 2026-12-23 | Agua: discriminación de la Tabla 2 de 11.4.1 en cada paso, como los ejemplos de §8. Etanol: CTPL a 5 decimales (Tabla 1 de 11.3.3); con base métrica, el α en 1/°C de la norma. Mezcla: sin redondear (§5.4) y CTPL a 5 decimales | Así se reproducen los ejemplos de cada norma | Claude |
| 2026-12-23 | Mezcla: el Fs del etanol con los coeficientes de 11.3.3 Anexo E, no los impresos en la Ec. 7 de 11.3.4 | Solo así se reproduce la Tabla C.6; con los impresos la diferencia crece con la presión y el % de etanol | Claude |
| 2026-12-23 | Lo escrito se guarda en sessionStorage (no localStorage) | Willy pidió que se conserve al recargar; con la pestaña cerrada no tiene sentido traer datos viejos de otro cálculo | Claude |
| 2026-12-23 | Skeleton de carga en el HTML inicial, insertado después de `dx bundle` | Lo que tarda es bajar y arrancar el WASM; Dioxus no puede mostrar nada antes | Willy pidió el skeleton; la forma, Claude |
| 2026-12-23 | Publicación en Pages: esperar a que el artefacto aparezca y un segundo intento en el mismo trabajo | Las dos fallas (0.7.1 y 0.8.0) fueron de GitHub: el artefacto subió bien pero deploy-pages no lo encontró en la lista | Claude |
| 2026-12-23 | Teléfono más compacto: campos y desplegables de 44 px (no 48), menos espacio entre bloques, °F/°C en la misma fila que las temperaturas y la nota del promedio solo con temperatura final. Meta: en Gravedad API a 390 × 759 se ven la lectura y el resultado sin desplazarse | «siempre entra poco en la pantalla» | Willy; la forma, Claude |
| 2026-12-23 | Tipo de lectura y grupo de producto en la misma fila solo cuando la tarjeta mide 29 em o más (computador ancho, tableta); en el teléfono van uno debajo del otro. Textos más cortos en los dos desplegables («kg/m³ (referencia 15 °C)», «Productos (tabla 5B)»; la DR 60/60 °F pasa a la etiqueta de la lectura) | «La parte de tipo de lectura y Grupo podria ir en la misma fila»; a 390 px el texto se cortaría | Willy; el límite, Claude |
| 2026-12-23 | Barra del resultado: plegada muestra el °API a 60 °F; con el chevron se abre y muestra también la densidad relativa 60/60 °F. Tocar la cifra sigue llevando al resultado completo | «oculto mostraria el resultado a 60 y si se muestra se muestra el api y se deberia mostrar tambien la densidad relativa» | Willy |
| 2026-12-23 | °F/°C vuelve al lado de las temperaturas (no junto al título): en el computador, columna a la derecha como antes; en el teléfono, en la misma fila que Temp. inicial y Temp. final | «esa parte de la temperatura lejos de las tempreaturas no me gusta», «es como si fuera algo independiente» | Willy |
| 2026-12-23 | App de Android: al inicio solo Gravedad API y Volumen (VCF) activas; las otras cuatro se ven como «Próximamente» y no se abren por ningún camino. La web sigue con las seis | «Para la aplicacion de movil solo vamos a activar inicialmente gravedad api y volumen VCF y el resto lo dejamos como proximamente» | Willy |
| 2026-12-23 | «Calcular VCF con este resultado» va después de los datos del resultado (debajo del subgrupo, antes de «Otras densidades»), no junto a la cifra | «siento que ese boton deberia ir mas abajo entre el subgrupo y otras densidades por que no seria lo de mas alta importancia» | Willy |
| 2026-12-23 | «Novedades» en la Ayuda, con las 5 más recientes, desde `app/src/news.rs`; cada PR con un cambio visible agrega su línea. `COMPLETADOS.md` sigue como registro por PR | «Agrega Novedades» | Willy; la forma, Claude |
