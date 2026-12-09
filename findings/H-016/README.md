# H-016 · Un clic que manda ↑ o ↓

**Fase:** bloque 3F de la fase 3, encargo 3F-e (D-83). Es una regla preventiva: el bug no llegó a un commit. Repite el riesgo de H-014 en otro camino.

**El riesgo.** El clic que mueve el cursor del prompt manda flechas hasta la letra del clic. Si alguien quisiera llegar a otra fila con ↑ o ↓, Claude Code las tomaría como «prompt anterior» y abriría el historial, el mismo bug que la rueda tenía en H-014. Por eso el clic solo cuenta caracteres y manda ← o →.

**Regla.** En los archivos del clic que mueve el cursor (`terminal_view/click_*.rs`) no aparecen `"up"` ni `"down"`, ni las flechas arriba y abajo armadas a mano (`\x1b[A`, `\x1b[B`, `\x1bOA`, `\x1bOB`, `b'A'`, `b'B'`).

**Excepción.** Ninguna.

**Límite.** Mira solo esos archivos. Si las flechas se armaran en otro archivo y se llamaran desde aquí, no lo vería. La otra defensa es el test `a_click_never_sends_up_or_down` de `click_to_move_test.rs`, que revisa los bytes de ← y → en los dos modos de cursor.
