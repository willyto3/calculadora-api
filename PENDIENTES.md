# Pendientes

Lo que está en curso, lo que espera una decisión de Willy y lo que falta comprobar. Las ideas y lo
que no urge están en [MEJORAS-FUTURAS.md](MEJORAS-FUTURAS.md); lo cerrado, en
[COMPLETADOS.md](COMPLETADOS.md).

**Decisión pendiente** significa que no se toca hasta que Willy decida. Estado al 24 de diciembre
de 2026, versión 0.9.2 publicada (PR 32 a 38 unidos). Los pull request abiertos esperan su
aprobación.

---

## Siguiente

- [ ] **Botón «Más» en la barra de pestañas** (decisión de Willy, 24 dic): fijas Gravedad API,
      VCF, Densidad en línea y la que esté abierta; el resto en la lista.
- [ ] **Pantallas de 12.2.4, 13.2, 13.3, 17.9 y 17.4**: el cálculo ya está en el núcleo con sus
      ejemplos; las pantallas van después del botón «Más».
- [ ] **Método continuo de 12.2** (cálculo en cada ciclo del computador de flujo): sin ejemplo
      comprobable en la norma; queda sin hacer.
- [ ] **GLP y LGN** (MPMS 11.2.2, 11.2.4 y 11.2.5), al final de la lista. 11.2.4 necesita su Tabla 2
      entera y 11.2.5 su Tabla 1 entera: no se publican hasta aclarar la licencia con API. 11.2.2 usa
      solo las constantes de sus ecuaciones.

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
