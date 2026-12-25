# Pendientes

Lo que está en curso, lo que espera una decisión de Willy y lo que falta comprobar. Las ideas y lo
que no urge están en [MEJORAS-FUTURAS.md](MEJORAS-FUTURAS.md); lo cerrado, en
[COMPLETADOS.md](COMPLETADOS.md).

**Decisión pendiente** significa que no se toca hasta que Willy decida. Estado al 24 de diciembre
de 2026, versión 0.10.0 publicada (PR 39 a 42 unidos): botón «Más» y las calculadoras Probador,
Estadística y Medición marina, solo en la web.

---

## Siguiente

- [ ] **Método continuo de 12.2** (cálculo en cada ciclo del computador de flujo): sin ejemplo
      comprobable en la norma; queda sin hacer.
- [ ] **GLP y LGN** (MPMS 11.2.2, 11.2.4 y 11.2.5), al final de la lista. 11.2.4 necesita su Tabla 2
      entera y 11.2.5 su Tabla 1 entera: no se publican hasta aclarar la licencia con API. 11.2.2 usa
      solo las constantes de sus ecuaciones.

## Revisión de la 0.10.0: puntos bajos

Encontrados por la revisión del 24 de diciembre; ninguno cambia un resultado de la norma.

- [ ] Ligar cada error a su campo (aria-invalid y aria-describedby) y dar región viva a Conversiones.
- [ ] Región viva corta con el resultado, en lugar de toda la columna.
- [ ] Quitar el aviso de un enlace con problema cuando se corrige el dato.
- [ ] Tipo A: el % con la media sin redondear y aviso con media cero.
- [ ] Prueba del medidor: error si la pared es más gruesa que el tubo.
- [ ] Endurecer los permisos del CI y la firma de los APK de prueba (detalle fuera del repo).
- [ ] Quitar el signo del cero («-0,00») en Tanque y Conversiones.
- [ ] Etanol con volumen 0: no culpar a la temperatura.
- [ ] Repetibilidad del Medidor: IMF con 6 decimales.
- [ ] Redondear el valor en los mensajes de rango.
- [ ] Distinguir campo vacío de texto ilegible en Gravedad API, VCF y Densidad en línea.
- [ ] Texto del aviso de `sin-vidrio=1`: la calculadora que nombra ya existe.
- [ ] Pasos de Agua y etanol en inglés y portugués sin palabras en español.
- [ ] Un solo nombre en inglés para Densidad en línea.
- [ ] Tuteo parejo en Tanque.
- [ ] Mensajes de Estadística y VEF propios de cada modo.
- [ ] Ayuda de Android con su propio alcance (solo Gravedad API y VCF activas).
- [ ] VCF: el valor que llega de Gravedad API, con el separador del idioma.
- [ ] Densidad en línea: pedir la temperatura del medidor si solo hay presión.
- [ ] Enlace a VCF sin `ut`: misma regla que Gravedad API.
- [ ] Atributos ARIA del menú «Más» y de la barra del resultado.
- [ ] Tanque a 320 px y textos largos de desplegables.
- [ ] Temporizador de la barra del resultado por IntersectionObserver.
- [ ] Prueba del emulador que compruebe el resultado y toque por texto.
- [ ] Etanol y mezclas con el redondeo anotado para 11.3.3.
- [ ] README, DESIGN, guía y decisiones al día con la 0.10.x (tablas y conteos).
- [ ] Descripción de la web pública con las calculadoras nuevas.
- [ ] Pasos del Medidor con factor compuesto: decir por qué el CPL es 1.
- [ ] Etanol con presión enorme y Agua fuera de 0 a 100 °C: error en vez de solo aviso.
- [ ] Aviso cuando una presión negativa se toma como 0.
- [ ] Probador: la columna «Sin redondear» con el valor antes de redondear.
- [ ] Texto de «menos de una parte por millón» en Conversiones.
- [ ] Con un enlace y `ayuda=1`, «Volver» a la pantalla del enlace.
- [ ] «Copiado» se borra cuando cambian los datos.
- [ ] Título de la página según la calculadora.
- [ ] Agua y etanol a 360 px: apilar en vez de achicar la letra.
- [ ] Política de privacidad para la ficha de Play (página corta en la web).
- [ ] Biblioteca de Android sin información de depuración.
- [ ] Límite de tiempo y corridas simultáneas en el CI.
- [ ] Fijar las acciones del CI a una versión exacta (detalle fuera del repo).

## Antes de publicar en Google Play

- [ ] **Licencia de las normas** · **decisión pendiente**. Preguntar a API si una app gratuita, de
      estudio y con código propio que implementa los procedimientos de MPMS 11.1, sin su texto ni
      sus tablas, necesita permiso o licencia; si cambia la respuesta cuando lleva una tabla de
      coeficientes entera (por ejemplo, la Tabla 2 de 11.2.4), y si se puede nombrar la norma en la
      app y en la ficha de Play.
- [ ] **Llave de subida.** Paso de Willy: crearla y cargar los cuatro secretos del repo
      (`ANDROID_KEYSTORE_BASE64`, `ANDROID_KEYSTORE_PASSWORD`, `ANDROID_KEY_ALIAS`,
      `ANDROID_KEY_PASSWORD`). Sin ellos el AAB se firma con una llave de prueba y no sirve para
      subirlo.
- [ ] **Identidad en Play Console.** Paso de Willy.

## Falta comprobar

- [ ] **La app de Android en un teléfono real** (0.8.5: solo Gravedad API y VCF activas, vista
      compacta y «Copiar pasos» en el WebView). En el emulador de CI abre, las tarjetas
      «Próximamente» dejan la app en el inicio y Atrás funciona; en la web pública el botón copia
      bien.
- [ ] **El programa de línea de comandos de la skill de normas** no está en este repo: vive como
      parche fuera de él. Decidir si entra, porque sin él otra sesión no puede rehacer la skill.
