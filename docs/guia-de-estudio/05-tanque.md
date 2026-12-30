# 5. Tanque: del nivel leído al crudo neto

**Norma:** API MPMS 12.1.1 (2019) §9 a §12.
**Ábrelo con los datos puestos:** [Tanque](https://willyto3.github.io/calculadora-api/?pantalla=tanque&base=60F&tov=84310.55&fw=126.40&d=24.7&ud=api&grupo=crudo&tl=98.6&sw=0.35&ta=86&mat=carbono&masa=aire&ton=mt&pasos=1)

## La pregunta

Midieron un tanque en tierra, sin aislar y de techo fijo. Con el nivel, la tabla de aforo da
84 310,55 bbl, y con la cinta de agua, 126,40 bbl de agua libre en el fondo. El crudo es de 24,7 °API,
está a 98,6 °F y trae 0,35 % de sedimentos y agua. A la sombra hay 86 °F. ¿Cuánto crudo neto hay y
cuánto pesa?

## Datos

| Campo | Escribe | Por qué |
|---|---|---|
| Medición en | Tanque en tierra | En un buque no hay corrección por la pared |
| Volumen total observado (TOV) (bbl) | 84310,55 | De la tabla de aforo, con todo adentro |
| Agua libre (opcional) (bbl) | 126,40 | De la misma tabla, con el nivel del agua |
| Densidad a la base | 24,7 | En °API a 60 °F |
| Temperatura promedio del líquido (°F) | 98,6 | El promedio de todo el líquido |
| Sedimentos y agua, % (opcional) | 0,35 | Lo que viene mezclado con el crudo |
| Temperatura ambiente (°F) | 86 | Para saber a qué temperatura está la pared |
| Material | Acero al carbono | Decide cuánto se dilata la pared |
| Peso o masa | Peso en aire (NSW) | En toneladas métricas |

## Qué hace la calculadora

1. Quita el agua libre: es lo primero que sale de la cuenta.
2. Estima la temperatura de la pared. Se parece mucho más a la del líquido, que la toca por dentro,
   que a la del aire.
3. Corrige el volumen por la pared (CTSh): el tanque caliente es un poco más ancho que cuando se hizo
   su tabla. Sale el volumen bruto observado, **GOV**.
4. Lo lleva a 60 °F con el CTPL: es el volumen bruto a la base, **GSV**.
5. Descuenta los sedimentos y el agua mezclados: queda el volumen neto a la base, **NSV**.
6. Lo multiplica por lo que pesa un barril en aire: es el peso neto, **NSW**.

| Paso en la pantalla | Qué es | Valor |
|---|---|---|
| Temperatura de la pared al grado entero | Entra así a la cuenta | 97 °F |
| CTSh a 5 decimales | Factor de la pared | 1,00046 |
| TOV menos agua libre | Primer descuento | 84184,15 bbl |
| Corrección por temperatura y presión del líquido (CTPL) | Factor del líquido | 0,98385 |
| Corrección por sedimentos y agua (CSW) | Lo que no es agua ni sedimento | 0,99650 |
| Densidad en aire | Peso de un barril | 0,14371 MT/bbl |

## Resultado

| En la pantalla | Valor |
|---|---|
| GOV (bbl) | 84222,87 bbl |
| GSV (bbl) | 82862,68 bbl |
| TCV (bbl) | 82989,08 bbl |
| NSV (bbl) | **82572,66 bbl** |
| S&W (bbl) | 290,02 bbl |
| NSW (MT) | **11866,516 MT** |

## Cómo se lee

Lo que se vende es el NSV: 82 572,66 bbl de crudo limpio a 60 °F. El GSV todavía trae los 290,02 bbl
de sedimentos y agua mezclados. El TCV es el GSV más el agua libre: no se paga por él, pero sirve
para comparar contra el buque, donde también se cuenta el agua.

## Error común

- **Confundir las dos aguas.** La libre está separada en el fondo y se mide con la cinta. La de los
  sedimentos y agua viene mezclada con el crudo y la da el laboratorio. Son dos descuentos distintos.
- **Multiplicar los valores ya redondeados.** La norma encadena los volúmenes sin redondear y solo
  redondea lo que reporta.
- **Medir a pleno sol la temperatura ambiente.** Va a la sombra y lejos del suelo y de la pared.

## Pruébalo

Cambia «Corrección por la pared» a «No aplicar» y mira cuántos barriles valía ese factor.
