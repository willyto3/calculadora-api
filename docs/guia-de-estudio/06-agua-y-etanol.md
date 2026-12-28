# 6. Agua y etanol: volumen de agua a 15 °C

**Norma:** API MPMS 11.4.1 (2018) §6.
**Ábrelo con los datos puestos:** [Agua y etanol](https://willyto3.github.io/calculadora-api/?pantalla=agua-etanol&modo=agua&base=15C&t=29.5&ut=C&p=250&up=kpa&v=12500&pasos=1)

## La pregunta

Para una calibración pasaron 12 500 litros de agua limpia a 29,5 °C y 250 kPa. ¿Cuántos litros son a
15 °C y sin presión?

## Datos

| Campo | Escribe | Por qué |
|---|---|---|
| Elige el fluido | Agua | Esta norma es solo para agua limpia |
| Cálculo | Densidad y CTPL | Lo que lleva el volumen a la base |
| Base | 15 °C | La que pide el certificado |
| Temperatura (°C) | 29,5 | Entre 1 y 40 °C vale la ecuación de la norma |
| Presión manométrica | 250 | En kPa |
| Volumen observado | 12500 | En litros: el resultado sale igual |

## Qué hace la calculadora

1. Halla la densidad del agua a 29,5 °C.
2. La divide por la densidad del agua a 15 °C: es el CTL.
3. Halla cuánto la aprietan los 250 kPa: es el CPL.
4. Multiplica los dos y luego el volumen.

| Paso en la pantalla | Qué es | Valor |
|---|---|---|
| Densidad del agua a t | A 29,5 °C y presión atmosférica | 995,798 kg/m³ |
| CTL | Factor por temperatura | 0,996693 |
| CPL | Factor por presión | 1,000112 |
| CTPL redondeado | Los dos juntos, a seis decimales | 0,996805 |

## Resultado

| En la pantalla | Valor |
|---|---|
| Densidad a 15 °C (kg/m³) | 999,102 kg/m³ |
| Densidad a t y P (kg/m³) | 995,910 kg/m³ |
| CTPL | **0,996805** |
| Volumen a 15 °C | **12460,063** |

## Cómo se lee

Son 12 460,063 L a 15 °C: unos 40 L menos. El agua se dilata mucho menos que un crudo: entre estas
temperaturas, cada grado cambia el volumen del crudo del ejemplo 2 unas tres veces más.

## Error común

- **Usar las tablas del crudo.** El agua no sigue MPMS 11.1: tiene su propia ecuación.
- **Suponer que el agua pesa 1000 kg/m³.** A 15 °C son 999,102, y en una calibración esa diferencia
  cuenta.
- **Usar agua salada o de producción.** Es más densa y esta norma no la cubre.

## Pruébalo

Cambia el fluido a «Etanol» o a «Mezcla con gasolina»: usan otras normas (MPMS 11.3.3 y 11.3.4) con
la misma temperatura, presión y volumen. Con «CTDW de probador» sale el factor del ejemplo 8.
