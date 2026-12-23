# Ficha de Google Play: Calculadora API

Textos y archivos para crear la app en Play Console. Revisa y ajusta antes de pegarlos.

## Datos de la app

| Campo | Valor |
|---|---|
| Nombre (máx. 30) | Calculadora API |
| Id. del paquete | com.blackdogsolutions.calculadoraapi |
| Categoría | Herramientas |
| Idioma predeterminado | Español (Latinoamérica), es-419 |
| Precio | Gratis |

## Descripción breve (máx. 80)

Gravedad API, VCF, tanques, agua y etanol con ASTM D1298 y API MPMS.

## Descripción completa

Calculadora para la medición de hidrocarburos líquidos (crudo, productos refinados y
lubricantes), pensada para el laboratorio y el campo. Cada resultado trae sus pasos, con la
sección de la norma, para comprobarlo.

Seis calculadoras:
• Gravedad API: lectura de hidrómetro de vidrio con ASTM D1298 (API MPMS 9.1), sección 10,
  con certificados, menisco, promedio de temperaturas y corrección del vidrio, llevada a
  60 °F, 15 °C o 20 °C.
• Volumen (VCF): CTL, CPL y CTPL con API MPMS 11.1-2004, y el volumen a la base.
• Densidad en línea: densímetro en línea o digital de laboratorio a su temperatura y
  presión, con la condición del medidor.
• Conversiones: unidades de API MPMS 11.1, escala IPTS-68, y masa y volumen con API MPMS 11.5.
• Tanque: tanque en tierra con API MPMS 12.1.1, de la tabla de aforo al volumen neto y al
  peso o la masa.
• Agua y etanol: densidad y CTPL del agua con API MPMS 11.4.1 (y el CTDW de probadores),
  etanol combustible con API MPMS 11.3.3 y mezclas de gasolina y etanol con API MPMS 11.3.4.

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
