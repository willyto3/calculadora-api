# Ficha de Google Play: Calculadora API

Textos y archivos para crear la app en Play Console, en español (idioma predeterminado), inglés y
portugués. Revisa y ajusta antes de pegarlos.

Al inicio la app de Android trae solo Gravedad API y Volumen (VCF); las demás se ven como
«Próximamente» (`form::ANDROID_ACTIVE`). La ficha y el gráfico destacado anuncian solo esas
dos. Al activar otra calculadora, actualiza esta ficha y la línea del gráfico en
`tools/logo_gota.py`.

## Datos de la app

| Campo | Valor |
|---|---|
| Nombre (máx. 30) | Calculadora API |
| Id. del paquete | com.blackdogsolutions.calculadoraapi |
| Categoría | Herramientas |
| Idioma predeterminado | Español (Latinoamérica), es-419 |
| Precio | Gratis |

## Descripción breve (máx. 80)

Gravedad API y VCF con ASTM D1298 y API MPMS 11.1, con los pasos del cálculo.

## Descripción completa

Calculadora para la medición de hidrocarburos líquidos (crudo, productos refinados y
lubricantes), pensada para el laboratorio y el campo. Cada resultado trae sus pasos, con la
sección de la norma, para comprobarlo.

Dos calculadoras:
• Gravedad API: lectura de hidrómetro de vidrio con ASTM D1298 (API MPMS 9.1), sección 10,
  con certificados, menisco, promedio de temperaturas y corrección del vidrio, llevada a
  60 °F, 15 °C o 20 °C.
• Volumen (VCF): CTL, CPL y CTPL con API MPMS 11.1-2004, y el volumen a la base.

Comparte el resultado como imagen con las apps de mensajería o correo del teléfono.

Próximamente en la app: densidad en línea, conversiones de masa y volumen, tanques, agua y
etanol, medidor, probador, estadística y medición marina.

Funciona sin conexión a internet y no pide registro.

Desarrollada por Black Dog Solutions.

## Inglés (en-US)

Traducción para agregarla en Play Console como idioma de la ficha. El nombre queda igual.

**Nombre:** Calculadora API

**Descripción breve:**

API gravity and VCF with ASTM D1298 and API MPMS 11.1, with calculation steps.

**Descripción completa:**

Calculator for liquid hydrocarbon measurement (crude oil, refined products and lubricants),
made for the laboratory and the field. Every result comes with its steps and the section of the
standard, so you can check it.

Two calculators:
• API gravity: glass hydrometer reading with ASTM D1298 (API MPMS 9.1), section 10, with
  certificates, meniscus, average of temperatures and glass correction, taken to 60 °F, 15 °C
  or 20 °C.
• Volume (VCF): CTL, CPL and CTPL with API MPMS 11.1-2004, and the volume at base conditions.

Share the result as an image through the messaging or email apps on your phone.

Coming soon in the app: line density, mass and volume conversions, tanks, water and ethanol,
meter, prover, statistics and marine measurement.

Works without an internet connection and needs no sign-up.

Developed by Black Dog Solutions.

## Portugués (pt-BR)

**Nombre:** Calculadora API

**Descripción breve:**

Gravidade API e VCF com ASTM D1298 e API MPMS 11.1, com os passos do cálculo.

**Descripción completa:**

Calculadora para a medição de hidrocarbonetos líquidos (petróleo, produtos refinados e
lubrificantes), pensada para o laboratório e o campo. Cada resultado traz seus passos, com a
seção da norma, para conferi-lo.

Duas calculadoras:
• Gravidade API: leitura de densímetro de vidro com ASTM D1298 (API MPMS 9.1), seção 10, com
  certificados, menisco, média das temperaturas e correção do vidro, levada a 60 °F, 15 °C ou
  20 °C.
• Volume (VCF): CTL, CPL e CTPL com API MPMS 11.1-2004, e o volume nas condições base.

Compartilhe o resultado como imagem pelos apps de mensagens ou e-mail do telefone.

Em breve no app: densidade em linha, conversões de massa e volume, tanques, água e etanol,
medidor, provador, estatística e medição marítima.

Funciona sem conexão com a internet e não pede cadastro.

Desenvolvida pela Black Dog Solutions.

## Archivos

- `icono-512.png`: ícono de la ficha, 512 × 512.
- `grafico-destacado-1024x500.png`: gráfico destacado, 1024 × 500. En inglés,
  `grafico-destacado-1024x500-en.png`; en portugués, `grafico-destacado-1024x500-pt.png`
  (los tres salen de `tools/logo_gota.py`).
- Capturas de teléfono: rama `android-emulator` (1080 × 1920, Pixel 2 emulado).

## Seguridad de los datos (respuesta sugerida)

Según el código, la app no envía datos a ningún servidor, no usa cuentas ni analítica y
calcula todo en el teléfono. La respuesta sugerida en el formulario es "No recopila ni
comparte datos". Confírmala si agregas librerías o servicios.
