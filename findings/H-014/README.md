# H-014 · La rueda o el touchpad convertidos en teclas

**Fase:** bloque 3F de la fase 3, encargo 3F-c. Estaba en el código desde la fase 2 y Jhon lo encontró en el `.app`.

**Qué pasó.** Jhon desplazaba con el touchpad dentro de Claude Code y le aparecía el historial de prompts («History 11/13»). `pointer.rs on_scroll` mandaba flechas arriba y abajo cuando el programa estaba en la pantalla alterna con el modo 1007 (`ALT_SCREEN | ALTERNATE_SCROLL`). Claude Code toma esas flechas como «prompt anterior». Con el touchpad es fácil equivocarse, y Jhon quiere el historial solo con las flechas del teclado.

**Regla.** En los archivos que atienden la rueda (`terminal_view/pointer*.rs` y `terminal_view/wheel*.rs`) no aparece nada que arme o envíe una tecla: `KeyPress`, `key_bytes` ni `.press(`. Tampoco el modo 1007 (`ALTERNATE_SCROLL`) ni el antiguo `wheel_as_arrows`. La rueda solo desplaza el historial o llega al programa como reporte de ratón (`wheel.rs`).

**Excepción.** Ninguna. El registro de modos (`mode_log.rs`) nombra el 1007 y está fuera de esas rutas.

**Límite.** Mira esas dos familias de archivos. Si la rueda se atendiera en otro archivo, o armara las flechas a mano como bytes (`\x1b[A`), no lo vería. La otra defensa es un test de `wheel_test.rs` que revisa que ninguna acción de la rueda contenga una flecha.
