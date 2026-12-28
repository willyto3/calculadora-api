# 15. Evaporación: lo que un tanque pierde por respirar

**Norma:** API MPMS 19.1 (2017, R2022) §4.
**Ábrelo con los datos puestos:** [Evaporación](https://willyto3.github.io/calculadora-api/?pantalla=evaporacion&modo=vertical&dv=60&hs=40&hlx=37&hln=4&techo=cono&aislado=no&tmax=88&tmin=72&sol=1600&abs=0.25&prod=crudo&mv=50&pv=valor&pva=2.80&pvx=3.05&pvn=2.56&mov=q&q=1200000&junta=sold&pasos=1)

## La pregunta

Un tanque de crudo de techo cónico fijo, sin aislar, mide 60 ft de diámetro y 40 ft de alto. Pasan por
él 1 200 000 bbl al año. ¿Cuánto producto se va al aire en ese año?

## Datos

| Campo | Escribe | Por qué |
|---|---|---|
| Diámetro (ft) | 60 | Con la altura, da el espacio de vapor |
| Altura de la pared (ft) | 40 | Lo mismo |
| Nivel máximo (ft) | 37 | De la operación |
| Nivel mínimo (ft) | 4 | De la operación |
| Techo | Cónico | Con la pendiente por defecto si no se escribe la altura |
| Máxima diaria del ambiente (°F) | 88 | Promedio del año en el sitio |
| Mínima diaria del ambiente (°F) | 72 | Promedio del año en el sitio |
| Insolación diaria (Btu/ft²) | 1600 | De la estación meteorológica |
| Absortancia de la pintura (0 a 1) | 0,25 | Cuánto sol se queda en el tanque |
| Producto | Crudo | El crudo tiene su propio factor en la pérdida de trabajo |
| Peso molecular del vapor (lb/lb-mol) | 50 | Del laboratorio |
| A la temperatura promedio (psia) | 2,80 | Presión de vapor a 82,7 °F, del laboratorio |
| A la máxima (psia, opcional) | 3,05 | A 87,5 °F |
| A la mínima (psia, opcional) | 2,56 | A 77,9 °F |
| bbl por año | 1200000 | Lo que se recibe en el año |

Los datos del vapor y del clima son inventados para el ejemplo. En un caso real salen del laboratorio,
de MPMS 19.4 y de la estación más cercana.

## Qué hace la calculadora

1. Con el clima y la pintura estima a qué temperatura está la superficie del líquido y cuánto cambia
   la del vapor entre el día y la noche.
2. Con esas temperaturas se buscan las presiones de vapor.
3. **En reposo:** de día el vapor se calienta, se expande y sale por el venteo. De noche se encoge y
   entra aire. Lo que sale en esa respiración, por 365 días, es la primera parte.
4. **De trabajo:** al llenar, el líquido empuja el vapor hacia afuera. Es la segunda parte.
5. Las suma.

| Paso en la pantalla | Qué es | Valor |
|---|---|---|
| Superficie del líquido | De aquí sale la presión de vapor | 82,720 °F |
| Cambio diario del vapor | Lo que hace respirar al tanque | 19,200 °F |
| Altura del espacio de vapor (ft) | El hueco sobre el líquido, con el techo | 20,125 ft |
| Rotaciones por año | Veces que se llena y se vacía | 72,20 |

## Resultado

| En la pantalla | Valor |
|---|---|
| En reposo (respiración del tanque) (lb/año) | 8944 lb/año |
| De trabajo (al llenar) (lb/año) | 70591 lb/año |
| Pérdida total (lb/año) | **79535 lb/año** |
| Pérdida total (kg/año) | 36076 kg/año |

## Cómo se lee

Se van unas 79 535 libras al año, y casi todo al llenar. En este tanque pintar de blanco ayudaría poco,
porque la pintura solo cambia la respiración y las temperaturas. Es una estimación para inventarios de
emisiones y balances, no una medición: no sirve para liquidar una entrega.

## Error común

- **Usarla en un tanque de techo flotante.** Ese casi no tiene espacio de vapor y va por otra norma
  (MPMS 19.2).
- **Escribir la presión de vapor Reid.** Aquí va la verdadera, a la temperatura de la superficie.
- **Poner las temperaturas de un solo día.** Son promedios del año.

## Pruébalo

Baja a la mitad los barriles del año: la pérdida de trabajo cae menos de la mitad, porque al rotar
menos el vapor tiene más tiempo de saturarse.
