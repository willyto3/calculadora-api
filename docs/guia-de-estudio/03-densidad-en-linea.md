# 3. Densidad en línea: lo que marca el densímetro, llevado a 15 °C

**Norma:** API MPMS 11.1-2004 §11.1.7.2 (Tipo 2M).
**Ábrelo con los datos puestos:** [Densidad en línea](https://willyto3.github.io/calculadora-api/?pantalla=linea&tipo=kgm3&valor=871.4&t=38.6&ut=C&p=4.2&up=bar&grupo=crudo&base=15C&pasos=1)

## La pregunta

Un densímetro instalado en la línea marca 871,4 kg/m³. En ese punto el crudo está a 38,6 °C y
4,2 bar. ¿Cuál es su densidad a 15 °C, la que va en el reporte?

## Datos

| Campo | Escribe | Por qué |
|---|---|---|
| Unidad de la medición | Densidad, kg/m³ | Lo que entrega el equipo |
| Densidad medida (kg/m³) | 871,4 | Tal como la marca |
| Grupo de producto | Crudo | Decide cómo se dilata |
| Temperatura de la medición (°C) | 38,6 | En el densímetro, no en el medidor |
| Presión manométrica | 4,2 | En bar, en el densímetro |
| Llevar a la base | 15 °C | La base del reporte |

## Qué hace la calculadora

1. Pasa todo a las unidades de la norma: °F y psig.
2. Busca por tanteo la densidad a 60 °F que, llevada a 38,6 °C y 4,2 bar, da 871,4 kg/m³.
3. Lleva esa densidad de 60 °F a 15 °C, que es un paso pequeño.
4. Da el factor entre la condición medida y la base.

No hay corrección del vidrio: aquí no se sumergió ningún hidrómetro.

| Paso en la pantalla | Qué es | Valor |
|---|---|---|
| Temperatura en °F | 38,6 °C en la unidad de la norma | 101,48 °F |
| Presión manométrica en psig | 4,2 bar en la unidad de la norma | 60,916 psig |
| Densidad a 60 °F (ρ60), por iteración | La que explica la medición | 887,1641 kg/m³ |
| Densidad a la base 15 °C | El resultado sin redondear | 887,5487 kg/m³ |

## Resultado

| En la pantalla | Valor |
|---|---|
| Densidad a condiciones base | **887,5 kg/m³** |
| Gravedad API a 60 °F | 27,8 °API |
| Densidad relativa 60/60 °F | 0,8880 |
| CTPL de la medición a la base | 0,98181 |

## Cómo se lee

El crudo es de 887,5 kg/m³ a 15 °C, más denso que en la línea porque frío se encoge. La pantalla da
también los °API para comparar con el laboratorio, y esos van siempre por 60 °F.

## Error común

- **Escribir la presión absoluta.** Va la manométrica: cero es la presión atmosférica.
- **Usar la temperatura del medidor.** Si el densímetro y el medidor están a condiciones distintas,
  escribe arriba las del densímetro y abre «Condición del medidor» para las otras.
- **Traer aquí una lectura de hidrómetro.** Le faltaría la corrección del vidrio: va en Gravedad API.

## Pruébalo

Abre «Condición del medidor» y escribe otra temperatura: sale la densidad en el medidor y el VCF que
lleva su volumen a la base.
