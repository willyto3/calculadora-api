# 18. Medidor maestro: probar al que va a probar a otros

**Norma:** API MPMS 12.2.5 (2001, R2016) §9 y §12.1.1.
**Ábrelo con los datos puestos:** [Medidor maestro](https://willyto3.github.io/calculadora-api/?pantalla=medidor-maestro&modo=mmf&liq=crudo&api=32&nkf=8400&pat=interno&bpvm=10.0520&gc=18.6&id=19.25&wt=0.375&e=30000000&rin=84.2%2062%2084171%2084.3%2070%0A84.2%2062%2084178%2084.3%2070%0A84.3%2062%2084180%2084.4%2070%0A84.3%2062%2084173%2084.4%2070%0A84.3%2062%2084176%2084.4%2070&met=factores&pasos=1)

## La pregunta

Vas a calibrar un probador de campo con un medidor maestro. Antes hay que saber cuánto se equivoca el
medidor maestro, y para eso se prueba contra un probador maestro. Se hicieron cinco corridas seguidas con
crudo de 32,0 °API. ¿Cuál es su factor?

## Datos

| Campo | Escribe | Por qué |
|---|---|---|
| Qué se calcula | 1. Factor del medidor maestro | El primero de los tres pasos |
| Líquido | Crudo | Para los factores de temperatura y presión |
| °API a 60 °F | 32 | Del crudo de la prueba |
| Factor K nominal del maestro (pulsos/bbl) | 8400 | El del fabricante: no se cambia |
| Volumen base, BPVmp (bbl) | 10,0520 | Del certificado del probador maestro |
| Coef. cúbico, Gc (×10⁻⁶ /°F) | 18,6 | El probador es de acero al carbono |
| Diámetro interior, ID (in) | 19,25 | Para el efecto de la presión |
| Espesor, WT (in) | 0,375 | Lo mismo |
| Módulo de elasticidad, E (psi) | 30000000 | Lo mismo |
| Corridas: Tmp, Pmp, pulsos, Tmm y Pmm por renglón | 84,2 62 84171 84,3 70 | Corrida 1 |
| Corridas: Tmp, Pmp, pulsos, Tmm y Pmm por renglón | 84,2 62 84178 84,3 70 | Corrida 2 |
| Corridas: Tmp, Pmp, pulsos, Tmm y Pmm por renglón | 84,3 62 84180 84,4 70 | Corrida 3 |
| Corridas: Tmp, Pmp, pulsos, Tmm y Pmm por renglón | 84,3 62 84173 84,4 70 | Corrida 4 |
| Corridas: Tmp, Pmp, pulsos, Tmm y Pmm por renglón | 84,3 62 84176 84,4 70 | Corrida 5 |

En cada corrida van la temperatura (°F) y la presión (psig) del probador, los pulsos, y la temperatura y
la presión del medidor.

## Qué hace la calculadora

1. Lleva el volumen del probador a 60 °F y 0 psig: corrige el acero y el crudo.
2. Convierte los pulsos en barriles con el factor K y los lleva también a 60 °F y 0 psig.
3. Divide lo que cabía en el probador entre lo que dijo el medidor. Es el factor de esa corrida.
4. Promedia las cinco corridas y revisa que repitan.

| Paso en la pantalla | Qué es | Valor |
|---|---|---|
| Corrida 1, GSVmp | Lo que pasó, según el probador | 9,94934 bbl |
| Corrida 1, ISVmm | Lo que pasó, según el medidor | 9,91249 bbl |

## Resultado

| En la pantalla | Valor |
|---|---|
| Factor del medidor maestro (MMF) | **1,003666** |
| Rango (%) | 0,010 % |
| Corrida 1 | 1,003718 |
| Corrida 3 | 1,003618 |

## Cómo se lee

El medidor maestro cuenta un poco menos de lo que pasa: hay que multiplicarlo por 1,003666. Las cinco
corridas repiten dentro de 0,010 %, la mitad de lo que se permite (0,020 %), así que el factor sirve. Un
factor lejos de 1 no es problema. Lo grave sería que no repitiera.

## Error común

- **Escoger las cinco mejores corridas.** Tienen que ser seguidas, de un máximo de diez.
- **Cambiar el factor K para que el MMF dé 1.** El K se deja fijo, para poder comparar con las pruebas
  anteriores.
- **Probar solo antes.** Al terminar con el probador de campo se prueba otra vez y los dos factores
  tienen que coincidir dentro de 0,020 %.

## Pruébalo

Sigue con «2. Corridas del probador» y «3. Volumen base (BPV)», los otros dos pasos de la misma pantalla.
