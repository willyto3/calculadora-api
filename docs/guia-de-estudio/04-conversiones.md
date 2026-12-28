# 4. Conversiones: de barriles a toneladas de báscula

**Norma:** API MPMS 11.5.1 (2009) y API MPMS 11.1-2004.
**Ábrelo con los datos puestos:** [Conversiones](https://willyto3.github.io/calculadora-api/?pantalla=conversiones&md=24.7&umd=api&grupo=crudo&q=5000&uq=bbl&masa=aire), en la tarjeta «Masa y volumen».

## La pregunta

Vas a despachar 5000 barriles, ya llevados a 60 °F, de un crudo de 24,7 °API. ¿Cuántas toneladas
métricas debería marcar una báscula?

## Datos

| Campo | Escribe | Por qué |
|---|---|---|
| Densidad | 24,7 | En °API a 60 °F |
| Grupo de producto | Crudo | Para pasar de 60 °F a 15 °C |
| Cantidad (opcional) | 5000 | En bbl a 60 °F |
| Masas | En aire (peso de báscula) | La báscula pesa dentro del aire |

## Qué hace la calculadora

1. Pasa los °API a densidad a 60 °F.
2. Le quita el empuje del aire, que sostiene un poco al líquido, igual que el agua a un nadador. Queda
   la densidad que «ve» una báscula.
3. Multiplica por el volumen y lo da en todas las unidades a la vez.
4. Con el VCF de MPMS 11.1 da también el volumen a 15 °C, porque los metros cúbicos van por esa
   base.

## Resultado

| En la pantalla | Valor |
|---|---|
| kg/m³ @ 60 °F | 905,00 kg/m³ |
| kg/m³ @ 15 °C, en aire | 904,31 kg/m³ |
| m³ @ 15 °C | 794,603 m³ |
| MT | **718,5707 MT** |
| lb | 1584177,3 lb |
| MT/bbl | 0,1437141429 MT/bbl |
| bbl/MT | 6,958257410 bbl/MT |

## Cómo se lee

Los 5000 bbl pesan 718,5707 MT en una báscula. El factor MT/bbl sirve para cualquier otra cantidad
del mismo crudo: basta multiplicarlo por los barriles a 60 °F.

## Error común

- **Mezclar masa en vacío y peso en aire.** Con «En vacío» salen 719,4163 MT, casi una tonelada más.
  Los dos números son correctos y responden preguntas distintas: di siempre cuál usaste.
- **Meter barriles calientes.** La cantidad va a 60 °F. Si la tienes a la temperatura del tanque o de
  la línea, llévala antes a la base en Volumen (VCF).
- **Confundir toneladas.** MT es la métrica (1000 kg), LT la larga y ST la corta.

## Pruébalo

Cambia las masas a «En vacío» y mira cuánto pesa el aire. Las otras tarjetas de esta pantalla cambian
unidades sueltas: temperatura, presión, densidad y α60.
