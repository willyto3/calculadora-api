# 8. Probador: cuánto cabe entre los detectores

**Norma:** API MPMS 12.2.4 (1997, R2022) §7, §10 y §12.1, con el agua de API MPMS 11.4.1.
**Ábrelo con los datos puestos:** [Probador](https://willyto3.github.io/calculadora-api/?pantalla=probador&modo=pasada&llenados=11551.20%2012.5%2081.4%0A11550.60%20-6%2081.6&gcm=26.5&tp=81.2&pp=42&gc=18.6&pared=simple&id=12&wt=0.375&e=30000000&pasos=1)

## La pregunta

Para calibrar un probador de tubería se sacó el agua que desplaza la esfera entre los dos detectores y
se recibió en medidas de prueba de 50 galones. Se llenaron dos. ¿Qué volumen tiene ese tramo a 60 °F y
sin presión?

## Datos

| Campo | Escribe | Por qué |
|---|---|---|
| Qué se calcula | Una pasada (llenados) | Una pasada de la esfera |
| Llenados: BMV, SR, Ttm y CTDW por renglón | 11551,20 12,5 81,4 | Primera medida: volumen (in³), escala (in³) y temperatura (°F) |
| Llenados: BMV, SR, Ttm y CTDW por renglón | 11550,60 -6 81,6 | Segunda: la escala quedó por debajo del cero |
| Coeficiente cúbico de las medidas, Gcm (×10⁻⁶ /°F) | 26,5 | Las medidas son de acero inoxidable |
| Temperatura en el probador (°F) | 81,2 | Al empezar la pasada |
| Presión en el probador (psig, opcional) | 42 | Al empezar la pasada |
| Coeficiente cúbico del probador, Gc (×10⁻⁶ /°F) | 18,6 | El tubo es de acero al carbono |
| Diámetro interior, ID (in) | 12 | Para saber cuánto lo ensancha la presión |
| Espesor de pared, WT (in) | 0,375 | Lo mismo |
| Módulo de elasticidad, E (psi) | 30000000 | Lo mismo |

## Qué hace la calculadora

1. En cada medida suma la lectura de la escala, con su signo, al volumen de su certificado.
2. Corrige porque el agua llegó a la medida un poco más caliente que en el probador (CTDW). Como no se
   escribió, lo calcula con MPMS 11.4.1.
3. Corrige porque el acero de la medida y el del probador se dilatan distinto (CCTS).
4. Suma las dos medidas.
5. Quita el efecto de la presión: el tubo estaba un poco ensanchado (CPSp) y el agua, un poco apretada
   (CPLp).

| Paso en la pantalla | Qué es | Valor |
|---|---|---|
| BMVa 1 | Primera medida con su escala | 11563,70 in³ |
| CTDW 1 | Agua de la primera medida | 0,999972 |
| CCTS 1 | Aceros de la primera medida | 1,000173 |
| BMVa 2 | Segunda medida con su escala | 11544,60 in³ |
| Suma de los llenados, WDz | Las dos, a 60 °F | 23111,3850 in³ |
| CPS del probador, CPSp | Tubo ensanchado | 1,000045 |
| CPL del agua, CPLp | Agua apretada | 1,000134 |

## Resultado

| En la pantalla | Valor |
|---|---|
| WD 1 (in³) | 11565,3767 in³ |
| WD 2 (in³) | 11546,0083 in³ |
| WDzb (in³) | **23107,2487 in³** |

## Cómo se lee

Entre los detectores caben 23 107,2487 in³ a 60 °F y 0 psig, unos 100 galones. Todavía no es el volumen
base: es una pasada. Hacen falta tres o más seguidas que repitan dentro de 0,020 %, cambiando el
caudal, y el volumen base es el promedio. Eso se hace en la misma pantalla, con «BPV y
repetibilidad».

## Error común

- **Perder el signo de la escala.** La segunda medida quedó 6 in³ por debajo del cero: va -6.
- **Tomar la temperatura en un solo punto.** Van la del probador y la de cada medida. Dos décimas de
  grado ya cambian el quinto decimal.
- **Usar el coeficiente del probador para las medidas.** Suelen ser de aceros distintos.

## Pruébalo

Pon la presión en 0: el resultado sube, porque ya no hay que descontar el tubo ensanchado ni el agua
apretada.
