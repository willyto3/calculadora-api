# Ficha de Google Play: Calculadora API

Textos y archivos para crear la app en Play Console. Revisa y ajusta antes de pegarlos.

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

Próximamente en la app: densidad en línea, conversiones de masa y volumen, tanques, y agua y
etanol.

Funciona sin conexión a internet y no pide registro.

Desarrollada por Black Dog Solutions.

## Archivos

- `icono-512.png`: ícono de la ficha, 512 × 512.
- `grafico-destacado-1024x500.png`: gráfico destacado, 1024 × 500.
- Capturas de teléfono: rama `android-emulator` (1080 × 1920, Pixel 2 emulado).

## Seguridad de los datos (respuesta sugerida)

Según el código, la app no envía datos a ningún servidor, no usa cuentas ni analítica y
calcula todo en el teléfono. La respuesta sugerida en el formulario es "No recopila ni
comparte datos". Confírmala si agregas librerías o servicios.
