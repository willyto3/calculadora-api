# 12. Conciliación: cuánto perdió el oleoducto este mes

**Norma:** API MPMS 23.1 (2016) §4.2.
**Ábrelo con los datos puestos:** [Conciliación](https://willyto3.github.io/calculadora-api/?pantalla=conciliacion&modo=periodo&bi=42150&r=186420&ci=39880&d=188540&contra=recibos&signo=negativa&pasos=1)

## La pregunta

Un oleoducto empezó el mes con 42 150 bbl adentro. Recibió 186 420, entregó 188 540 y terminó con
39 880. ¿Ganó o perdió, y cuánto?

## Datos

| Campo | Escribe | Por qué |
|---|---|---|
| Qué se calcula | Pérdida o ganancia de un periodo | Un solo mes |
| Inventario inicial (BI) | 42150 | Lo que había en líneas y tanques |
| Recibos (R) | 186420 | Todo lo que entró |
| Inventario final (CI) | 39880 | Lo que quedó |
| Entregas (D) | 188540 | Todo lo que salió |
| Porcentaje sobre | Recibos | Con qué se compara la pérdida |
| La pérdida va | Con signo menos | Es una costumbre: elige la de tu empresa |

Las cuatro cantidades van en la misma unidad y a la misma base, todas brutas (GSV) o todas netas (NSV).

## Qué hace la calculadora

1. Suma lo que debería haber: el inventario inicial y los recibos.
2. Suma lo que apareció: el inventario final y las entregas.
3. Resta. Si apareció menos, hay pérdida.
4. La divide entre los recibos para verla en porcentaje.

| Paso en la pantalla | Qué es | Valor |
|---|---|---|
| Inventario inicial y recibos | Lo que debía estar | 228570 bbl |
| Inventario final y entregas | Lo que apareció | 228420 bbl |

## Resultado

| En la pantalla | Valor |
|---|---|
| Cantidad | **-150,00 bbl** |
| % de los recibos | **-0,080 %** |

## Cómo se lee

Faltan 150 bbl, el 0,080 % de lo recibido. Un solo mes no dice si es mucho: la norma no fija un límite
para todos, porque cada sistema tiene su propio nivel normal. Se compara con la historia del mismo
oleoducto.

## Error común

- **Mezclar bases.** Entregas netas contra recibos brutos dan una pérdida que no existe: son los
  sedimentos y el agua.
- **Leer mal el signo.** Aquí la pérdida es negativa. Otras empresas la reportan positiva: di cuál
  usas.
- **Celebrar una ganancia.** Los barriles no aparecen solos: una ganancia grande es un error de
  medición, igual que una pérdida grande.

## Pruébalo

En «Límites de control del L/G» escribe los porcentajes de los meses anteriores y mira si este se sale
de lo normal.
