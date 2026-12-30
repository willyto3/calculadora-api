# 1. Gravedad API: de la lectura del hidrómetro a la base

**Norma:** ASTM D1298-24 (API MPMS 9.1) §9 y §10.4, y API MPMS 11.1-2004 §11.1.6.2.
**Ábrelo con los datos puestos:** [Gravedad API](https://willyto3.github.io/calculadora-api/?tipo=api&valor=26.8&t=91.4&t2=91.4&ut=F&grupo=crudo&menisco=-0.1&cert-termometro=0.2&pasos=1)

## La pregunta

En el laboratorio sumergen un hidrómetro en una muestra de crudo oscuro y leen 26,8 °API con el
líquido a 91,4 °F. Ese 26,8 no es todavía la gravedad del crudo: caliente, el líquido ocupa más
espacio y parece más liviano. ¿Qué gravedad API tiene a 60 °F?

## Datos

| Campo | Escribe | Por qué |
|---|---|---|
| Tipo de lectura | Gravedad API (°API) | La escala del hidrómetro está en °API |
| Grupo de producto | Crudo | Decide cómo se dilata el líquido |
| Lectura (°API) | 26,8 | Tal como se leyó |
| Temp. inicial (°F) | 91,4 | Antes de leer |
| Temp. final (°F) | 91,4 | Después de leer; si cambian más de 0,05 °C hay que repetir |
| Menisco (°API) | -0,1 | El crudo es opaco: se lee arriba, donde el líquido moja el vástago |
| Certificado del termómetro (°F) | 0,2 | El certificado dice que marca 0,2 °F de menos |

## Qué hace la calculadora

1. Corrige lo que se leyó: el menisco se suma a la lectura y el certificado, a la temperatura.
2. Pasa los °API a densidad, porque las correcciones que siguen se aplican a la densidad.
3. Corrige el vidrio: el hidrómetro también se dilató y a 91,6 °F su escala ya no es la de 60 °F.
4. Busca la densidad a 60 °F que, llevada a 91,6 °F, da la que se midió. Lo hace por tanteo, con
   las reglas de MPMS 11.1 para crudo.
5. Vuelve a °API.

| Paso en la pantalla | Qué es | Valor |
|---|---|---|
| Lectura corregida | Lectura con el menisco | 26,7 °API |
| Paso 1: kg/m³ | La misma lectura en densidad | 893,557 kg/m³ |
| Paso 2: HYC | Factor del vidrio | 0,999590 |
| Paso 3: kg/m³ × HYC | Densidad del crudo a 91,6 °F | 893,191 kg/m³ |
| Paso 4b: DR 60/60 °F | Densidad relativa a la base | 0,906039 |
| Paso 4c: °API | El resultado sin redondear | 24,6742 °API |

## Resultado

| En la pantalla | Valor |
|---|---|
| Resultado a condiciones base | **24,7 °API** |
| Temperatura usada | 91,60 °F |
| Densidad relativa 60/60 °F | 0,9060 |
| Densidad a 60 °F | 905,1 kg/m³ |
| VCF observado → 60 °F | 0,98679 |

## Cómo se lee

El crudo es de 24,7 °API, no de 26,8. A 60 °F es más denso (905,1 kg/m³) que como estaba en la
probeta (893,2 kg/m³), y por eso su gravedad API baja. Los 60 °F no se escriben junto a los °API
porque ya van en la definición, pero en la densidad sí: 905,1 kg/m³ sin temperatura no dice nada.

## Error común

- **Poner el menisco con el signo contrario.** En °API la corrección resta y en kg/m³ suma. Arriba
  del menisco se lee una gravedad mayor que la real, y la escala de °API crece al revés que la de
  densidad.
- **Usar la lectura como si fuera el resultado.** Aquí serían 2,1 °API de más.

## Pruébalo

Cambia el grupo a «Productos» y deja lo demás igual: el resultado se mueve un poco, porque un
producto refinado no se dilata igual que un crudo.
