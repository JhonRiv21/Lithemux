# H-013 · Descartar lo que se está componiendo en vez de confirmarlo

**Fase:** bloque 3F de la fase 3. Llegó al commit a959493 y Jhon lo encontró dictando.

**Qué pasó.** Al pulsar el botón del micrófono para detener un dictado, se borraba lo que Jhon había dicho. El clic le quitaba el foco a la terminal, y `on_blur` llamaba a `composition.unmark()`, que descartaba el texto marcado. macOS nunca mandó el texto definitivo. Además, `unmark_text` (el `unmarkText` de AppKit) también descartaba, cuando en AppKit significa aceptar el texto como está.

**Regla.** Una llamada a la composición de la terminal con un nombre de descarte: `composition.unmark…`, `discard…`, `clear…`, `forget…`, `drop…` o `abandon…`. Lo que se estaba componiendo se confirma con `composition.confirm()`, que devuelve sus bytes para el pty.

**Excepción.** Ninguna. `composition.reset()` sí pasa: solo corre después de que una tecla que no es texto llegó al programa, y la usan también el pegado y las teclas.

**Límite.** Mira nombres, no lo que hace la función. Un método nuevo que descarte con otro nombre no lo ve. La otra defensa es que `Composition` ya no tiene un método público que suelte el texto marcado sin devolverlo, y un test (`losing_the_focus_with_dictated_text_marked_keeps_it`) exige que confirmar lo devuelva.
