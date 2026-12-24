# Pendientes

Lo que está en curso, lo que espera una decisión de Willy y lo que falta comprobar. Las ideas y lo
que no urge están en [MEJORAS-FUTURAS.md](MEJORAS-FUTURAS.md); lo cerrado, en
[COMPLETADOS.md](COMPLETADOS.md).

**Decisión pendiente** significa que no se toca hasta que Willy decida. Estado al 24 de diciembre
de 2026, versión 0.9.1 publicada (PR 29, 30 y 31 unidos). Los pull request abiertos esperan su
aprobación.

---

## Siguiente

- [ ] **Núcleo: redondeo por norma, citas y errores con su sección** (0.9.2). En su pull
      request, espera aprobación.
- [ ] **Medidor: prueba del medidor, CMF, medidor compensado e hidrómetro** (0.9.3, sobre el
      núcleo). Pasan D.2, D.3, D.4, E.1, E.2 y E.4; la E.3 solo en parte, porque la figura no es
      coherente en el medidor. En su pull request, espera aprobación.
- [ ] **Método continuo de 12.2** (cálculo en cada ciclo del computador de flujo): sin ejemplo
      comprobable en la norma; queda sin hacer.
- [ ] **Módulos de MEJORAS-FUTURAS.md con ejemplos en la biblioteca** (12.2.4, 13.2, 13.3, 17.9
      y 17.4): en el núcleo, con sus ejemplos, un pull request por módulo. Esperan aprobación.
- [ ] **Pantallas de 12.2.4, 13.2, 13.3, 17.9 y 17.4** · **decisión pendiente**: se hacen cuando se
      decida cómo crece la barra de pestañas.
- [ ] **Barra de pestañas para más de siete calculadoras** · **decisión pendiente**: propuesta en
      docs/decisiones.md («Por decidir»).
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
