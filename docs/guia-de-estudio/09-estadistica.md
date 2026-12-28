# 9. Estadística: ¿este factor de medidor es normal?

**Norma:** API MPMS 13.2 (2018) §8.4 y Anexo C.1.3.
**Ábrelo con los datos puestos:** [Estadística](https://willyto3.github.io/calculadora-api/?pantalla=estadistica&modo=xmr&mf=1.0008%0A1.0010%0A1.0007%0A1.0009%0A1.0011%0A1.0008%0A1.0010%0A1.0009&pasos=1)

## La pregunta

Un medidor lleva ocho pruebas y sus factores han ido de 1,0007 a 1,0011. La próxima prueba dará otro
número. ¿Desde cuál deberías sospechar que algo cambió?

## Datos

| Campo | Escribe | Por qué |
|---|---|---|
| Qué se calcula | Límites de control: gráfico XmR (13.2) | Solo hay un factor por prueba |
| Factores de medidor (MF), en orden | 1,0008 1,0010 1,0007 1,0009 | Del más viejo al más nuevo |
| Factores de medidor (MF), en orden | 1,0011 1,0008 1,0010 1,0009 | Los cuatro siguientes, en la misma casilla |

## Qué hace la calculadora

1. Saca el promedio de los ocho factores: es el centro.
2. Mide cuánto cambia el factor de una prueba a la siguiente y promedia esos saltos. Es la variación
   normal de este medidor.
3. Pone un límite arriba y otro abajo del centro, a una distancia que sale de esos saltos.
4. Pone también un límite para el salto entre dos pruebas seguidas.

| Paso en la pantalla | Qué es | Valor |
|---|---|---|
| Promedio de los MF | El centro | 1,00090 |
| Rango móvil promedio | El salto típico entre pruebas | 0,00021 |

## Resultado

| En la pantalla | Valor |
|---|---|
| Promedio de los MF | 1,00090 |
| Límite superior | **1,00147** |
| Límite inferior | **1,00033** |
| Límite superior del rango | 0,00070 |

## Cómo se lee

Un factor entre 1,00033 y 1,00147 es lo que este medidor suele dar. Si la próxima prueba da 1,0016,
queda por fuera: casi siempre hay una causa, en el medidor, en el probador, en los instrumentos o en el
líquido. El límite no dice qué fue. Dice que vale la pena buscarlo antes de usar el factor.

## Error común

- **Tomar los límites como una tolerancia de la norma.** MPMS 13.2 no obliga ninguno: salen de la
  historia de tu medidor.
- **Escribir los factores en desorden.** El cálculo mira el salto entre pruebas seguidas, así que el
  orden cambia el resultado.
- **Incluir el factor sospechoso.** Ensancha los límites y se esconde solo. Primero los límites con la
  historia y después se compara.

## Pruébalo

Escribe los mismos ocho factores de menor a mayor: el promedio no cambia, pero los límites se
aprietan. La pantalla trae otros cinco cálculos, como la incertidumbre de una medición (MPMS 13.3).
