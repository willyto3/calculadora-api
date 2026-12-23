# Pendientes

Lo que está en curso, lo que espera una decisión de Willy y lo que falta comprobar. Las ideas y lo
que no urge están en [MEJORAS-FUTURAS.md](MEJORAS-FUTURAS.md); lo cerrado, en
[COMPLETADOS.md](COMPLETADOS.md).

**Decisión pendiente** significa que no se toca hasta que Willy decida. Estado al 22 de diciembre
de 2026, versión 0.6.1 publicada.

---

## Siguiente

- [ ] **API MPMS 11.5** dentro de Conversiones («Masa y volumen»), con el encabezado de la tabla
      IPTS-68 corregido (4 decimales de §11.1.5.2). En su pull request, espera aprobación.
- [ ] **Calculadora 5: GLP y LGN** (MPMS 11.2.2, 11.2.4 y 11.2.5), versión 0.7.0.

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

- [ ] **La versión 0.6.1 en un teléfono real**, con la pantalla de inicio, también «Copiar pasos» en el WebView de Android.
      En la web pública (navegador de escritorio) el botón copia bien.
- [ ] **El programa de línea de comandos de la skill de normas** no está en este repo: vive como
      parche fuera de él. Decidir si entra, porque sin él otra sesión no puede rehacer la skill.
