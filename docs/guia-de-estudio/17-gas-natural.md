# 17. Gas natural: la energía que trae un pie cúbico

**Norma:** API MPMS 14.5 (2009, R2020) §7.
**Ábrelo con los datos puestos:** [Gas natural](https://willyto3.github.io/calculadora-api/?pantalla=gas-natural&modo=gas&u=usc&comp=Metano%2094%201010%200.5539%200.0116%0AEtano%206%201769.7%201.0382%200.0238&pb=14.73&agua=seco&pasos=1)

## La pregunta

Un cromatógrafo dice que un gas seco tiene 94 % de metano y 6 % de etano. El contrato mide a 14,73 psia y
60 °F. ¿Cuánta energía trae cada pie cúbico?

## Datos

Los componentes van en una sola casilla, un renglón por cada uno: nombre, % mol, poder calorífico,
densidad relativa y factor de suma.

| Campo | Escribe | Por qué |
|---|---|---|
| Componentes: nombre, % mol, Hv, G, b y relación gas/líquido | 94 1010 0,5539 0,0116 | Metano |
| Componentes: nombre, % mol, Hv, G, b y relación gas/líquido | 6 1769,7 1,0382 0,0238 | Etano |
| Presión base (psia o kPa) | 14,73 | La del contrato |
| Agua en el gas | Seco | El cromatógrafo da la composición sin agua |

Las propiedades de cada componente salen de GPA 2145. La app no las trae: se escriben.

## Qué hace la calculadora

1. Promedia el poder calorífico de los componentes según cuánto hay de cada uno. Es el de un gas
   ideal.
2. Hace lo mismo con la densidad relativa.
3. Halla la compresibilidad: un gas real ocupa un poco menos que uno ideal, así que en un pie cúbico
   cabe un poco más de gas.
4. Lleva la energía a la presión del contrato y la corrige por la compresibilidad.

| Paso en la pantalla | Qué es | Valor |
|---|---|---|
| Poder calorífico ideal del gas seco | El promedio de los dos | 1055,582 Btu/ft³ |
| Densidad relativa ideal | El promedio de los dos | 0,5830 |

## Resultado

| En la pantalla | Valor |
|---|---|
| Poder calorífico bruto, Hv/Z (Btu/ft³) | **1060,4 Btu/ft³** |
| Densidad relativa real (G) | 0,5840 |
| Compresibilidad (Z) | 0,9978 |
| Suma de factores (Σx·b) | 0,01233 |
| Compresibilidad del aire | 0,9996 |

## Cómo se lee

Cada pie cúbico, a 14,73 psia y 60 °F, trae 1060,4 Btu. Multiplicado por el volumen de la placa del
ejemplo 16 sale la energía, que es lo que muchos contratos pagan. Es más que el metano solo porque el
etano trae más energía por pie cúbico.

## Error común

- **Olvidar la presión base.** El mismo gas da otro número a otra presión: di siempre a cuál va.
- **Escribir una composición que no suma 100 %.** El resultado se mueve en la misma proporción y la
  pantalla lo avisa.
- **Mezclar gas seco y húmedo.** El agua ocupa espacio y no da energía. El contrato dice en qué base va.

## Pruébalo

Cambia el agua a «Saturado, base»: el poder calorífico baja, porque parte del pie cúbico ahora es agua.
