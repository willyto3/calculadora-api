# Calculadora API: diseño

Sigue la Guía de diseño de Black Dog Solutions en modo **Operar**. Los tokens están en
`app/assets/main.css`; aquí van las decisiones y lo que es propio de este proyecto.

## Decisiones de marca (pendientes en la guía; se conserva lo actual)

| Decisión | Valor en este proyecto |
|---|---|
| Acento | Naranja óxido: `#b5581b` claro, `#e88a4a` oscuro |
| Tipografía | Fuentes del sistema (`system-ui`, Roboto en Android) |
| Tema por defecto | Sigue al sistema (`prefers-color-scheme`; DayNight en Android) |
| Componentes en Android | CSS propio dentro de la WebView |

## Color (contraste medido sobre la tarjeta, claro / oscuro)

| Rol | Token | Claro | Oscuro |
|---|---|---|---|
| Texto | `--text` | 16,5:1 | 13,7:1 |
| Secundario | `--muted` | 6,0:1 | 6,7:1 |
| Acento | `--accent` | 4,8:1 | 6,2:1 |
| Texto sobre acento | `--on-accent` | 4,8:1 | 7,0:1 |
| Borde de control | `--control-border` | 3,4:1 | 3,7:1 |
| Foco | `--focus` | 6,1:1 | 7,6:1 |
| Error | `--error` | 6,5:1 | 6,4:1 |
| Advertencia | `--warning` | 7,1:1 | 9,4:1 |
| Éxito | `--success` | 5,8:1 | 9,3:1 |
| Información | `--info` | 6,1:1 | 7,6:1 |

`--border` (1,4:1) queda solo para el borde decorativo de las tarjetas.

## Tipografía

Título 1,6 rem/700 · sección 1,25 rem/600 · cuerpo 1 rem · secundario 0,875 rem (14 px) ·
resultado 2,5 rem/700. Interlineado 1,5. Cifras tabulares en resultados y pasos.

## Espaciado y tamaños

Escala base 4 (`--space-1` a `--space-12`). Tarjetas con borde, sin sombra; radio 12 px en
tarjetas y 8 px en controles. Objetivos táctiles de 48 px (`--target`).

## Propio de este proyecto

- **Pantalla de carga en Android:** pedida por el cliente. La guía pide abrir directo en la
  tarea; el encargo manda. Dura 1,4 s y la barra se detiene sola.
- **Cuadrícula de lectura:** lectura (2 filas) | temperatura inicial y final | unidad (2 filas).
- **Números:** coma decimal en español y portugués, punto en inglés; la entrada acepta ambos.
- **Dos columnas** desde 900 px: datos a la izquierda, resultados a la derecha.
