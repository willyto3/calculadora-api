# Guía de estudio de la Calculadora API

Un ejemplo explicado por cada calculadora: qué se quiere saber, qué se escribe, qué hace cada paso,
cómo se lee el resultado y qué error evitar. Sirve para aprender el cálculo, no solo a llenar campos.

Los datos son inventados. No son los ejemplos de las normas ni de una operación real. Varios usan el
mismo crudo de 24,7 °API, para que se vea cómo un resultado alimenta al siguiente.

## Cómo usarla

1. Lee la pregunta e intenta decir qué debería dar: más o menos, y por qué.
2. Abre el enlace: la calculadora sale con los datos puestos y los pasos abiertos.
3. Compara los pasos con la tabla de la guía.
4. Haz el «Pruébalo»: cambia un dato y mira si pasa lo que esperabas.

En la app de Android están activas Gravedad API y Volumen (VCF). Las demás se abren en la web.

## Los ejemplos

| | Calculadora | La pregunta | Norma |
|---|---|---|---|
| 1 | [Gravedad API](01-gravedad-api.md) | ¿Qué gravedad tiene este crudo a 60 °F? | ASTM D1298-24, API MPMS 11.1 |
| 2 | [Volumen (VCF)](02-volumen-vcf.md) | ¿Cuántos barriles son a 60 °F? | API MPMS 11.1 |
| 3 | [Densidad en línea](03-densidad-en-linea.md) | ¿Qué densidad reporto a 15 °C? | API MPMS 11.1 |
| 4 | [Conversiones](04-conversiones.md) | ¿Cuánto pesan estos barriles? | API MPMS 11.5 |
| 5 | [Tanque](05-tanque.md) | ¿Cuánto crudo neto hay en el tanque? | API MPMS 12.1.1 |
| 6 | [Agua y etanol](06-agua-y-etanol.md) | ¿Cuántos litros de agua son a 15 °C? | API MPMS 11.4.1 |
| 7 | [Medidor](07-medidor.md) | ¿Cuántos barriles netos se entregaron? | API MPMS 12.2 |
| 8 | [Probador](08-probador.md) | ¿Qué volumen hay entre los detectores? | API MPMS 12.2.4 |
| 9 | [Estadística](09-estadistica.md) | ¿Este factor de medidor es normal? | API MPMS 13.2 |
| 10 | [Medición marina](10-medicion-marina.md) | ¿Cuánto más mide este buque que tierra? | API MPMS 17.9 |
| 11 | [Aforo de tanques](11-aforo-de-tanques.md) | ¿Cuánto mide el tanque por dentro? | API MPMS 2.2A |
| 12 | [Conciliación](12-conciliacion.md) | ¿Cuánto perdió el oleoducto este mes? | API MPMS 23.1 |
| 13 | [Masa por presión](13-masa-por-presion.md) | ¿Cuánto pesa lo que hay en el tanque? | API MPMS 16.2 |
| 14 | [Carga a camión](14-carga-a-camion.md) | ¿Qué tan seguro es el neto del camión? | API MPMS 18.2 |
| 15 | [Evaporación](15-evaporacion.md) | ¿Cuánto se va al aire en un año? | API MPMS 19.1 |
| 16 | [Placa de orificio](16-placa-de-orificio.md) | ¿Cuánto gas pasa por esta placa? | API MPMS 14.3 |
| 17 | [Gas natural](17-gas-natural.md) | ¿Cuánta energía trae este gas? | API MPMS 14.5 |
| 18 | [Medidor maestro](18-medidor-maestro.md) | ¿Cuál es el factor del medidor que hace de patrón? | API MPMS 12.2.5 |
| 19 | [Probador, pesando el agua](19-probador-gravimetrico.md) | ¿Da lo mismo pesar el agua que medirla? | API MPMS 4.9.4 |

## Tres ideas que se repiten

- **La base.** Un barril caliente y uno frío no son la misma cantidad de crudo. Por eso casi todo
  termina «a la base»: 60 °F, 15 °C o 20 °C, sin presión. Un volumen o una densidad sin su
  temperatura no dice nada.
- **Bruto y neto.** Bruto es con sedimentos y agua; neto, sin ellos. Se vende el neto.
- **Redondear al final.** Cada norma dice cuándo se redondea. Si tu cuenta a mano difiere en el último
  decimal, casi siempre es por eso.

## Para quien mantiene la guía

- Cada archivo sigue el mismo orden. En las tablas, la primera columna repite el nombre que sale en la
  pantalla: con ese nombre se comprueba el número.
- La prueba `app/src/guide_tests.rs` abre cada enlace, dibuja la pantalla y revisa que cada dato y cada
  número de las tablas estén ahí. Si un cambio de la calculadora mueve un resultado, la prueba falla y
  dice cuál.
- Los números se comprobaron además con cuentas aparte, fuera de la calculadora.
- Para agregar una calculadora: un archivo nuevo con el número que sigue, su enlace con `pasos=1` y su
  fila en la tabla de arriba.
- Sin ecuaciones, coeficientes ni texto de las normas: se cita la sección donde están.
