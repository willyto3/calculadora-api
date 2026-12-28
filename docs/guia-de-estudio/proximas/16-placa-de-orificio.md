# 16. Placa de orificio: cuánto gas pasa por un agujero

**Norma:** API MPMS 14.3.3 (2013, R2021) y 14.3.4 (2019) §5.2 y §5.3 (AGA 3).
**Ábrelo con los datos puestos:** [Placa de orificio](https://willyto3.github.io/calculadora-api/?pantalla=orificio&modo=caudal&u=usc&fluido=gr&d=3&dt=6.065&mp=304&mt=carbono&dp=40&p=450&toma=arriba&t=85&gr=0.62&zs=0.9977&zf=0.9420&pasos=1)

## La pregunta

En una línea de gas de 6 pulgadas hay una placa con un orificio de 3 pulgadas. Al pasar por él, la
presión cae 40 pulgadas de agua. ¿Cuánto gas pasa por hora?

## Datos

| Campo | Escribe | Por qué |
|---|---|---|
| Fluido | Gas, por su Gr | Se conoce su densidad relativa |
| Orificio, d (in o mm) | 3 | Del certificado de la placa |
| Tubo por dentro, D (in o mm) | 6,065 | El diámetro interior, no el nominal |
| Material de la placa | Inox. 304 | Para llevar el orificio a la temperatura del gas |
| Material del tubo | Acero al carbono | Lo mismo con el tubo |
| Presión diferencial (in H₂O o kPa) | 40 | Lo que cae al pasar por la placa |
| Presión estática absoluta (psia o kPa) | 450 | Absoluta: la del manómetro más la atmosférica |
| Temperatura de flujo (°F o °C) | 85 | La del gas en la línea |
| Densidad relativa real (Gr) | 0,62 | Del cromatógrafo |
| Z a 14,73 psia y 60 °F (Zs) | 0,9977 | Compresibilidad a la base |
| Z a las condiciones de flujo (Zf) | 0,9420 | Compresibilidad en la línea |

Las dos compresibilidades son inventadas para el ejemplo. En un caso real salen de MPMS 14.2 (AGA 8)
con la composición del gas.

## Qué hace la calculadora

1. Lleva los diámetros a la temperatura del gas: el acero se dilata.
2. Halla la densidad del gas en la línea, con su densidad relativa, la presión, la temperatura y Zf.
3. Con la caída de presión y esa densidad halla qué tan rápido va el gas por el orificio.
4. Corrige con el coeficiente de descarga, porque el chorro se angosta después de la placa. Ese
   coeficiente depende del caudal, que es lo que se busca: por eso va por tanteo.
5. Divide entre la densidad a la base para tener el volumen que se factura.

## Resultado

| En la pantalla | Valor |
|---|---|
| Volumen a 14,73 psia y 60 °F | **324023 ft³/h** |
| Masa | 15374,2 lb/h |
| Volumen a condiciones de flujo | 10496,0 ft³/h |
| β | 0,494670 |
| Coeficiente de descarga (Cd) | 0,602978 |
| Factor de expansión (Y1) | 0,999080 |
| Densidad al fluir | 1,46477 lb/ft³ |

## Cómo se lee

Pasan 324 023 pies cúbicos por hora medidos a 14,73 psia y 60 °F, unos 7,8 millones al día. En la línea
ocupan 31 veces menos, porque van apretados a 450 psia. β dice que el orificio es casi la mitad del
tubo, dentro del intervalo de 0,1 a 0,75 que cubre la norma.

## Error común

- **Escribir la presión del manómetro.** Aquí va la absoluta. En las calculadoras de líquidos va la
  manométrica: es la diferencia que más confunde.
- **Usar el diámetro nominal del tubo.** Una línea de 6 pulgadas no mide 6 por dentro.
- **Esperar que doble caída sea doble caudal.** El caudal crece con la raíz: para el doble hace falta
  cuatro veces la caída.

## Pruébalo

Sube la presión diferencial a 160: el caudal casi se duplica.
