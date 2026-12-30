# 19. Probador, pesando el agua: el mismo tubo por otro camino

**Norma:** API MPMS 4.9.4 (2010, R2021) §5.2 y Anexo A.
**Ábrelo con los datos puestos:** [Probador, por gravimetría](https://willyto3.github.io/calculadora-api/?pantalla=probador&modo=gravimetrico&sis=usc&sent=uni&pg=interno&elev=1000&dpes=7.84&gcg=18.6&idg=12&wtg=0.375&eg=30000000&gin=377125%2082%2081.2%2042%200%20240%0A377140%2082%2081.3%2042%200%20330%0A377135%2082%2081.3%2042%200%20240&pasos=1)

## La pregunta

El probador del ejemplo 8 se calibra otra vez, pero ahora el agua que desplaza se recibe en un tanque
sobre una balanza. En la primera pasada marcó 377 125 gramos. ¿Da el mismo volumen que con las medidas de
prueba?

## Datos

| Campo | Escribe | Por qué |
|---|---|---|
| Unidades | in, psig, °F | Las del certificado del probador |
| Sentido | Unidireccional | La esfera corre siempre hacia el mismo lado |
| Probador | Con detectores en el tubo | Probador de tubería |
| Elevación (ft o m) | 1000 | Para saber cuánto pesa el aire del sitio |
| Densidad de las pesas de campo (g/cm³) | 7,84 | Del certificado de las pesas |
| Coef. cúbico, Gc (×10⁻⁶ /°F o /°C) | 18,6 | El tubo es de acero al carbono |
| Diámetro interior, ID (in o mm) | 12 | Para el efecto de la presión |
| Espesor, WT (in o mm) | 0,375 | Lo mismo |
| Módulo de elasticidad, E (psi o kPa) | 30000000 | Lo mismo |
| Pasadas: masa, Ta, Tp, Pp, K y tiempo por renglón | 377125 82 81,2 42 0 240 | Pasada 1 |
| Pasadas: masa, Ta, Tp, Pp, K y tiempo por renglón | 377140 82 81,3 42 0 330 | Pasada 2, más lenta |
| Pasadas: masa, Ta, Tp, Pp, K y tiempo por renglón | 377135 82 81,3 42 0 240 | Pasada 3 |

En cada pasada van la masa (g), la temperatura del aire, la temperatura y la presión del probador, la
conductividad del agua (0 si es destilada) y el tiempo en segundos.

## Qué hace la calculadora

1. Corrige la masa por el empuje del aire. El agua ocupa mucho más espacio que las pesas y el aire la
   sostiene más: la balanza marca de menos.
2. Divide la masa entre la densidad del agua a la temperatura del probador: es el volumen.
3. Lo lleva a 60 °F y 0 psig con las mismas correcciones del ejemplo 8, menos la que compara dos aceros:
   aquí no hay medidas de prueba.
4. Promedia las pasadas y revisa que repitan.

## Resultado

| En la pantalla | Valor |
|---|---|
| BPV (mL) | 378652,165 mL |
| BPV (gal) | **100,0293 gal** |
| BPV (bbl) | 2,381650 bbl |
| Rango (%) | 0,005 % |
| Corrida 1 | 378640,250 mL |
| Corrida 2 | 378660,633 mL |
| Corrida 3 | 378655,613 mL |

## Cómo se lee

El volumen base es 100,0293 galones. La pasada del ejemplo 8 dio 23 107,2487 in³, que son 100,0314
galones: los dos caminos difieren en 0,002 %. Que dos métodos sin nada en común lleguen al mismo número es
la mejor señal de que los dos están bien hechos.

## Error común

- **Tomar la masa de la balanza como la masa del agua.** Falta el empuje del aire: aquí son unos 377
  gramos por pasada, el 0,1 %.
- **Usar agua de la llave como si fuera destilada.** Lleva sales y es más densa. Se mide su
  conductividad y se escribe.
- **No cambiar el caudal entre pasadas.** Si algo se fuga, se nota al cambiarlo. La norma pide 25 % o
  más.

## Pruébalo

Pon la elevación en 8600 ft, como en Bogotá: el aire pesa menos, empuja menos y el volumen baja un poco.
