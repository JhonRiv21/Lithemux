# H-002 · `unsafe` fuera de su único lugar

**Fase:** §2.0 (regresión del punto 1, encontrada por la planificadora al probar con una TTY real).

**Qué pasó.** Para poder matar a la sonda `$SHELL -lic` con todo lo que dejara atrás, se la puso en su propio grupo de procesos. Con una terminal de verdad ese grupo queda en segundo plano; el shell interactivo intenta tomar la terminal, el kernel lo detiene y la sonda agota su plazo. `lithemux` caía entonces al shell no interactivo y abría un `claude` más viejo. Los tests no lo vieron porque corrían sin terminal.

**El arreglo** exige que el hijo llame a `setsid` entre `fork` y `exec`, y en Rust estable eso solo se puede con `CommandExt::pre_exec`, que es `unsafe`. Es la única excepción del workspace, en `crates/core/src/platform/process/detached.rs` (D-27).

**Regla.** La palabra `unsafe` no aparece en ningún archivo bajo `crates/*/src`, sea `.rs` o no (el código se puede traer desde un archivo con otra extensión), fuera de ese archivo. `cli`, `hook` y `app` siguen además con `unsafe_code = "forbid"`; `core` lo tiene en `deny` para poder permitir esa función.

**Segunda excepción, del navegador (D-64, D-74).** `crates/webview/src/configuration.rs`, aprobada por la planificadora el 22-nov-2026 para el spike de la §3.7 y mantenida en el navegador completo del 3H. Arma la configuración de WebKit (`objc2-web-kit` 0.3 declara `unsafe` todos sus métodos) para apagar el aviso de sitios fraudulentos y guardar los datos de la página en memoria. El crate `webview` tiene `unsafe_code = "deny"` y ese único archivo lo permite; `app`, `cli` y `hook` siguen en `forbid`. Mantenerla lo confirma Jhon (D-74, pendiente); si no, se borra ese archivo y `wry` usa su configuración por defecto.

**Tercera excepción, del dictado del 3F (D-71).** `crates/macos-dictation/src/start.rs`, por encargo de la planificadora del 2-dic-2026: el envío de las acciones `startDictation:` y, desde el 3F-b, `stopDictation:` por la cadena de respuesta de AppKit (`sendAction:to:from:`, `unsafe fn` en `objc2-app-kit`). El crate tiene `unsafe_code = "deny"` y solo una función lo permite (`send_to_the_responder_chain`). Si Jhon no acepta este `unsafe`, la excepción se borra junto con el crate.

**Cómo se arregla un hallazgo.** No usar `unsafe`. Si hiciera falta otra excepción, se decide con la planificadora y se documenta como decisión antes de tocar `exclude`.
