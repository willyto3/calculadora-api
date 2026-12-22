# Pendientes

Lo que está en curso, lo que espera una decisión de Willy y lo que falta comprobar. Las ideas y lo
que no urge están en [MEJORAS-FUTURAS.md](MEJORAS-FUTURAS.md); lo cerrado, en
[COMPLETADOS.md](COMPLETADOS.md).

**Decisión pendiente** significa que no se toca hasta que Willy decida. Estado al 22 de diciembre
de 2026, versión 0.5.3.

---

## Siguiente

- [ ] **Qué agregar a Densidad en línea** · **decisión pendiente**. Opciones, se puede elegir más
      de una:
      1. Botón que pasa la densidad base a la pantalla VCF, como en Gravedad API.
      2. Aviso cuando dos determinaciones del densímetro difieren más de 0,0002 g/mL (ASTM D4052).
      3. α60 dado, aplicaciones especiales de MPMS 11.1 (tablas C). El núcleo ya lo calcula; falta
         la pantalla.
      4. Nada por ahora.
- [ ] **Calculadora 4: Conversiones** (API MPMS 11.5 más unidades básicas, en una sola pantalla).
      Empieza cuando se cierre el punto anterior. Antes de portar 11.5 conviene separar en el
      núcleo los errores, el redondeo y las unidades (ver MEJORAS-FUTURAS.md).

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

- [ ] **La versión 0.5.3 en un teléfono real.** Hasta ahora se probó en el emulador de CI.
- [ ] **El programa de línea de comandos de la skill de normas** no está en este repo: vive como
      parche fuera de él. Decidir si entra, porque sin él otra sesión no puede rehacer la skill.
