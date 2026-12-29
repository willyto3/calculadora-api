# Pendientes

Lo que está en curso, lo que espera una decisión de Willy y lo que falta comprobar. Las ideas y lo
que no urge están en [MEJORAS-FUTURAS.md](MEJORAS-FUTURAS.md); lo cerrado, en
[COMPLETADOS.md](COMPLETADOS.md).

**Decisión pendiente** significa que no se toca hasta que Willy decida. Estado al 27 de diciembre
de 2026, versión 0.10.6 publicada (PR 47 a 50 unidos): Compartir en Android, los puntos bajos de
la revisión de la 0.10.0, pasos del cálculo en Probador, Estadística y Medición marina, y web sin
conexión. La web tiene diecisiete calculadoras; la app de Android, Gravedad API y VCF.

---

## Siguiente

- [ ] **Método continuo de 12.2** (cálculo en cada ciclo del computador de flujo): sin ejemplo
      comprobable en la norma; queda sin hacer.
- [ ] **GLP y LGN** (MPMS 11.2.2, 11.2.4 y 11.2.5), al final de la lista. 11.2.4 necesita su Tabla 2
      entera y 11.2.5 su Tabla 1 entera: no se publican hasta aclarar la licencia con API. 11.2.2 usa
      solo las constantes de sus ecuaciones.

## Revisión de la 0.11.0: lo que quedó

- [ ] Mezcla de etanol con gasolina base conocida: pide el % en volumen y lo usa como fracción ideal (11.3.4 §5.1.4);
      la diferencia en el CTPL llega a 4,4×10⁻⁵ con mucho etanol. Falta también decir que en el escenario 4 solo el
      volumen es resultado (§6.5.3). Se hace después de unir los escenarios 1 a 3.
- [ ] Bordes de las zonas ampliadas de MPMS 11.1 (§11.1.2.3): son figuras; esta vez no se pudieron volver a cotejar.

## Revisión de la 0.10.0: puntos bajos

Encontrados por la revisión del 24 de diciembre; ninguno cambia un resultado de la norma. Se
cerraron en el PR 48; quedan estos.

- [ ] Política de privacidad para la ficha de Play: borrador en `docs/politica-privacidad-borrador.md`;
      falta que Willy lo lea, decida el contacto y se publique como página corta en la web.
- [ ] Actualizar a mano el identificador de las acciones del CI cuando salga una versión nueva.

## Antes de publicar en Google Play

- [ ] **Llave de subida.** Paso de Willy: crearla y cargar los cuatro secretos del repo
      (`ANDROID_KEYSTORE_BASE64`, `ANDROID_KEYSTORE_PASSWORD`, `ANDROID_KEY_ALIAS`,
      `ANDROID_KEY_PASSWORD`). Sin ellos el AAB se firma con una llave de prueba y no sirve para
      subirlo.
- [ ] **Identidad en Play Console.** Paso de Willy.

## Falta comprobar

- [ ] **La app de Android en un teléfono real** (0.10.6: Gravedad API y VCF activas, vista
      compacta, «Copiar pasos» y «Compartir»). En el emulador de CI abre, las tarjetas
      «Próximamente» dejan la app en el inicio, Atrás funciona y «Compartir» abre el menú de
      compartir del teléfono.
- [ ] **Compartir por WhatsApp** en un teléfono real: que llegue la imagen con la línea de texto.
      WhatsApp no está en el emulador de CI. Paso de Willy, con el APK de prueba de la rama
      `android-build`.
- [ ] **La skill de normas con el núcleo nuevo.** El programa de la skill ya está en este repo
      (`crates/api_cli`, `skill/scripts`, `tools/build_cli.sh` y `tools/pack_skill.sh`) y CI lo
      deja en la rama `cli-build`. La skill activa trae el núcleo de la 0.6.2:
      `tools/pack_skill.sh --check` dice cuándo hay que armarla de nuevo. Solo cuando Willy lo
      pida.
