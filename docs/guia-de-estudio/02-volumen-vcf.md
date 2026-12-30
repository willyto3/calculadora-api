# 2. Volumen (VCF): cuántos barriles son a 60 °F

**Norma:** API MPMS 11.1-2004 §11.1.6.1, con la adenda 2 (2019, §11.1.3.9).
**Ábrelo con los datos puestos:** [Volumen (VCF)](https://willyto3.github.io/calculadora-api/?pantalla=vcf&api=24.7&t=98.6&ut=F&p=45&up=psig&grupo=crudo&base=60F&v=8250&pasos=1)

## La pregunta

Por una línea pasaron 8250 barriles del crudo de 24,7 °API del ejemplo 1. Iban a 98,6 °F y 45 psig.
Los barriles se pagan a 60 °F y sin presión. ¿Cuántos son?

## Datos

| Campo | Escribe | Por qué |
|---|---|---|
| Densidad base | °API a 60 °F | La densidad ya está en la base |
| Valor | 24,7 | El resultado del ejemplo 1 |
| Grupo de producto | Crudo | Decide cómo se dilata |
| Temperatura del líquido | 98,6 | En °F, donde se midió el volumen |
| Presión manométrica | 45 | En psig, donde se midió el volumen |
| Volumen medido a t y P | 8250 | En barriles: el resultado sale en la misma unidad |

## Qué hace la calculadora

1. Pasa los 24,7 °API a densidad a 60 °F.
2. Con esa densidad halla cuánto se dilata este crudo por cada grado: es el coeficiente α60.
3. Compara la temperatura con 60 °F y saca el **CTL**, el factor por temperatura. Es menor que 1
   porque el crudo caliente está inflado.
4. Halla cuánto se comprime y saca el **CPL**, el factor por presión. Es mayor que 1, y por poco: la
   presión lo había apretado.
5. Multiplica los dos y obtiene el **CTPL**, que en el gremio se llama VCF.
6. Multiplica el volumen medido por el CTPL sin redondear.

| Paso en la pantalla | Qué es | Valor |
|---|---|---|
| Densidad a 60 °F (ρ60) | La base, en densidad | 904,9985 kg/m³ |
| Coeficiente de expansión térmica a 60 °F (α60) | Lo que crece por grado | 0,00041646 1/°F |
| Diferencia de temperatura | Grados por encima de 60 °F, en la escala que usa la norma | 38,6101 °F |
| CTL de 60 °F a t | Factor por temperatura | 0,983845 |
| CPL | Factor por presión | 1,000216 |
| CTPL = CTL · CPL | Los dos juntos | 0,984058 |

## Resultado

| En la pantalla | Valor |
|---|---|
| CTPL (VCF) | **0,98406** |
| Volumen a la base | **8118,480** |
| Densidad a t y P | 890,6 kg/m³ |

## Cómo se lee

Los 8250 bbl que pasaron por la línea son 8118,480 bbl a 60 °F y 0 psig. Los que faltan no se
perdieron: eran espacio que el crudo ocupaba por estar caliente. La masa es la misma.

## Error común

- **Escribir la densidad caliente.** Aquí va la de la base. Si lo que tienes es una lectura a otra
  temperatura, pasa primero por Gravedad API (hidrómetro) o por Densidad en línea (densímetro).
- **Dividir en vez de multiplicar.** Para ir a la base se multiplica. Con el líquido a más de 60 °F el
  volumen a la base tiene que salir menor.
- **Extrañarse por el último decimal.** Con el VCF de cinco decimales, a mano da 8118,495: la
  pantalla usa el factor sin redondear, como pide la adenda 2.

## Pruébalo

Baja la temperatura a 60 °F y la presión a 0: el VCF queda en 1 y el volumen no cambia.
