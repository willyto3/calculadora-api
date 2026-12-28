# Mejoras futuras

Ideas y cambios que no urgen: la app funciona sin ellos. Cuando Willy elige uno, pasa a
[PENDIENTES.md](PENDIENTES.md). Lo cerrado está en [COMPLETADOS.md](COMPLETADOS.md).

**Decisión pendiente** significa que hay que elegir entre opciones antes de empezar.

---

## Calculadoras, después de la 4

En el orden acordado (ver `docs/decisiones.md`):

- **5. GLP y LGN:** MPMS 11.2.4 (tablas 23E, 24E, 53E, 54E, 59E y 60E), 11.2.5 (presión de
  vapor) y 11.2.2/11.2.2M (CPL). Van juntas: el CPL necesita la presión de vapor.
- **Escenarios 1 a 3 de MPMS 11.3.4** (§6.2 a §6.4 y Anexo C): para quien mezcla y mide los dos
  componentes. La calculadora de agua y etanol (0.8.0) trae solo el escenario 4, el de quien
  recibe la mezcla; Willy los dejó para después (23 dic).

Después, según el plan de una sola app, cálculos de cantidades y medición:

- Hechos: **MPMS 12.1.1** (Tanque), **12.2** (Medidor, con la prueba) y **11.3.3/11.3.4** (Agua
  y etanol).
- Hechos también: **MPMS 12.2.4** (Probador), **13.2 y 13.3** (Estadística) y **17.9 y 17.4**
  (Medición marina), en 0.10.0.
- Hecho también: **MPMS 2.2A** (Aforo de tanques), en 0.11.0. Queda como idea armar la tabla de
  aforo completa (fondo, desplazadores y techo) y aceptar datos en unidades SI.
- Hecho también: **MPMS 23.1** (Conciliación), en 0.11.0. Queda como idea el gráfico de control
  dibujado y los límites que siguen la tendencia (§4.8.4), que no traen ejemplo.
- Hecho también: **MPMS 16.2** (Masa por presión hidrostática), en 0.11.0.
- Hecho también: **MPMS 18.2** (Carga de crudo a camión), en 0.11.0.
- Hecho también: **MPMS 19.1** (Pérdidas por evaporación), en 0.11.0, con las propiedades de 19.4
  escritas a mano. Siguen como idea los techos flotantes (**MPMS 19.2**).
- Hecho también: **MPMS 14.3** (Placa de orificio, AGA 3), en 0.12.0. Queda como idea calcular las
  compresibilidades con **MPMS 14.2** (AGA 8), que no está en la biblioteca.
- Hecho también: **MPMS 14.5** (Gas natural, GPA 2172), en 0.12.0, con las propiedades de GPA 2145
  escritas a mano. Queda fuera el método riguroso de compresibilidad, que pide una tabla completa
  de la norma, y como idea la energía por masa y la de los líquidos (Anexos D y E).
- Hecho también: **MPMS 12.2.5** (Medidor maestro), en 0.12.0. **MPMS 4.9.3** describe el mismo
  método en el campo, se calcula con 12.2.5 y no trae ejemplos: no necesita pantalla propia. **MPMS 4.9.2** (waterdraw) se calcula con
  12.2.4, que ya está en Probador, y **MPMS 4.9.4** (gravimétrico) es un modo de esa pantalla.
- **ASTM D3230 e ISO 13528** · **decisión pendiente**: no son normas API; decidir si entran.

Cada módulo sigue los mismos pasos: portar, pasar los ejemplos de la norma, comparar con otra
implementación, congelar esos resultados como prueba y agregarlo a la app.

## Núcleo

- **Error común con norma, sección y motivo.** Hoy `OutOfRange` y `RangeError` son de MPMS 11.1 y
  ya dicen su sección (`norm.rs`, PR 32); los demás módulos tienen errores propios. Conviene
  hacerlo cuando entren las calculadoras de 2.2A, 16.2, 18.2 y 23.1, que traen módulos nuevos.
- **Módulo de unidades** con tipos para densidad, temperatura, presión y volumen, para no mezclar
  °F con °C o bbl con m³.
- **Cada resultado con su cita** desde el núcleo en los módulos que no son de MPMS 11.1 (los de
  11.1 y D1298 ya la traen, PR 32), para que la app y la skill citen igual.
- **Una *feature* de Cargo por módulo,** para publicar en Play solo los módulos autorizados.

## α60 medido y su VCF

Pasado a mejoras futuras por decisión de Willy (22 dic 2026), los dos juntos:

- **α60 y ρ60 a partir de mediciones** (MPMS 11.1-2004 §11.1.5.2): 10 o más pares de temperatura
  y densidad.
- **VCF con α60 dado** (aplicaciones especiales, tablas C). El núcleo ya lo calcula; falta la
  pantalla.

Para crudo, la diferencia con el grupo queda dentro de la precisión de la norma: en el ejemplo de
§11.1.5.2, a 104 °F, el CTL es 0,98023 con α60 medido y 0,97995 con el grupo, y §11.1.4 da
±0,05 % a 100 °F. Sirve para productos puros o cuando las partes lo acuerdan (§11.1.2.4.4).

## Tabla pequeña alrededor del valor (§11.1.8)

Pasada a mejoras futuras por decisión de Willy (22 dic 2026), después de los volúmenes y de
Conversiones.

- **Qué es:** en Volumen (VCF), una tabla corta con la temperatura escrita en el centro y unas
  filas arriba y abajo, y la densidad escrita con sus vecinas. Sirve en campo para ver cuánto
  cambia el factor si la lectura varía un poco.
- **Qué no se hace:** las tablas completas. §11.1.8 las deja solo como formato impreso de
  comodidad; el cálculo directo es la forma prevista y la app ya lo hace. Solo la 5A serían unos
  6,6 millones de valores, y publicarlas con el formato de API complica la revisión de licencia
  antes de Play Store.
- **Pruebas:** las páginas de ejemplo de tablas que trae la norma sirven para probar el núcleo,
  con pocos valores sueltos por tabla en este repositorio público, nunca páginas enteras.

## De la revisión de la 0.10.0

- Revisión automática de dependencias (Dependabot y cargo-deny); Dependabot también propondría las versiones nuevas de las acciones fijadas.
- Teléfonos de 32 bits en el paquete de Play.
- Inglés para equipos en un idioma que la app no tiene.
- Emulador de CI con Android 16.
