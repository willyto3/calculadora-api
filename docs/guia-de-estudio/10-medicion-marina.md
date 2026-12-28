# 10. Medición marina: el factor de experiencia de un buque

**Norma:** API MPMS 17.9 (2019) §6 y Anexo A.
**Ábrelo con los datos puestos:** [Medición marina](https://willyto3.github.io/calculadora-api/?pantalla=marina&modo=primario&viajes=512340%20511420%0A498760%20497710%0A505215%20504480%0A520330%20519290%0A488945%20488160%0A515600%20514720&pasos=1)

## La pregunta

Un buque suele medir un poco más que los tanques de tierra que lo cargan. Tienes los últimos seis
cargues, en barriles. ¿Cuánto más mide, en promedio?

## Datos

Todos van en la misma casilla, un viaje por renglón, primero el buque y luego la tierra.

| Campo | Escribe | Por qué |
|---|---|---|
| Qué se calcula | VEF, método primario (17.9) | Hay viajes suficientes |
| Viajes: TCV del buque y de tierra por renglón | 512340 511420 | Viaje 1 |
| Viajes: TCV del buque y de tierra por renglón | 498760 497710 | Viaje 2 |
| Viajes: TCV del buque y de tierra por renglón | 505215 504480 | Viaje 3 |
| Viajes: TCV del buque y de tierra por renglón | 520330 519290 | Viaje 4 |
| Viajes: TCV del buque y de tierra por renglón | 488945 488160 | Viaje 5 |
| Viajes: TCV del buque y de tierra por renglón | 515600 514720 | Viaje 6 |

El TCV es el volumen total calculado a la base, con el agua incluida. El del buque va sin lo que ya
traía a bordo antes de cargar.

## Qué hace la calculadora

1. Divide buque entre tierra en cada viaje.
2. Saca la relación media con la suma de todos, no con el promedio de las seis divisiones: así pesa más
   el viaje más grande.
3. Arma una banda de 0,30 % arriba y abajo de esa media y deja fuera los viajes que no caben.
4. Con los que quedan, si son cinco o más, repite la división de las sumas: es el factor de
   experiencia, **VEF**.

| Paso en la pantalla | Qué es | Valor |
|---|---|---|
| Relación buque / tierra, viaje 2 | El más alto de los seis | 1,00211 |
| Relación buque / tierra, viaje 3 | El más bajo de los seis | 1,00146 |
| Relación media | Suma del buque entre suma de tierra | 1,00178 |

## Resultado

| En la pantalla | Valor |
|---|---|
| Límite inferior (−0,30 %) | 0,99877 |
| Límite superior (+0,30 %) | 1,00479 |
| Viajes que califican | 6 / 6 |
| VEF | **1,0018** |

## Cómo se lee

El buque mide cerca de 0,18 % más que tierra. Para comparar un cargue nuevo se divide el volumen del
buque entre el VEF: si el buque mide 508 000 bbl, en tierra se esperan unos 507 087 bbl.

## Error común

- **Meter el viaje de hoy.** El factor sale de los viajes anteriores; el actual es el que se quiere
  revisar.
- **Mezclar cargues con descargues.** Se llevan en registros separados y dan factores distintos.
- **Quitar un viaje porque no gusta.** La norma dice cuáles se rechazan; los demás se quedan y es la
  banda la que decide.

## Pruébalo

Cambia el buque del viaje 6 a 518000: esa relación se sale de la banda y califican cinco. La pantalla
trae también el método alterno y las cuñas de lo que queda a bordo (MPMS 17.4).
