# 7. Medidor: el tiquete de una entrega

**Norma:** API MPMS 12.2 (2021) §9 y §10, método discreto.
**Ábrelo con los datos puestos:** [Medidor](https://willyto3.github.io/calculadora-api/?pantalla=medidor&base=60F&grupo=crudo&mro=482150.20&mrc=490386.75&mf=1.0008&d=24.7&ud=api&t=95.5&p=85&up=psi&sw=0.35&pasos=1)

## La pregunta

Al empezar la entrega el contador marcaba 482 150,20 bbl y al terminar, 490 386,75 bbl. El factor del
medidor es 1,0008. Pasó crudo de 24,7 °API con 0,35 % de sedimentos y agua, a 95,5 °F y 85 psig en
promedio. ¿Cuántos barriles netos se entregaron?

## Datos

| Campo | Escribe | Por qué |
|---|---|---|
| Volumen indicado | Lecturas de apertura y cierre | El tiquete trae las dos |
| Lectura de apertura (MRo) (bbl) | 482150,20 | El contador al empezar |
| Lectura de cierre (MRc) (bbl) | 490386,75 | El contador al terminar |
| Factor del medidor (MF, opcional) | 1,0008 | De la última prueba del medidor |
| Temperatura promedio en el medidor (°F) | 95,5 | Promedio ponderado por flujo |
| Presión promedio en el medidor (opcional) | 85 | En psig, también ponderada |
| Densidad | 24,7 | En °API a 60 °F |
| Sedimentos y agua, % (opcional) | 0,35 | Del muestreador de la entrega |

## Qué hace la calculadora

1. Resta las lecturas: es el volumen indicado, **IV**.
2. Lo corrige por el factor del medidor. Con 1,0008, el medidor cuenta un poco menos de lo que pasa.
3. Lo lleva a 60 °F y 0 psig con el CTL y el CPL: queda el volumen bruto a la base, **GSV**.
4. Descuenta los sedimentos y el agua: queda el volumen neto, **NSV**.

En un tiquete cada factor y cada volumen se redondea antes de seguir, para que las dos partes lleguen
al mismo número con cualquier calculadora.

| Paso en la pantalla | Qué es | Valor |
|---|---|---|
| Volumen indicado, cierre menos apertura | Lo que contó el medidor | 8236,55 bbl |
| CTL a 6 decimales | Factor por temperatura | 0,985148 |
| CPL a 6 decimales | Factor por presión | 1,000405 |
| Corrección por sedimentos y agua (CSW) | Lo que no es agua ni sedimento | 0,99650 |

## Resultado

| En la pantalla | Valor |
|---|---|
| IV (bbl) | 8236,55 bbl |
| GV (bbl) | 8243,14 bbl |
| GSV (bbl) | 8124,00 bbl |
| NSV (bbl) | **8095,57 bbl** |
| SWV (bbl) | 28,43 bbl |

## Cómo se lee

El contador dijo 8236,55 bbl y se entregaron 8095,57 bbl netos. Casi toda la diferencia es
temperatura. Los 28,43 bbl son sedimentos y agua: pasaron por el medidor, pero no son crudo.

## Error común

- **Promediar la temperatura por tiempo.** La norma pide el promedio ponderado por flujo: una hora con
  la línea casi parada no puede pesar igual que una a todo caudal.
- **Aplicar el factor dos veces.** Si el computador de flujo ya lo aplicó, aquí va 1,0000 o se deja
  vacío.
- **Repetir la cuenta sin redondear.** En un tiquete no es más exacto: es otro número.

## Pruébalo

Más abajo, en «Prueba del medidor», escribe las corridas de una prueba y mira si repiten.
