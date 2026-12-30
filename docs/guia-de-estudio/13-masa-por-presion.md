# 13. Masa por presión: pesar un tanque sin moverlo

**Norma:** API MPMS 16.2 (1994, R2012) Apéndice A. API la retiró en 2023: sirve para estudiar y para
los sistemas que aún la usan.
**Ábrelo con los datos puestos:** [Masa por presión](https://willyto3.github.io/calculadora-api/?pantalla=masa-presion&modo=masa&up=kpa&p1=92.4&dens=p2&p2=71.35&h=2.5&techo=fijo&p3=0.6&ht=14.6&v=6200&pasos=1)

## La pregunta

Un tanque de techo fijo tiene tres sensores de presión: uno cerca del fondo, otro 2,5 m más arriba y
otro en el espacio de vapor. Marcan 92,4, 71,35 y 0,6 kPa. ¿Cuántas toneladas de producto hay?

## Datos

| Campo | Escribe | Por qué |
|---|---|---|
| Presiones en | kPa | Con kPa, todo va en metros y kilogramos |
| Presión cerca del fondo (P1) | 92,4 | Siente todo el líquido que tiene encima |
| La densidad sale de | Un segundo sensor (P2) | Sin él habría que escribirla |
| Presión del sensor intermedio (P2) | 71,35 | Siente menos líquido |
| Altura de P1 a P2 (H) | 2,5 | En metros, entre los dos sensores |
| Presión del vapor (P3) | 0,6 | Empuja el líquido desde arriba |
| Altura de P1 a P3 (Ht) | 14,6 | En metros |
| Volumen de la tabla al nivel (V, opcional) | 6200 | En m³; se busca después de conocer el nivel |

## Qué hace la calculadora

1. **Densidad:** entre los dos sensores hay 2,5 m de líquido. La diferencia de presión dice cuánto
   pesa ese tramo.
2. **Nivel:** con la densidad y la presión del fondo, menos la del vapor, sabe qué altura de líquido
   hace falta para dar esa presión.
3. **Tabla de aforo:** con ese nivel buscas tú el volumen en la tabla del tanque y lo escribes.
4. **Masa:** el volumen dividido entre el nivel da un área promedio, y presión por área da el peso.

Los campos vacíos toman el aire del ejemplo de la norma y la gravedad estándar.

| Paso en la pantalla | Qué es | Valor |
|---|---|---|
| Densidad con la diferencia entre P1 y P2 | A la temperatura del tanque | 859,801 kg/m³ |
| Nivel | Desde el sensor del fondo | 10,9026 m |
| Área equivalente | El promedio del tanque | 568,671 m² |

## Resultado

| En la pantalla | Valor |
|---|---|
| Densidad (kg/m³) | 859,8 kg/m³ |
| Nivel (m) | 10,903 m |
| Masa del producto (kg) | **5330767 kg** |
| Masa aparente en aire (kg) | 5323327 kg |

## Cómo se lee

Hay 5 330 767 kg de producto, unas 5331 toneladas. Una báscula marcaría la masa aparente en aire, 7440 kg
menos. La densidad es la del tanque, a su temperatura: no es la de 15 °C ni la de 60 °F.

## Error común

- **Escribir presiones absolutas.** Los tres sensores miden contra la atmósfera.
- **Usar un volumen de otro nivel.** El de la tabla tiene que ser el de los 10,903 m que acaba de
  salir. Si cambias una presión, cambia el nivel y hay que volver a la tabla.
- **Llevar esta densidad al reporte.** Para la base hay que pasarla por MPMS 11.1.

## Pruébalo

Borra el volumen: salen solo la densidad y el nivel, que es lo que necesitas para entrar a la tabla.
