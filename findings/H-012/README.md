# H-012 · Fondo de acento al pasar el puntero sin el texto que va encima

**Fase:** auditoría independiente del bloque 3G de la fase 3.

**Qué pasó.** El botón «Abrir»/«Reanudar» de un panel sin programa pasaba al color de acento al pasar el puntero, pero el texto seguía en `text`. Con las paletas de acento claro el contraste caía a 2,04:1 (`midnight`), 2,14:1 (`forest`) y 2,19:1 (`ember`), y ya era bajo en `graphite` (3,84) y `paper` (2,83). Los tests de contraste comprueban cada paleta, pero no qué par de colores usa cada vista.

**Regla.** Un `.hover(|style| style.bg(rgb(…accent)))` que no cambia nada más: el fondo pasa a `accent` y el texto queda con el color de antes. Lo que va sobre `accent` usa `on_accent`, que los tests de contraste sí comprueban.

**Excepción.** `crates/app/src/workspace/split_view.rs`: el divisor de un split se tiñe de acento al pasar el puntero y no tiene texto.

**Cómo se arregla un hallazgo.** Añadir `.text_color(rgb(…on_accent))` en el mismo `hover`. rustfmt lo parte en varias líneas, y así ya no coincide.

**Límite.** El patrón mira una línea. Un `hover` de varias líneas cuyo único cambio sea el fondo de acento no lo ve; uno así no sale de rustfmt para un cuerpo tan corto.
