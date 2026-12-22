# Pendientes

Lo que está en curso, lo que espera una decisión de Willy y lo que falta comprobar. Las ideas y lo
que no urge están en [MEJORAS-FUTURAS.md](MEJORAS-FUTURAS.md); lo cerrado, en
[COMPLETADOS.md](COMPLETADOS.md).

**Decisión pendiente** significa que no se toca hasta que Willy decida. Estado al 22 de diciembre
de 2026, versión 0.5.3.

---

## Siguiente

Decidido por Willy el 22 de diciembre de 2026, en este orden:

- [ ] **Densidad en línea y VCF, revisión completa de MPMS 11.1** (pull request 3, espera
      aprobación): condición del medidor (tipos 3 y 3M), nota de presión de vapor (§11.1.3.4),
      resultados con "@ 60 °F" y "@ base y 0 psig", volumen medido llevado a la base y densidad a
      t y P (paso 9 de §11.1.6.1 y §11.1.7.1). Prueba: los 90 ejemplos de §11.1.6 y §11.1.7, con
      los valores de la adenda 2.
- [ ] **Aviso de zona ampliada** (§11.1.2.3), sin bloquear el cálculo · espera las capturas de
      las figuras o el visto bueno de Willy para usar los límites del texto.
- [ ] **Pasos del cálculo educativos** en VCF y Densidad en línea, y botón de copiar también
      en Gravedad API (hecho en su pull request, espera aprobación): qué se calcula, sección, datos y resultado sin redondear, y botón para
      copiarlos a Excel. Sin ecuaciones ni coeficientes K hasta revisar la licencia de API.
- [ ] **Calculadora 4: Conversiones**: unidades de §11.1.5.1 y paso de ITS-90 a IPTS-68
      (§11.1.5.3), hecha en su pull request, espera aprobación. Después entra API MPMS 11.5 en
      la misma pantalla.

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
