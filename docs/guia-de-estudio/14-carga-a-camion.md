# 14. Carga a camión: el neto y su más o menos

**Norma:** API MPMS 18.2 (2016) §13.2 y Anexo B, con API MPMS 11.1-2004.
**Ábrelo con los datos puestos:** [Carga a camión](https://willyto3.github.io/calculadora-api/?pantalla=camion&modo=estatico&lo=17.5&lc=9.25&dl=0.01&lt=20&dlt=0.01&api=33.4&dapi=0.1&t=86&dt=0.5&p=0&dp=0&sw=0.25&dsw=0.05&pasos=1)

## La pregunta

Un camión carga crudo de un tanque de campo. El nivel baja de 17,5 a 9,25 ft y la tabla da 20 bbl por
pie. El crudo es de 33,4 °API, está a 86 °F y trae 0,25 % de sedimentos y agua. ¿Cuántos barriles netos
se llevó, y qué tan seguro es ese número?

## Datos

| Campo | Escribe | Por qué |
|---|---|---|
| Cómo se mide | Con niveles del tanque (estático) | El camión no tiene medidor |
| Nivel antes de cargar | 17,5 | En ft |
| Nivel después de cargar | 9,25 | En ft |
| Tabla de aforo (bbl por unidad de nivel) | 20 | bbl por ft |
| ± de cada nivel | 0,01 | En ft, según el equipo de nivel |
| ± de la tabla | 0,01 | En bbl por ft |
| °API a 60 °F | 33,4 | Del laboratorio |
| ± de la °API | 0,1 | Lo que puede variar |
| Temperatura promedio (°F) | 86 | Del crudo en el tanque |
| ± de la temperatura (°F) | 0,5 | Según el termómetro |
| Presión promedio (psig, opcional) | 0 | El tanque está a presión atmosférica |
| ± de la presión (psig) | 0 | No aplica |
| Agua y sedimento (% vol) | 0,25 | De la muestra |
| ± del S&W (% vol) | 0,05 | Lo que puede variar |

## Qué hace la calculadora

1. Multiplica lo que bajó el nivel por la tabla: es el volumen bruto observado, **GOV**.
2. Lo lleva a 60 °F y le descuenta los sedimentos y el agua, como en el ejemplo del tanque.
3. Aparte, calcula cuánto mueve al resultado cada ±: el del nivel, el de la temperatura, el de la
   densidad y el de la muestra.
4. Los junta. No los suma uno tras otro, porque sería mala suerte que todos fallaran hacia el mismo
   lado: los combina como manda la estadística.

| Paso en la pantalla | Qué es | Valor |
|---|---|---|
| Bruto observado (GOV, bbl) | Lo que bajó el tanque | 165,00 bbl |
| CTL, crudo | Factor por temperatura | 0,987886 |
| CSW | Lo que no es agua ni sedimento | 0,99750 |

## Resultado

| En la pantalla | Valor |
|---|---|
| Volumen neto (NSV, bbl) | **162,59 ± 0,41 bbl** |
| ± del neto (%) | 0,25 % |
| Bruto a 60 °F y 0 psig (GSV, bbl) | 163,00 ± 0,40 bbl |
| Bruto observado (GOV, bbl) | 165,00 ± 0,40 bbl |
| Volumen medido | 92,5 % |
| Temperatura (CTL) | 3,5 % |
| Agua y sedimento (CSW) | 4,0 % |

## Cómo se lee

El camión se llevó 162,59 bbl netos, con 0,41 bbl de más o de menos. Los tres últimos renglones dicen
de dónde sale ese ±: el 92,5 % viene de medir el nivel. Comprar un termómetro mejor no serviría de casi
nada; medir mejor el nivel, sí.

## Error común

- **Escribir pies y pulgadas como decimales.** Nueve pies y tres pulgadas son 9,25 ft, no 9,3.
- **Dejar un ± en blanco.** Cuenta como cero y el resultado parece mejor de lo que es.
- **Cargar menos para «medir mejor».** Es al revés: el mismo error de nivel pesa más en una carga
  pequeña.

## Pruébalo

Baja el ± de cada nivel a la mitad y mira cómo cae el del neto. Haz lo mismo con la temperatura: casi
no se nota.
