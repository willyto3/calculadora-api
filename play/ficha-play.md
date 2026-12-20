# Ficha de Google Play: Calculadora API

Textos y archivos para crear la app en Play Console. Revisa y ajusta antes de pegarlos.

## Datos de la app

| Campo | Valor |
|---|---|
| Nombre (máx. 30) | Calculadora API · ASTM D1298 |
| Id. del paquete | com.blackdogsolutions.calculadoraapi |
| Categoría | Herramientas |
| Idioma predeterminado | Español (Latinoamérica), es-419 |
| Precio | Gratis |

## Descripción breve (máx. 80)

Gravedad API y densidad a 15 °C con ASTM D1298 y API MPMS 11.1.

## Descripción completa

Calculadora de gravedad API para crudo y productos del petróleo, pensada para el
laboratorio y el campo.

Ingresa la lectura del hidrómetro y la temperatura, y obtén al instante:
• Gravedad API a 60 °F, densidad relativa 60/60 °F y densidad a 15 °C y 20 °C.
• Factor de corrección de volumen (CTL, CPL y CTPL) a la temperatura y presión que elijas.

Sigue el procedimiento de ASTM D1298 (API MPMS 9.1), sección 10:
• Corrección del certificado del termómetro y del hidrómetro.
• Temperatura inicial y final, con su promedio y aviso si difieren más de 0.05 °C.
• Corrección de menisco y corrección por expansión del vidrio del hidrómetro.

El paso a condiciones base y el VCF usan API MPMS 11.1-2004 (tablas A para crudo, B para
productos refinados y D para lubricantes).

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
