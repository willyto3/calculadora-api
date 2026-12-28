# 11. Aforo de tanques: de la cinta por fuera al tanque por dentro

**Norma:** API MPMS 2.2A (2019) §19.3 a §19.6 y Anexo B.1.
**Ábrelo con los datos puestos:** [Aforo de tanques](https://willyto3.github.io/calculadora-api/?pantalla=aforo&modo=circunferencia&c=377.42&t=0.5&cinta=0.0154&salto=no&g1=0.85&h1=20&pasos=1)

## La pregunta

Para aforar un tanque de soldadura a tope le dieron la vuelta con una cinta: 377,42 ft por fuera. La
lámina es de media pulgada, y al medir había 20 ft de crudo por encima de ese punto. Lo que importa es
la circunferencia por dentro y con el tanque vacío. ¿Cuánto es?

## Datos

| Campo | Escribe | Por qué |
|---|---|---|
| Qué se calcula | Circunferencia medida a interior | Un paso del aforo |
| Circunferencia medida (ft) | 377,42 | La lectura de la cinta |
| Espesor de la lámina (in) | 0,5 | Separa la cinta del interior |
| Corrección de la cinta (ft, opcional) | 0,0154 | Lo que la cinta lee de más frente a la maestra |
| Lo que separa la cinta de la lámina | Nada (junta a tope) | No hay platinas ni traslapos que levanten la cinta |
| DR del líquido al medir (opcional) | 0,85 | La observada, a la temperatura del tanque |
| Altura sobre la medida (ft) | 20 | Desde la cinta hasta el nivel del líquido |

## Qué hace la calculadora

1. Corrige la cinta: lee 0,0154 ft de más, y se restan.
2. Resta lo que el líquido había estirado el tanque. El peso de 20 ft de crudo empuja la pared hacia
   afuera.
3. Resta el espesor de la lámina, que en una vuelta completa cuenta seis veces y pico.

| Paso en la pantalla | Qué es | Valor |
|---|---|---|
| Medida con la cinta corregida | La vuelta por fuera | 377,4046 ft |
| Estiramiento por el líquido al medir | Lo que el crudo ensanchó el tanque | 0,1380 ft |
| Deducción por el espesor | De fuera a dentro | 0,2618 ft |

## Resultado

| En la pantalla | Valor |
|---|---|
| Circunferencia interior (ft) | **377,0048 ft** |

## Cómo se lee

Por dentro y vacío, el anillo mide 377,0048 ft a la redonda. Son 0,4152 ft menos que la lectura.
Parece poco, pero en un tanque así cada pulgada de nivel son más de cien barriles y el error se
repetiría en todas.

## Error común

- **Medir la altura desde el piso.** Es desde la cinta hacia arriba: solo empuja el líquido que está
  por encima.
- **Sumar la corrección de la cinta.** Si la cinta lee de más, se resta.
- **Olvidar el líquido en servicio.** Aquí quedó sin líquido. Para la tabla se vuelve a estirar con el
  producto que va a guardar: es la otra pareja de campos.

## Pruébalo

Deja vacías la densidad y la altura del líquido: el tanque sale más grande de lo que es. En «Volumen
por pulgada de cada anillo» se usan estas circunferencias para llegar a los barriles.
