# Fase 3 · Reporte

## Bloque 3A · Notificaciones, versión de Claude, memoria y registro (§3.1, §3.2, §3.3, §3.6)

*2026-11-22. Ejecutora. Sin commit: todo queda en stage.*

> **§3.1 cambió en la ronda de correcciones (D-58):** ya no hay notificaciones en pantalla, solo un sonido al terminar y el reporte a la coordinadora. Lo que esta sección dice de las notificaciones queda como historia. Ver «Ronda de correcciones del bloque 3A», más abajo.

### Qué se hizo

| § | Qué | Dónde |
|---|---|---|
| 3.1 | Notificaciones nativas con `osascript` cuando una sesión espera respuesta o termina un turno y no está a la vista. Se apagan por categoría desde su menú y con `lithemux cat set <slug> --notify` | `notifications/`, `platform/process/desktop_notification.rs`, migración 5 |
| 3.2 | Aviso en la barra de estado cuando el `claude` instalado es más nuevo que el de alguna sesión viva, con un botón que reanuda solo las sesiones `idle`. Pregunta al arrancar y cada `version_check_hours` (ajuste nuevo, 6 h por defecto) | `launch/domain/claude_update.rs`, `launch/application/installed_claude.rs`, `app_shell/claude_update.rs`, `status_bar/` |
| 3.3 | Memoria de cada sesión (en su tarjeta) y total (en la barra de estado), medida sobre el árbol de procesos de cada sesión | `platform/process/memory_use.rs`, `app_shell/refresh.rs` |
| 3.6 | `<home>/logs/app.log` con rotación 1 MB × 3, panic hook y registro de los errores del host. Prueba de humo del ciclo completo | `platform/log/`, `session_host/startup.rs`, `tests/integration/smoke_test.rs` |

Las decisiones están en `docs/decisiones.md`, de D-53 a D-57.

### Lo que no salió como decía el encargo

- **Notificaciones, vía (a):** un `.app` sin firmar no consigue permiso de `UNUserNotificationCenter` en este Mac, y además pediría `unsafe` fuera de `detached.rs`. Se usó la vía (b), `osascript` (D-53).
- **El clic en la notificación no enfoca la sesión.** `osascript` no lo permite; según cómo se comporta, el clic abre Script Editor, aunque no lo verifiqué con un clic real. Queda para cuando la app tenga firma (D-53).
- **La notificación lleva el ícono y el nombre de Script Editor.**
- **El subcomando de la CLI es `lithemux cat`, no `lithemux category`** (fase 0). `--notify` se agregó a `cat set`.
- **La memoria es RSS, no *footprint*** (D-54): es lo que `sysinfo` da sin `unsafe`. `darwin-libproc` choca con `vte` por `memchr`.
- **«Reanudar con `--resume`»:** la reapertura sigue la regla de la fase 1. Usa `--resume` si existe el transcript, y si no, `--session-id` con el mismo id. En la prueba manual con el `claude` falso, que no escribe transcript, se vio `--session-id`. La prueba de humo escribe el transcript y comprueba `--resume`.
- **Un pánico en el hilo principal se registra siempre, pero no se puede recuperar** (D-56). Hay un test para el caso en que aborta, dentro de una función `extern "C"`.

### Bug encontrado: el INSERT de categorías ignoraba `collapsed` (regla H-008)

Venía de la fase 2:

- La migración 4 sumó `collapsed` a la lectura (`COLUMNS`), pero el INSERT tenía su propia lista de columnas y no la incluía. Una categoría creada como plegada se guardaba desplegada.
- No se notaba porque la app siempre crea categorías desplegadas.
- Lo destapó el contrato del repositorio, al insertar una categoría con `notify = false` y recibirla con `true`.

**Arreglo:**

- Los INSERT de `categories` y `sessions` usan ahora la misma constante `COLUMNS` que la lectura.
- La regla `H-008` marca un INSERT de esas tablas con columnas escritas a mano. Corrida contra el commit anterior, marca los dos INSERT que había.
- El contrato prueba ahora el viaje de ida y vuelta de una categoría con todos sus campos fuera del valor por defecto.

### Tests

668 en verde en todo el workspace.

**Los que vi fallar antes de arreglar,** y por qué:

| Test | Qué vi | Causa |
|---|---|---|
| `claude_update_test` (5 tests: comparación de versiones y qué sesiones se reanudan) | rojos | no había implementación |
| `policy_test` (2: no avisar a la vista, no avisar con la categoría apagada) | rojos | la primera versión de la política no miraba esos dos datos |
| contrato de categorías (SQLite y memoria) | rojo | dos causas: mi aserción final comparaba contra un valor viejo (bug del test) y el INSERT de SQLite no guardaba `collapsed` ni `notify` (bug real, el de arriba) |
| `memory_use_test::each_tree_counts_only_its_own_processes` | rojo | bug del test: el proceso de ayuda con el rol «no retiene nada» caía en la rama de «arranca uno que retiene» |
| `a_database_made_by_the_app_is_logged` | rojo | bug del test: `HostedWorld` crea la base antes de arrancar el host, así que el registro decía «migrated» y no «created». Se separó en un test que borra la base primero |
| `smoke_test` | rojo dos veces | bugs del test: suponía que el registro del `claude` falso acumulaba todas las corridas y que el id iba en la misma línea que la opción |
| `single_source_guards::no_test_runs_a_real_shell_or_the_real_claude` | rojo | la guarda D-13 no acepta leer una variable de entorno a través de una constante. Se usó el literal en `panic_hook_test` |
| `menu_test::a_category_turns_its_notifications_off_and_on_again` | solo no compilaba | no llegué a verlo rojo en ejecución |

**Los que no vi fallar,** escritos desde el plan sin una implementación rota a la vista:

- `app_log_test` (rotación, aplanado de líneas) y `timestamp_test`;
- `panic_hook_test` (proceso hijo, incluido el aborto en `extern "C"`);
- `desktop_notification_test` (argumentos y tope de longitud);
- `installed_claude_use_cases`;
- `memory_use_test` unitario (`descendants`);
- los de lifecycle: `restarting_a_session_resumes_its_conversation_on_the_installed_version`, `the_installed_claude_version_is_the_one_a_launch_would_use` y `a_session_that_cannot_start_and_one_open_elsewhere_are_logged`;
- `the_news_of_a_hook_carries_its_event`;
- `memory_label_test`;
- la prueba de la CLI `a_category_turns_its_notifications_off_and_on`.

### Comprobación en la app real

Con la app compilada en release, `LITHEMUX_HOME` de prueba (base v4) y el `claude` falso. Los clics se hicieron de verdad sobre la ventana.

1. **Migración:** la base pasó de v4 a v5 al abrir, y `app.log` registró `INFO database migrated from schema v4 to v5`.
2. **Memoria:** cada tarjeta viva muestra su memoria («3 MB») y la barra de estado muestra el total («Memory: 8 MB in 3 sessions»).
3. **Notificación fuera de la vista:** un `Stop` de una sesión en una pestaña no visible mostró «Claude finished / planificadora · Demo app / Listo: el plan del bloque 3A está revisado.». El markdown de la vista previa salió limpio.
4. **Sesión visible y ventana activa:** no salió nada, ni con `Notification` ni con `Stop`.
5. **La misma sesión con la ventana en segundo plano:** salió la notificación.
   - El primer intento no salió porque la sesión estaba `hibernated` en la base: el `claude` falso no manda `SessionStart` y la regla no avisa del `Stop` de una sesión hibernada. Con el `SessionStart` que manda Claude sí salió.
6. **Categoría silenciada:** clic derecho en la categoría → «Turn off notifications». La base pasó a `notify = 0`, el menú pasó a ofrecer «Turn on notifications» y un `Stop` en segundo plano no mostró nada. `lithemux cat set demo --notify` la volvió a encender.
7. **Versión:** con dos sesiones vivas envejecidas a 9.9.8 (el falso dice 9.9.9), la barra mostró el aviso.
   - Con una de ellas en `idle` apareció «Resume 1 idle».
   - El clic reinició solo esa sesión (pid nuevo, versión 9.9.9). La otra, que no estaba en `idle`, siguió con su programa y su 9.9.8.
8. **Al salir:** ningún programa quedó vivo.

### Mediciones (`scripts/accept-phase2`, 20 sesiones, 2 visibles)

El script se corrió sobre el commit anterior (0dcbe3f) y sobre este bloque, en la misma máquina y el mismo día.

| | CPU en reposo, ventana estándar (12–72 s) | CPU en reposo, ventana desde 40 s | Footprint | Pico |
|---|---|---|---|---|
| Antes (0dcbe3f) | 0,25 % | 0,27 %, 0,27 % | 105 MB | 146 MB |
| Bloque 3A, sin redondear la memoria | 0,37 %, 0,43 %, 0,38 % | 0,33 % | 104–107 MB | 147 MB |
| Bloque 3A, final | 0,42 %, 0,40 %, 0,40 % | 0,30 % | 103–106 MB | 147 MB |

**Cómo se leen:**

- **Todo queda por debajo del 1 %.**
- La ventana estándar sube de 0,25 a ~0,40 %. Esa ventana empieza a los 12 s y contiene la pregunta de versión de los 15 s.
- La diferencia entre las dos ventanas apunta a esa pregunta, que es lo único nuevo entre los 12 y los 40 s. No lo aislé más. Pasa una vez por arranque y después cada 6 h.
- En la ventana desde los 40 s, que es el estado estable, el bloque suma unas 0,03 décimas de punto: la medición de memoria cada 3 s.
- Redondear la memoria al megabyte (D-54) bajó esa ventana de 0,33 a 0,30 %, porque la ventana ya no se repinta cuando lo que muestra no cambió.

### Checklist de cierre

Corrida después del último cambio:

| Paso | Resultado |
|---|---|
| `cargo fmt --all --check` | limpio |
| `cargo clippy --workspace --all-targets -- -D warnings` | 0 errores, 0 avisos |
| `cargo test --workspace` | 668 pasan, 0 fallan |
| `cargo build --release` | compila |
| `cargo deny check` | advisories, bans, licenses y sources ok |
| `scripts/lint-findings` | 8 reglas, sin hallazgos |
| Tamaños (≲300 líneas por archivo, ≲50 por función) | ningún archivo ni función por encima |
| `.githooks/pre-commit` | pasa sobre el stage (108 archivos) |
| `scripts/accept-phase2` | 2 programas vivos (los visibles), CPU 0,40 %, footprint 103 MB (pico 147), 0 programas vivos al salir, 20 hibernadas |

**Archivos que se partieron por tamaño:**

- `session_host/host.rs` dejó el arranque en `startup.rs` y lo que pasa al lanzar y al terminar el programa en `running.rs`.
- `app_shell/live.rs` dejó el ciclo de refresco en `refresh.rs`.
- `sidebar/tree.rs` separó `card_of`.
- `settings_window/form.rs` separó `texts_of`.

### Reglas del encargo

- **Sin `unsafe` nuevo:** la vía (a) de notificaciones se descartó en parte por eso.
- **Sin red:** `osascript` y `sysinfo` no abren sockets, y `cargo deny` sigue limpio.
- **Ningún archivo de `~/.claude/` leído:** la versión sale de `claude --version` y la vista previa, de campos documentados de los hooks.
- **Nada de git** salvo el `git add -A` final.

### Qué quedó fuera

- **El clic que enfoca la sesión** desde la notificación (necesita firma).
- **Nada de 3B ni 3C.**

### Riesgos detectados

- **El ícono de Script Editor puede confundir:** «¿por qué me avisa Script Editor?». La primera vez, macOS puede pedir permiso de notificaciones a Script Editor, no a lithemux.
- **Si Jhon tiene silenciado Script Editor en Ajustes del Sistema, no verá ninguna notificación de lithemux.**

### Lo que necesita a Jhon

- La prueba manual de `docs/fases/F3-prueba-manual.md`, sobre todo:
  - si las notificaciones le llegan con su configuración de Concentración;
  - qué hace el clic sobre una de ellas.
- Si molestan, quitar a mano las entradas `dev.lithemux.probe`, `probe2` y `probe3` de Ajustes del Sistema → Notificaciones, que quedaron de las pruebas de la vía (a).

## Ronda de correcciones del bloque 3A

*2026-11-22. Reúne la auditoría independiente, la prueba con clics de la planificadora y el cambio de alcance de Jhon en §3.1. Sin commit: todo queda en stage.*

### Cambio de alcance en §3.1 (D-58, reemplaza a D-53)

**El sonido.** Jhon quiere un sonido simple al terminar una tarea, y nada más.

- Suena `afplay /System/Library/Sounds/Glass.aiff` cuando una sesión que corre en la app termina un turno y no está a la vista.
- Como mucho un sonido cada 2 s.
- Se quitaron `osascript`, los banners, «te necesita» y el cuerpo del mensaje. `waiting` no suena.
- El interruptor por categoría pasó a llamarse «Sound when done»/«Sonido al terminar». En la CLI es `cat set <slug> --sound`.

**El reporte a la coordinadora:**

- Cada sesión ya se lanzaba con `-n <categoría>-<slug>` desde la fase 1. Renombrar no cambia esa dirección, porque solo cambia el título.
- El contexto de una sesión con coordinadora le pide reportar con `SendMessage (to: "<dirección>")` qué hizo, qué quedó pendiente y dónde está el detalle, y detenerse. Si el envío falla, se lo dice al usuario.
- El de la coordinadora le dice que encargue con `notify_when_idle: true`.
- Sin coordinadora, nada de eso.

**Permisos:** el `--settings` lleva `permissions.allow: ["SendMessage", "ListAgents"]`.

- La documentación oficial nombra así las dos herramientas.
- Dice que no piden permiso y que se nombran sin especificador.
- También dice que `--settings` combina sus listas con las del usuario.
- **Falta probarlo con el claude real.**

**Guarda nueva:** `claude_sockets_guard.rs` falla si el código fuente nombra `cc-socks`.

**Ya implementados cuando llegó el cambio:** B1, B2 y B3 estaban en verde para las notificaciones. El sonido conserva de ellos el campo `entered` del socket y el filtro «corre en la app». B1 y B2 dejan de aplicar, porque ya no hay banners ni cuerpo.

**Investigación del `.app` firmado ad hoc:** no se hizo. La planificadora la canceló con el cambio de alcance.

### Correcciones

| # | Qué | Cómo quedó |
|---|---|---|
| B4 | El lote reiniciaba sesiones `keep_alive` | Quedan fuera del lote y del aviso. La selección y el lote pasaron al host (`session_host/claude_version.rs`) |
| B5 | Si la versión no se leía al relanzar, quedaba la vieja | Queda en NULL (`forget_claude_version`) |
| B6 | En `--no-window` las noticias crecían sin límite | Se vacían allí, y además el host guarda como mucho 64 sin leer, siempre las más nuevas |
| 7 | El panic hook se instalaba después de `from_environment` | Es lo primero de `run()`, con un solo `AppLog` por archivo (`AppLog::shared`) |
| 8 | El mensaje del pánico podía traer texto de una conversación | Se guardan sus primeros 120 caracteres, con archivo, línea e hilo. El riesgo que queda está en D-56 |
| 9 | Una base ilegible se registraba como «created» | Se distinguen tres casos: no había, versión N, ilegible |
| 10 | La memoria de un programa muerto aparecía como «0 MB»; la cifra saltaba | No se mide. Se muestra el máximo del último minuto. El total y el singular están corregidos |
| 11 | H-008 se esquivaba con espacio, minúsculas, `OR REPLACE` y la lista en la línea siguiente | El patrón nuevo atrapa las 6 variantes de `bad.txt`; el viejo dejaba pasar 5 |
| 12 | `session_host_lifecycle_test.rs` tenía 658 líneas | Se partió en lifecycle (218), hibernation (250), start_quit (96) y version (161) |
| 13 | El lote no tenía prueba con ocupadas y `keep_alive` | `the_batch_resumes_only_the_idle_sessions_that_are_not_kept_alive` |
| 14 | Con solo ocupadas, la barra seguía diciendo «reanudar las idle»; «idle» sin traducir | Ahora dice «1 sesión ocupada sigue en la versión anterior de Claude Code», sin botón. En español, «en reposo» |
| 15 | «en 1 sesiones» | `Texts::count` elige entre `_one` y `_other`. Hay una prueba de que toda clave en singular tiene su plural |

**D-54** ahora incluye el caso del pid reutilizado entre barridos y que la planificadora la aceptó.

### Tests

690 en verde en todo el workspace. **Los que vi fallar antes del arreglo,** y por qué:

| Test | Qué vi |
|---|---|
| `notification_news_test` (3, versión con banners) | B1: un `agent_completed` mientras esperaba volvía a avisar. B2: el cuerpo era el prompt del usuario. B3: avisaba de una sesión de afuera. Los tres fallaban por eso. Después el sonido los reemplazó |
| `hook_outcome_use_cases::the_app_is_told_the_state_an_event_moved_the_session_into` | Rojo por un **error mío en el test**: puse `idle_prompt` entre los avisos que no cambian el estado, pero por la regla de la fase 1 saca de `waiting` |
| `claude_update_test::a_session_kept_alive_is_never_resumed_nor_counted` (B4) | El servidor entraba en `idle` |
| `the_batch_resumes_only_the_idle_sessions_that_are_not_kept_alive` (B4, 13) | El lote reiniciaba también la `keep_alive` |
| `a_launch_whose_version_cannot_be_read_forgets_the_version_of_the_run_before` (B5) | Quedaba «2.1.300» |
| `news_nobody_takes_are_kept_only_up_to_a_limit` (B6) | Se guardaban 300 noticias |
| `a_panic_at_the_start_of_the_app_is_logged` (7) | El registro quedaba vacío |
| `a_long_panic_message_is_cut_to_120_characters` (8) | El mensaje entero, con `SECRET-TAIL`, llegaba al registro |
| `a_program_that_ended_is_not_measured` (10) | La raíz muerta volvía con 0 |
| `messaging_the_other_sessions_is_allowed_and_nothing_else_is` | No había `permissions` |
| `reporting_context_test` (2 de 3) | Sin reporte ni `notify_when_idle` en el contexto. La tercera, sin coordinadora, pasó desde el principio |
| `the_largest_context_without_a_list_fits` | Con las frases nuevas daba 2.063 caracteres (inglés) y 2.078 (español). Se acortó el reporte y se quitó la línea redundante |
| H-008 | El patrón viejo no marcaba 5 de las 6 variantes |

**Los que solo fallaron al compilar,** porque eran funciones nuevas: `AppLog::shared`, `migration_note` (punto 9), `ShownMemory`, `total` y `Texts::count`.

**Los que no vi fallar:**

- la política del sonido y su limitador de 2 s, que escribí después de la política;
- las dos pruebas del sonido por el socket real;
- la guarda de `cc-socks`, porque no hay nada que atrapar;
- `every_counted_text_has_both_forms`.

### Mediciones (`scripts/accept-phase2`)

| | CPU en reposo, ventana estándar | CPU, ventana desde 40 s | Footprint | Pico |
|---|---|---|---|---|
| Commit anterior (0dcbe3f) | 0,25 % | 0,27 % | 105 MB | 146 MB |
| Final del 3A | 0,40–0,42 % | 0,30 % | 103–106 MB | 147 MB |
| Final de la ronda | 0,37 %, 0,40 % | 0,35 %, 0,38 %, 0,30 % | 109–111 MB | 146–147 MB |

**Todo queda por debajo del 1 %.** Entre corridas iguales, la ventana tardía varía de 0,30 a 0,38 %. El footprint sube unos 5 MB, que atribuyo al historial de un minuto del medidor y a la barra de estado, sin haberlo aislado.

### Checklist de cierre

Corrida después del último cambio:

| Paso | Resultado |
|---|---|
| `cargo fmt --all --check` | limpio |
| `cargo clippy --workspace --all-targets -- -D warnings` | 0 errores, 0 avisos |
| `cargo test --workspace` | 690 pasan, 0 fallan |
| `cargo build --release` | compila |
| `cargo deny check` | advisories, bans, licenses y sources ok |
| `scripts/lint-findings` | 8 reglas, sin hallazgos |
| Tamaños (código de `src/`) | ningún archivo ni función por encima |
| `.githooks/pre-commit` | pasa sobre el stage |
| `scripts/accept-phase2` | 2 programas vivos (los visibles), CPU 0,37–0,40 %, footprint 109–111 MB, 0 vivos al salir |

### Pendiente

- **Para más adelante,** que viene de la fase 2:
  - Esc no cierra el menú contextual;
  - una sesión abierta desde la terminal aparece «en reposo» hasta que se pulsa Abrir.
- **`tests/integration/hosted_world.rs` tiene 304 líneas,** porque sumó `fire_hook`, `category`, `write_transcript` y `set_claude_version` al quedar compartidos.

### Lo que necesita a Jhon y a la planificadora

- Probar con el claude real:
  - el sonido;
  - el reporte de una sesión a su coordinadora;
  - que `SendMessage` no pida permiso.
- Lo demás está en `docs/fases/F3-prueba-manual.md`, pasos 1 a 4.


## Bloque 3B · Importador de cmux, paleta y teclado (§3.4, §3.5)

*2026-11-22. Decisiones D-59, D-60 y D-61.*

### Qué se hizo

- **Importador de cmux** (D-59):
  - módulo nuevo `core::modules::import`, con su dominio puro, los casos de uso `propose_import` y `apply_import`, y los ports `CmuxSnapshot` (solo lectura) e `ImportWriter` (una transacción);
  - CLI: `lithemux import cmux [--apply] [--into <cat>] [--skip n,…] [--include n,…] [--from <archivo>] [--json]`;
  - app: «File → Import from cmux…» abre una ventana con casillas, un selector de categoría por sesión y el botón Import.
- **«Abierta en otro lado» por la línea de comandos** (D-60):
  - al abrir cualquier sesión, si un proceso vivo tiene su conversación en el argv (`--resume`, `-r` o `--session-id`), no se lanza y se informa el pid;
  - la tarjeta lo muestra sola. Usa el barrido que el medidor de memoria ya hacía cada 30 s, sin barridos extra.
  - Esto cierra el pendiente de la Fase 2: «una sesión abierta desde la terminal aparece en reposo hasta que pulsas Abrir».
- **Paleta y teclado** (D-61):
  - `cmd+p` abre la paleta, con orden exacto > prefijo > aproximado y desempate por actividad reciente;
  - `cmd+alt+↓/↑` va a la sesión siguiente o anterior;
  - `cmd+shift+m` abre el menú de la sesión a la vista;
  - el menú contextual toma el foco: Esc lo cierra, y ↑/↓/Enter lo recorren. Esto cierra el otro pendiente de la Fase 2.

### Contra el archivo real de cmux

Corrí solo el modo que no escribe (`import cmux --json`), con un `LITHEMUX_HOME` desechable para no abrir siquiera la base de Jhon. Conté el resultado con `jq`, sin mirar títulos ni rutas:

| | |
|---|---|
| Sesiones de Claude propuestas | 24 |
| Marcadas para importar | 22 |
| Sin conversación guardada (desmarcadas) | 2 |
| Sin categoría (carpeta home: el usuario elige) | 23 |
| A una categoría nueva | 1 (una categoría nueva) |
| Fijadas | 4 |
| Ya en lithemux / sin id de conversación / sin Claude | 0 / 0 / 0 |

Para importar de verdad hace falta `--into <categoría>`, o elegir la categoría en la ventana, porque 23 de las 24 sesiones trabajan en el home.

### Pruebas que vi fallar antes del arreglo

- **Política de la propuesta:** 10 de 11 fallaron contra una versión vacía. La del home pasaba sin querer, sobre una lista vacía.
- **Ranking de la paleta:** 6 de 7 fallaron contra una versión que devolvía el orden original. La de rendimiento falló después, con la primera implementación real (24 ms por búsqueda con 1.000 sesiones); se arregló plegando el texto una sola vez.
- **Prueba de caso de uso de `prepare_launch`** (`a_conversation_that_runs_in_another_process_is_not_opened_again`): falló con la comprobación desactivada.
- **Integración del importador:**
  - `an_import_that_fails_halfway_stores_nothing` falló sin la transacción. El primer intento de romperla dejó viva una transacción con otro nombre y no probó nada; lo repetí bien;
  - `a_file_caught_half_written_is_read_again_a_moment_later` falló sin el reintento.
- **Guarda de solo lectura sobre cmux:** falló al agregar un `std::fs::write` en el lector.
- **Medidor con líneas de comandos:** falló con la suite completa en paralelo, por dos motivos reales:
  - `sysinfo` no siempre descarta al instante un proceso que acaba de terminar: ahora se pregunta al kernel con `is_alive`;
  - un subshell del script falso muestra un momento la misma línea de comandos que su padre.
  - En la vida real eso es inofensivo: cualquiera de los dos pids es «abierta en otro lado». Las pruebas lo contemplan, y los ayudantes esperan 300 ms después de que el falso escribe su pid.
- **CLI del importador:** 3 fallaron en la primera corrida:
  - esperaba la categoría `alpha`, cuando por especificación se llama como la carpeta de trabajo (`api`);
  - otra prueba corría a la vez un «cmux» con la misma conversación, y la comprobación, que mira toda la máquina, la rechazó con razón. Ahora cada prueba usa su propio id.
- **Las escribí después del código y no las vi fallar:**
  - `conversation_in`;
  - `choose`;
  - `elsewhere`;
  - el orden del teclado y `highlight_after`;
  - el estado de la paleta;
  - el estado de la ventana de importación;
  - la prueba del host con «cmux» vivo;
  - las dos pruebas del barrido real de procesos.

### Comprobado en la app real

Con un HOME falso que tiene el archivo sintético de cmux, un `LITHEMUX_HOME` desechable y el `claude` falso:

- `cmd+p` abre la paleta, que filtra al escribir; ↑/↓ y Enter saltan a la sesión, y Esc la cierra.
- `cmd+alt+↓` recorre las sesiones y da la vuelta al llegar al final.
- `cmd+shift+m` abre el menú de la sesión; ↓ marca una entrada, y Esc lo cierra y devuelve el foco a la terminal.
- La ventana de importación:
  - marca y desmarca;
  - con una sesión del home marcada y sin categoría, el botón no se activa y lo dice;
  - el selector ofrece las categorías existentes, las nuevas y una nueva para la carpeta propia;
  - importó 3 sesiones, hibernadas y en las categorías elegidas, y al abrirla otra vez dice que no queda nada.
- Con un `claude` falso lanzado aparte con `--resume <uuid>` de una sesión importada, la tarjeta pasó sola a «open in another terminal (pid N)», con el pid de ese proceso, en el siguiente barrido.
- **Un detalle de mis herramientas,** no de la app: las pulsaciones sintéticas con texto unicode no llegan al campo; las teclas reales sí.

### Medidas

`scripts/accept-phase2`, build release:

| | CPU en reposo | Footprint | Pico |
|---|---|---|---|
| Final de la ronda del 3A | 0,37–0,40 % | 109–111 MB | 146–147 MB |
| 3B, corrida 1 | 0,47 % | 130 MB | 167 MB |
| 3B, corrida 2 | 0,45 % | 113 MB | 149 MB |
| 3B sin guardar líneas de comandos (solo para medir) | 0,33 % | 107 MB | 148 MB |

Guardar las líneas de comandos en el barrido cuesta unos 6 MB y una décima de punto de CPU: `sysinfo` guarda el argv de todos los procesos, no solo el de los que interesan. Todo sigue por debajo del 1 % y de los 200 MB. La primera corrida, con 130 MB, no se repitió.

### Checklist de cierre

Corrida después del último cambio:

| Paso | Resultado |
|---|---|
| `cargo fmt --all --check` | limpio |
| `cargo clippy --workspace --all-targets` | 0 errores, 0 avisos (con `-D warnings`) |
| `cargo test --workspace` | 747 pasan, 0 fallan |
| `cargo build --release` | compila |
| `cargo deny check` | advisories, bans, licenses y sources ok |
| `scripts/lint-findings` | 8 reglas, sin hallazgos (751 archivos) |
| Tamaños (código de `src/`) | ningún archivo de más de 300 líneas ni función de más de 50 |
| `unsafe` nuevo | ninguno |
| `.githooks/pre-commit` | pasa sobre el stage (104 archivos) |
| `scripts/accept-phase2` | CPU 0,45–0,47 %, 0 programas vivos al salir |

### Pendiente y límites

- **Hasta 30 s** tarda la tarjeta en mostrar una sesión abierta fuera de la app: espera al siguiente barrido. Al abrir, la comprobación es inmediata.
- **La tarjeta dice «open in another terminal»** también cuando quien la tiene es cmux. El texto viene de la Fase 2; si se prefiere «abierta en otro lado», es un cambio de una línea en los locales.
- **El menú de una sesión abierto con el teclado** aparece arriba en la barra lateral, no junto a la tarjeta, porque la vista no guarda dónde quedó dibujada cada tarjeta.
- **Archivos de prueba que ya pasaban de 300 líneas:** `launch_use_cases.rs` sumó 4 (el campo del port nuevo en su `World`); mis pruebas nuevas van en archivos aparte.

### Lo que necesita a Jhon y a la planificadora

- La importación real en un home temporal (`docs/fases/F3-prueba-manual.md`, bloque 3B, paso 1).
- Que la comprobación «abierta en otro lado» reconozca el `claude` real que lanzó cmux (paso 3).
- Los atajos con el teclado Latin American (paso 5).

## Ronda de correcciones del bloque 3B

*2026-11-22. Junta la auditoría independiente y la prueba con clics de la planificadora. Decisiones: ampliaciones de D-59, D-60 y D-61, y D-62 nueva. Hallazgo nuevo: H-009.*

### Correcciones

| # | Qué | Cómo |
|---|---|---|
| 1 | Slug de 50 caracteres que no se podía abrir | `free_slug` recorta la base para que quepa el número, sin dejar `--`; el import valida cada slug con `Slug::parse` antes de guardar |
| 2 | Tildes en los slugs (`migraci-n`) | `fold_latin` en `category::domain`: quita las tildes latinas en NFC y en NFD. Vale para toda la app; los slugs ya guardados no cambian |
| 3 | Propuesta vieja que duplicaba la categoría | al aplicar, `New { root_dir }` se resuelve primero contra las categorías existentes con esa raíz |
| 4 | «Abierta en otro lado» pegado | la fase del host se muestra mientras su pid vive o el barrido ve la conversación; si no, vuelve el estado de la base. El test que fijaba el bug se rehízo |
| 5 | Importación concurrente | relectura y escritura dentro de una transacción `IMMEDIATE` (port `ImportStore`); migración 6 con el índice único parcial; una base con duplicados no se migra y los nombra (D-62). `home-b3` y la base de Jhon, leídas en solo lectura: 0 duplicados |
| 6 | La ventana leía y aplicaba en el hilo de la interfaz | `background_spawn`, cada vez con su propia conexión; botón gris mientras trabaja |
| 7 | Detección por argv | solo cuenta `claude` (`argv[0]`, o `argv[1]` tras un intérprete); un flag sin valor no toma el siguiente. Los falsos negativos (`--continue`, `--resume <nombre>`, `/clear`, `/resume`) quedan documentados en D-60 |
| 8 | Robustez de la lectura | tope de 20 MB por `metadata().len()`; «has no version»; versión no entera es un error de formato, sin reintento; `null` se lee como lista vacía |
| 9 | Tableros huérfanos | se crean después del commit; si uno falla, se avisa (CLI) o se anota en `app.log` (app) y se sigue |
| 10 | `--into` sobre una sesión que ya tenía categoría | no era `--into`: la prueba manual sugería una categoría con raíz `~`, que contenía todas las carpetas. Ahora una categoría con raíz en el home, o más arriba, no cuenta como contenedora. La ayuda de `--into` y la prueba manual dicen que vale solo para las que quedaron sin categoría |
| 11 | «open in another terminal» para cmux | «open elsewhere (pid N)» / «abierta en otro lado (pid N)» |
| 12 | La barra lateral no seguía a cmd+alt+↑/↓ | cada tarjeta es hija directa de la lista; la lista se desplaza a la sesión que gana el foco (`ScrollHandle::scroll_to_item`). Verificado con 37 sesiones |
| 13 | `CmuxSessionFile::path()` público | quitado |
| 14 | Paleta | se desplaza con la selección (`ScrollHandle`); pliega con `fold_latin`, NFD incluido. Verificado bajando 20 filas |
| 15 | La guarda de cmux se esquivaba | lee tokens sin comentarios ni doc comments; ruta por `"cmux"` o `cmuxterm`; marca `write*`, `set_*`, `persist`, `Command`, `append`, `truncate`… Las 8 variantes de la planificadora están en sus ejemplos |
| 16 | Tests | tableros en disco en la prueba de la transacción; largo máximo; propuesta vieja; `-r` en otro programa; archivo sin `version`; la prueba de rendimiento pasó a 100 sesiones con un cuadro (16 ms) de límite, en debug y en paralelo (medido: ~1 ms; criterio en D-61) |
| 17 | `launch_use_cases.rs` de 320 líneas | partido en `launch_world.rs` (72), `launch_use_cases.rs` (186) y `launch_lock_use_cases.rs` (80) |
| 18 | `measure` leía la memoria de los procesos vigilados | solo `is_alive` para ellos |

**Además:**

- **H-009:** toda transacción de SQLite en `src/` es `IMMEDIATE`. Sale del bug 5; la versión anterior del almacén de importación la habría violado.
- **`sqlite_session_repository.rs`** pasaba de 300 líneas con el mapeo del índice nuevo: el paso de fila a `Session` va ahora en `session_row.rs`.
- **Las pruebas con «cmux» vivo** lanzan el falso por un enlace llamado `claude`, porque solo cuenta ese nombre. El nombre sale de `CLAUDE_PROGRAM`, la misma constante que usa la detección.
- **`elsewhere_test` ya no arma líneas de comandos:** la guarda de programas reales tomaba `CommandLine` por `Command`. Prueba `open_elsewhere` con el mapa ya armado; el parseo del argv se prueba en `core`.

### Pruebas que vi fallar antes del arreglo

- **Slugs:**
  - largo con el número;
  - recorte sin `--`;
  - tildes NFC y NFD.
  - La primera versión de una de estas pruebas tenía un predicado que daba por ocupado todo slug de 48, y el bucle no terminaba. Lo corregí.
- **Propuesta:** la categoría con raíz en el home.
- **Integración del importador:**
  - la propuesta vieja;
  - la transacción con los tableros: falló creando el tablero antes del commit;
  - archivo sin `version`;
  - versión no entera;
  - listas `null`;
  - archivo de más de 20 MB.
- **Migración 6** (con el `SCHEMA_VERSION` nuevo en las pruebas):
  - las cinco pruebas de migraciones;
  - las dos nuevas;
  - los dos contratos de «una conversación, una sesión» (SQLite y en memoria).
- **Detección por argv:** `-r` en otro programa y flag sin valor. Las tres pruebas con procesos reales fallaron hasta que el falso se lanzó como `claude`.
- **`elsewhere`:** «termina cuando el otro proceso ya no está».
- **Textos:** «open elsewhere» y «abierta en otro lado».
- **Paleta:** tildes en NFD.
- **Guarda de cmux:** las 8 variantes de la planificadora, corridas contra la versión anterior de la guarda (que tomé del stage): no vio ninguna.
- **H-009:** marca un archivo de prueba con `unchecked_transaction()`.

**No las vi fallar:**

- la prueba de dos importaciones a la vez (con o sin `IMMEDIATE`, SQLite rechaza la segunda escritura, así que no logré provocar el duplicado);
- los dos nombres largos en la propuesta (pasaron porque `free_slug` ya estaba arreglado);
- el desplazamiento de la barra lateral y de la paleta: es código de vista, verificado en la app real;
- el cambio de `measure` (rendimiento, sin prueba de comportamiento).

### Medidas

`scripts/accept-phase2`, build release, después del último cambio:

| | CPU en reposo | Footprint | Pico |
|---|---|---|---|
| Bloque 3B | 0,45–0,47 % | 113–130 MB | 149–167 MB |
| Esta ronda | 0,40 %, 0,38 % | 126 MB, 110 MB | 166 MB, 149 MB |

En ambas rondas, la primera corrida da un footprint alto y la segunda, normal; no lo aislé.

### Checklist de cierre

Corrida después del último cambio:

| Paso | Resultado |
|---|---|
| `cargo fmt --all --check` | limpio |
| `cargo clippy --workspace --all-targets -- -D warnings` | 0 errores, 0 avisos |
| `cargo test --workspace` | 769 pasan, 0 fallan |
| `cargo build --release` | compila |
| `cargo deny check` | advisories, bans, licenses y sources ok |
| `scripts/lint-findings` | 9 reglas, sin hallazgos |
| Tamaños (código de `src/`) | ningún archivo de más de 300 líneas ni función de más de 50 |
| `unsafe` nuevo | ninguno |
| `.githooks/pre-commit` | pasa sobre el stage |
| `scripts/accept-phase2` | CPU 0,38–0,40 %, 0 programas vivos al salir |

### Pendiente y límites

- **La detección por argv no ve** `--continue`, `--resume <nombre>`, ni un `/clear` o `/resume` dentro de la sesión (D-60).
- **La tarjeta tarda hasta 30 s** en mostrar algo abierto fuera de la app; deja de mostrarlo en unos 3 s cuando ese proceso termina.
- **El menú de sesión abierto con el teclado** sigue apareciendo arriba en la barra lateral.

### Lo que necesita a Jhon y a la planificadora

- Repetir con el archivo real los pasos 1 a 3 del bloque 3B, en especial `cat add trabajo --root ~` + `--into trabajo`: la sesión de `memory` debe quedar en su categoría nueva.
- La migración 6 sobre la base real: la abre la app nueva. Ya comprobé, solo leyendo, que no tiene conversaciones compartidas.

## Bloque 3C · Arrastrados del 3B y spike del navegador (§3.7)

*2026-11-22. Decisiones D-63 a D-66. Hallazgos nuevos: H-010 y H-011. Sin commit: todo queda en stage.*

### Parte 1: arrastrados del 3B

| Qué | Cómo |
|---|---|
| El panel conservaba «open elsewhere (pid N)» después de que la tarjeta volvía a hibernada | el panel toma la fase de `live.shown_phase`, la misma que la tarjeta, en vez de la del host (`tab_view.rs`). Regla **H-010**: `status_of(host.phase(…))` en la app |
| Un `claude_path` inválido caía en silencio al `claude` del PATH | si `claude_path` está definido, es el único candidato. Si no pasa `checked_value` (un valor con comillas JSON no pasa) o no es ejecutable, `LaunchError::ClaudePathUnusable` y no se consulta ningún shell. Se ve en la tarjeta, el panel, `app.log` y `doctor` (D-63). Regla **H-011**: un texto de `src/` que hable de caer de `claude_path` a otra cosa |

**Pruebas que vi fallar antes del arreglo:**

- `a_claude_path_that_is_not_executable_is_an_error_and_no_other_claude_is_looked_for`;
- `a_claude_path_stored_with_quotes_is_an_error_not_a_fallback`;
- `doctor_reports_an_unusable_claude_path_and_chooses_nothing`;
- `session_host_claude_path_test`, en sus dos variantes (ruta que no existe y ruta con comillas). Usa un shell falso que sí encuentra un `claude` en su PATH: antes del arreglo la sesión quedaba `Running` con ese otro binario.
- H-010 y H-011 marcan su `bad.txt` y dejan pasar su `good.txt`. H-010 marca la línea vieja de `tab_view.rs` (`status_of(live.host.phase(session_id), …)`, tomada con `git show HEAD:`).

**No la vi fallar:** la del panel que sigue a la tarjeta es de vista; la cubre H-010 y el paso 1 de la prueba manual del 3C.

### Parte 2: spike del navegador

**Build con el spike** (no es la de release normal, que no enlaza WebKit):

```sh
cargo build --release -p lithemux-app --features webview-spike
```

- Reemplaza el `target/release/lithemux-app` normal. `cargo build --release -p lithemux-app` lo deja otra vez sin el spike.
- La pestaña se abre con el botón ◎ de la barra de cada panel. `LITHEMUX_SPIKE_URL` elige la página (por defecto `about:blank`); `LITHEMUX_SPIKE_FRAUD_WARNING=on` enciende el aviso de sitios fraudulentos, solo para medirlo.
- Para medir sin teclado: `LITHEMUX_SPIKE_OPEN=1` abre una página al arrancar, `LITHEMUX_SPIKE_CLOSE_AFTER=<s>` la cierra y `LITHEMUX_SPIKE_QUIT_AFTER=<s>` cierra la app.
- Tamaño: 9,67 MiB sin el spike, 9,86 MiB con él.

**Diseño** (D-64): `wry` 0.57.2 crea el `WKWebView` como subvista del NSView de gpui, que gpui da por `HasWindowHandle`. El único `unsafe` está en `crates/webview-spike/src/configuration.rs`, que apaga el aviso de sitios fraudulentos y elige el almacén en memoria. El crate tiene `unsafe_code = "deny"` y H-002 se amplió con esa ruta exacta. **Lo que guarda la página** (D-65): todo en memoria (`nonPersistentDataStore`); nada en disco.

#### Criterios

| # | Criterio | Resultado | Cómo se comprobó |
|---|---|---|---|
| 1 | Ocupa el área de su panel y la sigue | **cumple, salvo el cambio de escala, que no se pudo probar** | capturas: dividir, arrastrar el divisor, redimensionar la ventana y cerrar paneles; la página sigue el área exacta y no queda vista fantasma. Solo hay una pantalla (Retina), así que mover la ventana a otra escala no se probó. La posición va en píxeles lógicos, que es lo que AppKit escala, pero no lo afirmo sin verlo |
| 2 | Se oculta y reaparece sin recargar | **cumple** | capturas, antes del incidente: lo escrito en un campo de la página sigue allí después de pasar a la terminal y volver a la pestaña |
| 3 | Lo de gpui que va encima no queda tapado | **cumple con salida** | la página se oculta mientras están abiertos la paleta, el menú contextual o un arrastre de pestaña, y vuelve al cerrarlos. La ventana principal no tiene diálogos sobre los paneles: los formularios de la barra lateral van dentro de la lista, y la importación y Ajustes son ventanas aparte. **Límite:** los tooltips de gpui que caen sobre el área de la página quedan debajo |
| 4 | Teclado y atajos | **pendiente: lo prueban la planificadora y Jhon** | antes del incidente vi, con lithemux al frente: la escritura va a la página; `cmd+p`, `cmd+alt+↓` y `cmd+w` funcionan con la página enfocada; un clic en la terminal le devuelve el teclado; un clic en la página enfoca su panel. Falta repetirlo a mano y probar `cmd+c/v/a` dentro de la página. Pasos: `F3-prueba-manual.md`, Bloque 3C, paso 3 |
| 5 | Cero red propia | **cumple, con el aviso de sitios fraudulentos apagado** | ver «Red», abajo. Con el aviso encendido, un servicio del sistema habla con Apple: el apagado (el `unsafe` de `configuration.rs`) es necesario |
| 6 | Costo medido; WebKit en el medidor de la §3.3 o por qué no | **cumple (medido y explicado)** | ver «Memoria y CPU», abajo |
| 7 | `cargo-deny` y sin Xcode completo | **cumple** | `cargo deny check` (con `all-features = true` en `deny.toml`, así que revisa `wry` y `objc2-web-kit`): advisories, bans, licenses y sources ok. La guarda de clientes HTTP y telemetría de `single_source_guards` pasa con el `Cargo.lock` nuevo. Compila con las Command Line Tools (`xcode-select -p` = `/Library/Developer/CommandLineTools`; no hay `Xcode.app`) |
| 8 | No rompe la terminal | **CPU en reposo: cumple. Latencia de tecleo: pendiente, la miden la planificadora y Jhon** | ver «Memoria y CPU». La Fase 2 no midió la latencia de tecleo (no está en su reporte), así que no hay cifra de antes: hay que medir las tres variantes el mismo día. Pasos: `F3-prueba-manual.md`, Bloque 3C, paso 4 |

#### Red (criterio 5)

`measure.sh`, en el scratchpad: lanza la app del spike en un `LITHEMUX_HOME` desechable con una página abierta, sin teclado ni ratón. Durante 2 min toma 24 muestras de `lsof -i` sobre la app y los procesos de WebKit que nacieron con ella (GPU, Networking y WebContent), y al final `nettop`.

| Aviso de sitios fraudulentos | Página | Sockets de internet (app + su WebKit) | Servicio Safe Browsing del sistema |
|---|---|---|---|
| apagado | `about:blank` | 0 de 24 muestras | no arranca |
| apagado | localhost | 0 de 24 | no arranca |
| encendido | `about:blank` | 0 de 24 | no arranca |
| encendido | localhost | 0 de 24 | **arranca y conecta con `17.253.13.148:443` (Apple)** en 5 de 24 muestras |

- El servicio de Safe Browsing es del sistema y lo comparte Safari: no es un proceso de la app ni lanzado por ella, pero arranca porque la página navegó con el aviso encendido. Se cuenta aparte.
- Con localhost, el registro del servidor local muestra solo los GET de la página.
- En las cuatro variantes, los procesos de WebKit terminan al salir la app.
- **Disco:** tras las corridas no hay nada de la app en `~/Library/WebKit`, `~/Library/Caches`, `~/Library/HTTPStorages` ni `~/Library/Containers` (D-65).

#### Memoria y CPU (criterios 6 y 8)

`mem.sh`, en el scratchpad: la app del spike en release, en un `LITHEMUX_HOME` vacío (sin sesiones), sin teclado ni ratón. CPU de 15 a 75 s después de arrancar; footprint con `footprint`.

| | App | WebKit GPU | WebKit Networking | WebKit WebContent | Total |
|---|---|---|---|---|---|
| Sin página: CPU en reposo | 0,13 % | — | — | — | 0,13 % |
| Sin página: footprint | 61 MB | — | — | — | 61 MB |
| Con una página en localhost: CPU en reposo | 0,13 % | 0,00 % | 0,02 % | 0,03 % | 0,18 % |
| Con una página en localhost: footprint | 66 MB | 12 MB | 6 MB | 24 MB | 108 MB |
| 20 s después de cerrar la página: footprint | 67 MB | 12 MB | 6 MB | 11 MB | 96 MB |

- **La página cuesta unos 47 MB:** 5 MB en la app y 42 MB en los tres procesos de WebKit.
- **Al cerrar la página, los procesos de WebKit siguen vivos** y WebContent baja a 11 MB. Terminan al salir la app (comprobado en las cuatro corridas de red). Si la pestaña completa sale adelante, conviene ver si soltar la última página puede soltarlos también.
- Con 20 sesiones y dos a la vista, como en la Fase 2, la tabla siguiente.

`scripts/accept-phase2` (20 sesiones, dos a la vista, sin página abierta), con el binario de release normal y con el del spike copiado en `target/release`, en orden normal, spike, spike, normal. Al final volvió el normal (idéntico byte a byte a la copia previa, sin WebKit en `otool -L`):

| Corrida | Build | CPU en reposo (60 s) | Footprint | Pico | Programas vivos al salir |
|---|---|---|---|---|---|
| 1 | normal | 0,20 s (0,33 %) | 107 MB | 149 MB | 0 de 2 |
| 2 | spike | 0,22 s (0,37 %) | 111 MB | 148 MB | 0 de 2 |
| 3 | spike | 0,22 s (0,37 %) | 104 MB | 147 MB | 0 de 2 |
| 4 | normal | 0,21 s (0,35 %) | 107 MB | 149 MB | 0 de 2 |

La diferencia de CPU es de 0,01 a 0,02 s en 60 s, del orden de la resolución de `ps` (0,01 s): **igual dentro de lo que se puede medir así.** La memoria no cambia. Con una página abierta, la CPU de la app tampoco cambia (0,13 % con y sin página en `mem.sh`).

**Por qué los procesos de WebKit no cuentan en el medidor de la §3.3:** el medidor suma el árbol de procesos de cada sesión, y su total el de la app. Los procesos de WebKit no son hijos de la app: los lanza `launchd` como servicios XPC (su padre es el pid 1). Para atribuírselos a la app habría que preguntar al sistema qué proceso es «responsable» de ellos, y esa función no es una API pública de macOS. Si la pestaña completa sale adelante, la opción honesta es mostrar aparte lo que mide WebKit, por los pids que tenga la app, sin sumarlo a las sesiones.

#### Veredicto

**Ningún criterio falló. El GO queda pendiente de tres comprobaciones que no puedo hacer yo** (D-66):
- el teclado (criterio 4);
- la latencia de tecleo (criterio 8);
- el cambio de escala entre pantallas (criterio 1).

Mientras tanto, el código se queda tras el feature, apagado y fuera del release, y la pestaña completa no se implementa.
- **Si las tres pasan, es GO.** La pestaña completa se planifica como bloque aparte, y Jhon decide si se mantiene el `unsafe`.
- **Si alguna falla y no tiene arreglo dentro de los 2 días del spike, es NO-GO.** Se borra lo que lista D-64 y queda este reporte con lo medido.

### Incidente 20:36

**Qué pasó.** Para medir la latencia de tecleo (criterio 8) envié teclas sintéticas con `CGEvent`. La ventana de lithemux quedó detrás de cmux y las teclas cayeron en cmux, en el Mac de Jhon mientras lo usaba. Apareció el diálogo de cerrar sesión del sistema; Jhon lo canceló.

**Cronología** (hora local, por el `mtime` de los archivos de las herramientas):

- **20:35:55 a 20:36:17, corrida 1:**
  - `c3/start.sh` lanzó `c3/app-plain` y su ventana quedó detrás de cmux;
  - `click <pid> 700 400` hizo clic por coordenadas de pantalla, y el clic cayó en cmux;
  - `typecmd.sh` falló por un error de zsh y solo envió un Enter;
  - `keylat 200 50` envió 200 letras sin modificadores, una cada 50 ms, en un ciclo que incluía la `q`.
- **20:36:26 a 20:36:41, corrida 2:** `ctrl+c`, luego `python3 r.py 200 a.txt` con Enter, luego otras 200 letras.
- La planificadora ordenó detener todo. Lo reporté con esta cronología. No quedó nada enviando entrada.

**Causa:**

- Las herramientas enviaban teclas a la app que estuviera al frente, sin comprobar cuál era. El clic por coordenadas no garantizaba que la ventana bajo el punto fuera de lithemux.
- **Sobre el diálogo de cerrar sesión, una hipótesis, no un hecho:** nunca envié `cmd+shift+q` ni otra combinación del sistema. Lo más probable es que una `q` sin modificadores coincidiera con `cmd+shift` pulsados por Jhon: los eventos se crean sin fuente propia y el sistema puede mezclarlos con los modificadores que estén abajo.

**Guardas nuevas:**

- `click` y `keylat` comprueban, en el mismo programa y antes de cada tecla, que el pid de lithemux es la app al frente, y abortan si no lo es.
- Antes de un clic, `click` activa lithemux y comprueba que la ventana más al frente en ese punto sea suya.
- `keylat` solo usa letras sin `q`, `h`, `m` ni `w`, y vacía los modificadores de cada evento.
- **Reglas de la planificadora, vigentes:**
  - ninguna tecla ni clic sintético sin esa comprobación;
  - nunca combinaciones que atiende el sistema (`cmd+shift+q`, `cmd+q`, `cmd+opt+esc`, `ctrl+cmd+q`, `cmd+tab`);
  - las pruebas de foco y teclado las hacen la planificadora y Jhon;
  - la ejecutora mide solo lo que no usa teclado.

**Lección, no regla H.** Las herramientas viven en el scratchpad, fuera del repo, y el lint de hallazgos revisa el repo: una regla H no las vería. Lo que sirve es la regla de trabajo de arriba: nada sintético sin comprobar la app al frente en el mismo script, y las pruebas de teclado a cargo de una persona.

**Segundo tropiezo, sin entrada sintética.** De 20:51 a 22:19, la medición de memoria se quedó colgada en silencio: el temporizador de salida del spike solo corría si había una página abierta, y la variante sin página nunca terminaba. Arreglos:
- el temporizador ya no depende de la página;
- a pedido de la planificadora, `mem.sh` y `measure.sh` tienen ahora un tope de tiempo externo (`bounded_wait.zsh`): si la app sigue viva al llegar el tope, la cierran ellos y escriben «timeout» en el resultado.

### Checklist de cierre

Corrida después del último cambio. Ese cambio partió `Workspace::new` y `render_toolbar`, que pasaban de 50 líneas, y no cambió la conducta. Las mediciones de arriba usan el binario de antes de esa partición, con el temporizador de salida ya arreglado.

| Paso | Resultado |
|---|---|
| `cargo fmt --all --check` | limpio |
| `cargo clippy --workspace --all-targets -- -D warnings` | 0 errores, 0 avisos |
| ídem con `--features lithemux-app/webview-spike` | 0 errores, 0 avisos |
| `cargo test --workspace` | 773 pasan, 0 fallan |
| ídem con `--features lithemux-app/webview-spike` | 773 pasan, 0 fallan |
| `cargo build --release` | compila; sin WebKit en `otool -L` |
| `cargo deny check` (todas las features) | advisories, bans, licenses y sources ok |
| `scripts/lint-findings` | 11 reglas, sin hallazgos |
| Tamaños (código de `src/`) | ningún archivo de más de 300 líneas ni función de más de 50 |
| `unsafe` nuevo | solo `crates/webview-spike/src/configuration.rs`, con `// SAFETY:` (D-64) |
| `.githooks/pre-commit` | pasa sobre el stage |
| `scripts/accept-phase2` | CPU 0,33–0,37 %, 0 programas vivos al salir, con y sin el spike |
| Stage | `git add -A`: 47 archivos. `docs/PLAN.md` ya venía en stage, con los criterios de la §3.7 de la planificadora |

### Pendiente y límites

- **Criterios 4 y 8 (latencia):** los prueban la planificadora y Jhon con los pasos 3 y 4 del Bloque 3C de `F3-prueba-manual.md`. Las herramientas de la latencia están en el scratchpad de la ejecutora, que se borra al reiniciar.
- **Criterio 1, cambio de escala:** necesita una segunda pantalla con otra escala.
- **Tooltips de gpui** sobre el área de la página: quedan debajo.
- **`cmd+c/v/a` dentro de la página:** sin probar. Según el código de `wry` 0.57, puede que copiar y pegar no lleguen a la página si el menú Edit de la app no los reenvía.
- Si sale GO, mantener el `unsafe` en la versión final lo decide Jhon al planificar la pestaña completa (D-64).

### Lo que necesita a Jhon y a la planificadora

- Los pasos 1 a 4 del Bloque 3C de `F3-prueba-manual.md`. Con los pasos 3 y 4 se decide el GO o el NO-GO (D-66).
- Cerrar `c3/app-plain` (pid 88214), que quedó abierta desde la medición de las 20:36. El `kill` me fue denegado y no busco otra vía.
- El servidor local de las mediciones (`python3 -m http.server 8765`, pid 85063) sigue vivo, solo en `127.0.0.1`. Se puede cerrar al terminar los pasos 3 y 4, que lo usan.

## Ronda de correcciones del bloque 3C

*2026-11-23. Lo confirmado por la auditoría independiente. Decisiones: ampliaciones de D-63 y D-66, y D-67 y D-68 nuevas. Sin regla H nueva (por qué, en D-67). Sin teclas ni clics sintéticos: no ejecuté la app; los pasos de la app son de la planificadora y Jhon.*

### Correcciones

| # | Qué | Cómo |
|---|---|---|
| 1 | **Página fantasma** (importante): al borrar la única sesión de un panel de una división, su página quedaba encima del otro panel, y el panel siguiente heredaba la página por reutilizar el id | `Layout` recuerda el último id que dio y no lo repite (`last_id`, compatible con lo guardado). Las páginas siguen a la disposición en un solo lugar (`Browsers::follow_the_layout(&Layout)`), llamado desde `follow_the_sessions` y en cada cuadro, desde el `render` de `Workspace` (D-67) |
| 2 | **pid reutilizado:** la tarjeta volvía a decir «open elsewhere (pid N)» si macOS reutilizaba el pid | en cada refresco (3 s) se anotan los procesos vistos terminar, y uno anotado no vuelve (`ended_holders`, D-68). Ya no hay `is_alive` en cada dibujo |
| 3 | **`claude_path` con comillas:** Ajustes lo mostraba vacío, y el mensaje decía «not an executable» de algo que sí lo era | el error lleva el motivo real: comillas, no absoluta, no existe, carpeta o no ejecutable. Cada motivo tiene su texto en los dos idiomas, con cómo arreglarlo y que vacía usa el `claude` del PATH. Ajustes muestra el valor guardado tal cual y el mismo aviso debajo (ampliación de D-63) |
| 4 | **Pruebas que faltaban** | integración con el probe real: carpeta y archivo sin permiso de ejecución. El panel y la tarjeta salen ahora de una sola función (`session_status`, que también usa la paleta), con una prueba de que dicen lo mismo |
| 5 | **Detalles** | referencias «D-63» del spike corregidas a D-64; con el spike, el botón dice «Open a browser tab (spike)» y no «coming later»; `browser_spike` exige `target_os = "macos"` además del feature; `Page::place` y `Page::focus` no llaman a `wry` si la vista no está en una ventana, porque `wry` haría `window().unwrap()` en medio del dibujo |
| 6 | **CI y checklist** | `ci.yml` corre también Clippy y los tests con `--features lithemux-app/webview-spike`. El checklist de este reporte también. El checklist de `docs/PLAN.md` es de la planificadora y no lo toqué |

Los cinco límites que no se arreglan ahora quedaron anotados en D-66, para el bloque de la pestaña completa.

### Pruebas que vi fallar antes del arreglo

- **`pane_ids_test`:** «el id de un panel cerrado no se da a uno nuevo» y «un panel vaciado al borrar su sesión no presta su id».
- **`browsers_test`:** «un panel nuevo no recibe la página de uno cerrado». Lo vi fallar volviendo `next_id` a la regla vieja y pasar con la nueva.
- **`preferences_test`:** «un `claude_path` guardado mal se muestra tal como está».

**No las vi fallar:**

- **Las otras tres de `browsers_test`:** prueban la función de seguimiento nueva, que antes no existía en esa forma. El bug estaba en un camino de la vista que no la llamaba, y la llamada en cada cuadro es código de vista. Por eso, el paso 5 del Bloque 3C de la prueba manual.
- **Las de los motivos de `claude_path`** (política, casos de uso, textos y Ajustes): se escribieron con los tipos nuevos, que antes no tenían motivo. La carpeta y el archivo sin permiso ya los rechazaba el código anterior; lo nuevo es el motivo.
- **`ended_holders` y la prueba del panel y la tarjeta:** nacieron con su función.

### Checklist de cierre

Corrida después del último cambio:

| Paso | Resultado |
|---|---|
| `cargo fmt --all --check` | limpio |
| `cargo clippy --workspace --all-targets -- -D warnings` | 0 errores, 0 avisos |
| ídem con `--features lithemux-app/webview-spike` | 0 errores, 0 avisos |
| `cargo test --workspace` | 788 pasan, 0 fallan |
| ídem con `--features lithemux-app/webview-spike` | 792 pasan, 0 fallan |
| `cargo build --release` | compila; sin WebKit en `otool -L` |
| `cargo build --release -p lithemux-app --features webview-spike` | compila. Después, `target/release` volvió al binario sin el spike |
| `cargo deny check` | advisories, bans, licenses y sources ok |
| `scripts/lint-findings` | 11 reglas, sin hallazgos |
| Tamaños (código de `src/`) | ningún archivo de más de 300 líneas ni función de más de 50 |
| `unsafe` | solo `detached.rs` y `crates/webview-spike/src/configuration.rs`, como antes |
| `.githooks/pre-commit` | pasa sobre el stage |

### Lo que necesita a Jhon y a la planificadora

- **Pasos 2 y 5 del Bloque 3C** de `F3-prueba-manual.md`. El 2 se amplió con el aviso de Ajustes y el caso de la carpeta; el 5 es nuevo: ninguna página queda fuera de un panel.
- **Pasos 3 y 4:** siguen igual (criterios 4 y 8).
- **El checklist de `docs/PLAN.md`:** si debe nombrar la corrida con el feature, eso lo decide la planificadora.

## Bloque 3D · Filtro de la barra lateral y tema a mano (§3.8)

*2026-12-02. Decisiones D-69 y D-70. Sin hallazgos nuevos ni reglas H. Sin commit: todo queda en stage.*

Antes de escribir la vista, le pregunté a la planificadora cinco cosas en las que la §3.8 no cuadraba del todo con el código:
- dónde va la política;
- qué recorre el teclado sin texto;
- qué pasa con una categoría plegada;
- qué cuentan los números;
- qué compara el texto.

Aceptó mis propuestas y precisó la de los números. Quedan en D-69.

### Qué se hizo

| Parte | Cómo |
|---|---|
| Filtro por estado | «Todas · Activas · Inactivas» arriba de la barra, cada una con su número. Se guarda en el ajuste `sidebar_filter`, que acepta también `lithemux config`. |
| La coordinadora manda | En `core`, `session/domain/sidebar_filter_policy.rs`, pura: con coordinadora, la categoría entera va con el estado de ella; sin ella, sesión por sesión. Las categorías vacías se ocultan cuando hay filtro o texto. |
| Activa | `Status::is_active`: vivo aquí o en otro lado. Incluye «open elsewhere» y una sesión que corre en otra terminal. |
| Filtro de texto | Campo con cmd+f (y «Visualización → Buscar en la barra lateral»). Busca en título y slug con el plegado de la paleta. La coordinadora de una coincidencia va atenuada como cabecera. Esc vacía y devuelve el teclado. Una categoría plegada con coincidencias se abre mientras hay texto. |
| Teclado | cmd+alt+↑/↓ recorre lo que la barra muestra y salta la coordinadora atenuada. |
| Tema | «Visualización → Tema» con Sistema, Claro y Oscuro, marcado el que está en uso. Guarda por el mismo camino que Ajustes. El menú se rehace cuando cambia el tema o el idioma. |
| Textos | `locales/en.toml` y `locales/es.toml`: secciones `sidebar`, `menu_bar` y `settings`. |

### Pruebas

Escritas desde la §3.8 y las respuestas de la planificadora, antes del código, salvo las dos del tema que se indican abajo:

- **Política pura en `core`** (`sidebar_filter_policy_test.rs`, 14). Cubre:
  - la coordinadora activa y la hibernada;
  - la categoría sin coordinadora;
  - «abierta en otro lado»;
  - el texto con tildes y mayúsculas, y el slug sí pero la categoría no;
  - la coordinadora atenuada;
  - los dos filtros combinados;
  - los números, y que Activas + Inactivas = Todas.
- **Ajuste** (`preferences_test`, `config_policy_test`): se guarda, arranca en «Todas» y uno mal guardado vuelve a «Todas».
- **App, sin gpui** (`sidebar/test/filter_test.rs`, 10, y `status_test`). Cubre:
  - el árbol sin filtro queda igual;
  - las categorías que se vacían;
  - las fijadas;
  - la cabecera atenuada;
  - la categoría plegada que se abre;
  - el orden del teclado;
  - qué estados cuentan como activos.
- **Tema:**
  - el submenú marca el elegido y se dice en los dos idiomas (`theme_menu_test.rs`);
  - de punta a punta contra una base real, Ajustes y el menú ofrecen los mismos tres valores, y lo guardado se lee como lo elegido con la paleta correcta (`tests/integration/theme_choice_test.rs`).
  - Que gpui repinte todo sin reiniciar se prueba a mano (paso 4 del Bloque 3D). El porqué está en D-70.

**Las que vi fallar:** las de la política, el ajuste, el árbol filtrado y `is_active`. Fallaron **al compilar**, porque los tipos y funciones no existían aún; ninguna falló por una aserción antes de su código.

**No las vi fallar:** las dos del tema (`theme_menu_test` y `theme_choice_test`). Las escribí después del submenú.

### Checklist de cierre

Corrida después del último cambio de código; después solo cambiaron documentos:

| Paso | Resultado |
|---|---|
| `cargo fmt --all --check` | limpio |
| `cargo clippy --all-targets -- -D warnings` | 0 errores, 0 avisos |
| ídem con `--features lithemux-app/webview-spike` | 0 errores, 0 avisos |
| `cargo test` | 819 pasan, 0 fallan (eran 788) |
| ídem con `--features lithemux-app/webview-spike` | 823 pasan, 0 fallan (eran 792) |
| `cargo build --release` | compila; sin WebKit en `otool -L` |
| `cargo deny check` | advisories, bans, licenses y sources ok, después de subir `cookie` (abajo) |
| `scripts/lint-findings` | 11 reglas, 795 archivos, sin hallazgos |
| `unsafe` | solo `detached.rs` y `crates/webview-spike/src/configuration.rs`, como antes |
| `unwrap`/`expect` en código nuevo de producción | ninguno |
| Tamaños | los archivos nuevos y tocados de `src/` bajo 300 líneas, salvo `menu_test.rs` (309; tenía 308) |

**RUSTSEC-2026-0594** (`cookie` 0.18.2, que llega solo por `wry` y se publicó después del 3C): se subió `cookie` a 0.18.3, el parche que cabe en el `^0.18` de `wry`, con `cargo update -p cookie --precise 0.18.3`. Al resolver, Cargo pasó `cssparser-macros`, que no se compila en macOS, de `syn` 3 a `syn` 2, que ya estaba; `deny.toml` no cambió.

### Desviaciones y riesgos

- **La §3.8 decía** que cmd+alt+↑/↓ solo recorre lo visible «mientras tenga texto». Ahora lo hace siempre, por decisión de la planificadora, que corrige el plan.
- **Una sesión nueva** creada en una categoría sin coordinadora, con el filtro en «Inactivas», se ve mientras está sin iniciar. Al abrirla pasa a activa y sale de la vista. Es lo que pide la regla, pero puede sorprender.
- **El plegado del texto se hace en cada dibujo de la barra.** Con 100 sesiones es despreciable; no lo medí con 1.000.

### Lo que necesita a Jhon y a la planificadora

- **Pasos 1 a 5 del Bloque 3D** de `F3-prueba-manual.md`: filtro, «abierta en otro lado», texto, tema e idioma.

## Ronda de correcciones del bloque 3D

*2026-12-02. Tras la auditoría independiente; sin hallazgos importantes. Decisiones: D-69 ampliada y D-70 corregida. Sin reglas H nuevas: ningún hallazgo era un bug que hubiera llegado a un commit. Sin commit: todo queda en stage.*

### Correcciones

| # | Qué | Cómo |
|---|---|---|
| 1 | Clic en una categoría mientras se busca | No hace nada, y su menú no ofrece contraer. El plegado guardado no cambia en silencio. La regla vive en `fold_command`. |
| 2 | cmd+f con la paleta o un menú abiertos | Cierra primero lo que esté abierto. |
| 3 | Tests del tema | Recorren el camino desde el menú real: `chosen_by`/`stored_by` → base real → paleta, por el nombre que ve el usuario. Ajustes se compara con el menú real. |
| 4 | Reglas en la app | En el dominio, con `sidebar_view`: qué categorías se ven, el plegado mientras se busca, «Todas sin texto = igual» e `is_searching`. La app solo arma el árbol. |
| 5 | Teclas en la búsqueda | Enter abre la primera sesión visible y devuelve el teclado. cmd+t, cmd+w, cmd+d, cmd+1…9, paneles y pestañas se le entregan al área de trabajo. |
| 6 | Recorrer con filtro | `step_from`: parte de donde estaba la sesión en el orden completo si ya no se ve. |
| 7 | cmd+f con el spike | `browsers.focus(None)` antes de enfocar la búsqueda. |
| 8 | Desplazamiento | `sidebar/reveal.rs`: una sesión oculta por un filtro se vuelve a mostrar con desplazamiento cuando reaparece. |
| 9 | Espacios | Los repetidos cuentan como uno, en lo escrito y en el título. |
| 10 | Nits | Sin los textos `settings.sidebar_filter`: `texts_of` devuelve `None` para los ajustes sin fila. Comentario de `config_policy.rs` corregido. D-70 corregida en lo de `as_str` y `THEMES`. |

**Límites anotados en D-69:**
- **Una coordinadora fijada** sale atenuada en «Fijadas». Lo fija un test.
- **La «İ»** no se pliega a «i». Pasa igual en la barra y en la paleta.

### Pruebas que vi fallar antes del arreglo

- **Por aserción:**
  - los espacios repetidos (1);
  - el plegado mientras se busca (2). Escribí antes `fold_command` y el menú con el comportamiento viejo;
  - `step_from`, `first_shown` y `reveal` (3), también contra versiones con el comportamiento viejo.
- **El tema:** cambiando a propósito `UseLightTheme` por `UseDarkTheme` en el submenú fallaron 3 (los dos de integración y el de la marca). Después volví el cambio.
- **Solo al compilar:** las de `sidebar_view`, porque la función no existía.
- **No las vi fallar:**
  - `whole_order`: la escribí completa desde el principio;
  - la de la coordinadora fijada: fija un comportamiento que ya existía.

### Checklist de cierre

Corrida después del último cambio de código; después solo cambiaron documentos:

| Paso | Resultado |
|---|---|
| `cargo fmt --all --check` | limpio |
| `cargo clippy --all-targets -- -D warnings` | 0 errores, 0 avisos |
| ídem con `--features lithemux-app/webview-spike` | 0 errores, 0 avisos |
| `cargo test` | 834 pasan, 0 fallan |
| ídem con `--features lithemux-app/webview-spike` | 838 pasan, 0 fallan |
| `cargo build --release` | compila; sin WebKit en `otool -L` |
| `cargo deny check` | advisories, bans, licenses y sources ok |
| `scripts/lint-findings` | 11 reglas, 799 archivos, sin hallazgos |
| Tamaños | ningún archivo en stage de `src/` con más de 300 líneas |
| `unsafe` | solo `detached.rs` y `crates/webview-spike/src/configuration.rs` |
| `.githooks/pre-commit` | pasa sobre el stage |

### Lo que necesita a Jhon y a la planificadora

- **Paso 6 del Bloque 3D** de `F3-prueba-manual.md`, nuevo: plegado, Enter, atajos en la búsqueda, cmd+f con algo abierto, recorrer con «Inactivas», desplazamiento, espacios y spike.
- Lo que tiene vista (5, 7 y 8, y el clic del 1) está cubierto por funciones puras donde se pudo. Lo demás solo se ve con la app.

## Bloque 3F · Dictado dentro de la sesión

*2026-12-02. Opción A de la §3F, en la rama `feat/dictado` (worktree `~/Personal/lithemux-dictado`). Decisión: D-71. Sin reglas H nuevas; H-002 se amplió con una excepción aprobada. Sin commit: todo queda en stage.*

### Qué se hizo

| Parte | Dónde |
|---|---|
| Botón de micrófono en la barra de cada panel, junto a «+» | `workspace/pane_view.rs` |
| «Edición → Dictar» y cmd+alt+M, sin contexto de teclado (sirven desde la búsqueda y desde la paleta, que se cierra) | `app_shell/menus.rs`, `app_shell/dictation_flow.rs`, `workspace/dictation.rs` |
| Dónde cae el texto: el panel del botón, o el que tiene el foco si se pidió desde el menú; nada si no hay una sesión con su programa corriendo | `workspace/dictation_policy.rs` (pura) |
| El foco pasa a la terminal de ese panel y, dos cuadros después, se le pide el dictado a macOS | `Workspace::dictate` |
| El único `unsafe` nuevo: `sendAction:to:from:` con `startDictation:` por la cadena de respuesta | `crates/macos-dictation/src/start.rs` (crate con `unsafe_code = "deny"`) |
| Un salto de línea que llegue como texto se vuelve espacio: solo Return envía | `terminal_view/composition.rs` |
| Textos | `locales/en.toml`, `locales/es.toml` |

**Verificado en `ime.rs`:** el texto provisional (`setMarkedText` → `replace_and_mark_text_in_range`) solo se guarda en la composición. Al pty llega solo lo de `insertText` (`replace_text_in_range`). Detalle en D-71.

### Pruebas

- **`workspace/test/dictation_policy_test.rs`** (6), sobre la disposición real de `core`:
  - el botón de un panel sin foco dicta en ese panel y le da el foco;
  - el menú dicta en el panel con foco;
  - el botón del panel con foco y el menú terminan en la misma sesión;
  - un panel vacío toma el foco y no dicta;
  - una sesión sin su programa no recibe dictado;
  - el botón de un panel que ya no existe no cambia nada.
- **`app_shell/test/dictation_menu_test.rs`** (4):
  - «Edición» tiene una sola entrada de dictado, en los dos idiomas, y su acción es `Dictate`;
  - cmd+alt+M dispara `Dictate`;
  - no choca con un atajo del área de trabajo;
  - los textos existen en los dos idiomas.
- **`composition_test.rs`** (2 nuevas):
  - el texto provisional que crece no envía nada, y el definitivo se envía una vez;
  - ningún salto de línea (`\n`, `\r`, `\r\n`, U+2028, U+2029) llega como Enter.
- **`single_source_guards.rs`:** la guarda de lints del manifiesto revisa también `macos-dictation`.

**Las que vi fallar antes del código** (contra funciones vacías):
- por aserción: 4 de la política, 2 del menú y el atajo, y la del salto de línea;
- por un texto inexistente: la de los textos;
- la guarda del manifiesto, porque el crate no existía.

**No las vi fallar:**
- la del texto provisional: verifica un comportamiento que ya existía;
- «mismo resultado desde el botón y el menú», «panel que ya no existe» y «no choca con el área de trabajo»: pasaban contra las funciones vacías.

**Lo que no cubre un test:** que el clic en el botón llame a `dictate` y que macOS dicte. El proyecto no tiene el arnés de gpui (D-70), y la voz la prueba Jhon (`F3-prueba-manual.md`, Bloque 3F).

### Checklist de cierre

Corrida después del último cambio de código; después solo cambiaron documentos:

| Paso | Resultado |
|---|---|
| `cargo fmt --all --check` | limpio |
| `cargo clippy --all-targets -- -D warnings` | 0 errores, 0 avisos |
| ídem con `--features lithemux-app/webview-spike` | 0 errores, 0 avisos |
| `cargo test` | 846 pasan, 0 fallan (eran 834) |
| ídem con `--features lithemux-app/webview-spike` | 850 pasan, 0 fallan (eran 838) |
| `cargo build --release` | compila; sin WebKit en `otool -L` |
| `cargo deny check` | advisories, bans, licenses y sources ok |
| `scripts/lint-findings` | 11 reglas, 808 archivos, sin hallazgos |
| `unsafe` | `detached.rs`, `webview-spike/src/configuration.rs` y `macos-dictation/src/start.rs` (nuevo, D-71) |
| `unwrap`/`expect` en código nuevo de producción | ninguno |
| Tamaños | ningún archivo en stage de `src/` con más de 300 líneas |
| `.githooks/pre-commit` | pasa sobre el stage |

La primera corrida falló en la prueba de arquitectura: `lib.rs` del crate nuevo tenía código, y la regla pide que solo declare módulos. La función pasó a `start.rs`, y `lib.rs` quedó como el del spike.

### Desviaciones y riesgos

- **`[NSApp startDictation:nil]` se cambió por `sendAction:to:from:`** con la misma acción y sin destino. No es API pública de `NSApplication`, y así no hay excepción si nadie la atiende (D-71).
- **El atajo cmd+alt+M lo elegí yo:** el plan no lo nombraba. La planificadora puede cambiarlo.
- **Saltos de línea:** dictar «nueva línea» deja un espacio, no un salto. Es lo que exige «nunca se manda Enter».
- **`unmarkText`:** si macOS terminara un dictado así y no con `insertText`, la frase se perdería, sin llegar a medias. Se ve en el paso 4.
- **Puede haber dos entradas de dictado** en «Edición», si macOS añade la suya. Paso 7.
- **El `unsafe` lo decide Jhon.** Sin él, se borran el crate, el botón, el menú y la ampliación de H-002.

### Lo que necesita a Jhon y a la planificadora

- **El `.app` desde el worktree:** lo arma la planificadora; yo no lo armé.
- **Pasos 1 a 7 del Bloque 3F** de `F3-prueba-manual.md`, con voz.
- **Decidir** el `unsafe` y el atajo.

## Ronda de correcciones del bloque 3F

*2026-12-02. Tras la auditoría independiente, que dio el bloque por apto para la prueba con voz, y el hallazgo de la planificadora en el `.app`. D-71 actualizada. Sin reglas H nuevas: nada llegó a un commit. Sin commit: todo queda en stage.*

### Correcciones

| # | Qué | Cómo |
|---|---|---|
| 1 | Reentrada (importante) | `start_dictation` corre en una tarea aparte (`spawn_in`), fuera de todo préstamo de gpui, dos cuadros después de mover el foco |
| 2 | `choose` sin destino | El spike vuelve a la terminal solo si hay dónde dictar; el botón de un panel que ya no existe no hace nada ni avisa |
| 3 | Composición al cambiar el foco | La terminal descarta lo que componía al perder el foco. El límite de la vista única queda en D-71 |
| 4 | Aviso de sesión que no corre | `DictationTarget` distingue panel vacío, sesión que no corre y panel inexistente. Texto nuevo: «Esta sesión no está corriendo» |
| 5 | Atajo | Se queda ⌥⌘M, con la frase de D-71 corregida. El test de choques junta las cuatro tablas (área de trabajo, sesiones, barra de menús, copiar/pegar). El texto del botón ya no lleva el atajo |
| 6 | Un solo camino | `Dictate { pane }`: el botón la despacha con su panel; el menú y el atajo, sin él. La atiende la ventana principal. El test que pasaba con código vacío se reescribió |
| 7 | Barra recortada | Los botones son `flex_none`; las pestañas se estrechan y se desplazan. El micrófono va justo después del «+». Reemplaza un punto de D-47 |
| 8 | Detalles | `menus` vuelve a ser privado. El tabulador también se vuelve espacio. La guía tiene la traza `LITHEMUX_IME_LOG` en los pasos 1 y 4 y dos pasos nuevos: cambiar de panel mientras se dicta y dictar con el dictado apagado |

### Pruebas que vi fallar antes del arreglo

- **Política** (`dictation_policy_test`, reescrita): 5 de 6 fallaron por aserción contra un esqueleto que siempre decía «panel inexistente». La sexta, la del panel cerrado, pasaba con ese esqueleto.
- **Tabulador:** quité `'\t'` de `without_line_breaks` y falló la aserción de `"ls\t"`. Después lo restauré.
- **No las vi fallar:**
  - el choque de atajos con las cuatro tablas, la acción del menú `Dictate { pane: None }` y el texto nuevo: los escribí junto con su código;
  - la tarea aparte, el descarte al perder el foco y la barra que no se recorta: no tienen test, porque no hay arnés de gpui. Van en la guía (pasos 2, 5 y 6).

### Checklist de cierre

Corrida después del último cambio de código; después solo cambió el reporte:

| Paso | Resultado |
|---|---|
| `cargo fmt --all --check` | limpio |
| `cargo clippy --all-targets -- -D warnings` | 0 errores, 0 avisos |
| ídem con `--features lithemux-app/webview-spike` | 0 errores, 0 avisos |
| `cargo test` | 847 pasan, 0 fallan |
| ídem con `--features lithemux-app/webview-spike` | 851 pasan, 0 fallan |
| `cargo build --release` | compila; sin WebKit en `otool -L` |
| `cargo deny check` | advisories, bans, licenses y sources ok |
| `scripts/lint-findings` | 11 reglas, 808 archivos, sin hallazgos |
| `unsafe` | `detached.rs`, `webview-spike/src/configuration.rs` y `macos-dictation/src/start.rs` |
| Tamaños | ningún archivo en stage de `src/` con más de 300 líneas |
| `.githooks/pre-commit` | pasa sobre el stage |

### Lo que necesita a Jhon y a la planificadora

- **Rearmar el `.app`** desde el worktree.
- **Pasos 1 a 9 del Bloque 3F,** con voz. Los nuevos son el 5 (cambiar de panel a media frase) y el 6 (dictado apagado), y la barra que no se recorta va en el 2.
- **Decidir** el `unsafe` y si ⌥⌘M se queda.

## Bloque 3G · Variantes de color

*2026-12-02. §3G, en `main`. Decisión: D-72. Sin reglas H nuevas. Sin commit: todo queda en stage, junto al `docs/PLAN.md` que la planificadora dejó en stage.*

### Qué se hizo

| Parte | Dónde |
|---|---|
| Ajustes `dark_colors` y `light_colors`, aceptados por `lithemux config`; un valor desconocido cae al de hoy | `core/.../settings/domain/colors.rs`, `config_policy.rs`, `preferences.rs` |
| Modo + paleta → `Appearance`, política pura | `core/.../settings/domain/appearance_policy.rs` |
| 7 paletas de interfaz y de terminal | `app/src/theme/dark_schemes.rs`, `light_schemes.rs` |
| La paleta en uso y los colores de la terminal | `theme::use_appearance`, `scheme_of`; `terminal_view/palette.rs` (ANSI por modo) |
| «Visualización → Tema»: modos, separador, «Colores oscuros» y «Colores claros» | `app_shell/colors_menu.rs`, `theme_menu.rs` |
| Una fila por modo en Ajustes | `settings_window/form.rs` |
| El menú se rehace también al cambiar una paleta (la función pasó de `window.rs` a `menus.rs`) | `app_shell/menus.rs` |
| Textos | `locales/en.toml`, `locales/es.toml` |

### Pruebas

- **`core`, `colors_test.rs`** (6):
  - los nombres del plan;
  - los tres modos por los dos estados de macOS y por cada paleta;
  - por defecto, las de hoy;
  - lo guardado es lo que se usa;
  - un valor desconocido cae al de hoy;
  - la línea de órdenes acepta solo las paletas de cada modo.
- **`theme_test.rs`** (5), recorriendo todas las paletas:
  - el contraste de todo texto sobre todo fondo (4,5:1, y 7:1 el texto sobre la ventana);
  - el texto sobre el acento;
  - Grafito y Papel con los valores de hoy;
  - cada paleta es de su modo y distinta de las demás;
  - los fondos y acentos son los del plan.
- **`terminal_view/test/palette_test.rs`** (3):
  - el texto de la terminal se lee sobre el fondo, la selección y el cursor;
  - los ANSI llegan a 3:1 sobre cada fondo;
  - los ANSI son los de su modo.
- **`theme_menu_test.rs`** (5):
  - la marca del modo;
  - los dos idiomas;
  - los submenús detrás del separador;
  - el menú marca la paleta guardada en cada modo;
  - cada entrada guarda su ajuste.
- **`form_test.rs`** (1): una fila por modo, con sus paletas, y por defecto las de hoy.
- **Integración, `theme_choice_test.rs`** (3, contra una base real):
  - el menú y Ajustes ofrecen lo mismo;
  - cada modo pinta en su modo;
  - cada entrada de colores pinta con la paleta que nombra.

**Las que vi fallar antes del código** (contra esqueletos):
- `core`: 4 de 6, por aserción;
- app: 8, por aserción. Las de los submenús detrás del separador, la marca y el guardado del menú, la fila de Ajustes, «los ANSI son los de su modo», «de su modo y distinta», los valores de hoy y los colores del plan.

**No las vi fallar:**
- en `core`, la de valores por defecto y la del valor desconocido: el esqueleto ya devolvía el valor por defecto;
- las de contraste: con el esqueleto todas las paletas eran Grafito, que ya pasaba;
- las de integración: no corrieron mientras fallaban las de la biblioteca, y al correr ya había código.

**Cambios a tests existentes:**
- los dos de modo de `theme_test` pasaron a la política de `core`;
- `theme_menu_test` y `theme_choice_test` se adaptaron al submenú con separador y submenús, y a `stored_by`, que ahora dice también qué ajuste guarda.

**Lo que no cubre un test:** que gpui repinte en vivo y que la ventana no destelle al abrir. El porqué está en D-70 y D-72; la prueba, en `F3-prueba-manual.md`, Bloque 3G.

### Checklist de cierre

Corrida después del último cambio de código; después solo cambió el reporte:

| Paso | Resultado |
|---|---|
| `cargo fmt --all --check` | limpio |
| `cargo clippy --all-targets -- -D warnings` | 0 errores, 0 avisos |
| ídem con `--features lithemux-app/webview-spike` | 0 errores, 0 avisos |
| `cargo test` | 849 pasan, 0 fallan (eran 834) |
| ídem con `--features lithemux-app/webview-spike` | 853 pasan, 0 fallan (eran 838) |
| `cargo build --release` | compila; sin WebKit en `otool -L` |
| `cargo deny check` | advisories, bans, licenses y sources ok |
| `scripts/lint-findings` | 11 reglas, 807 archivos, sin hallazgos |
| `unsafe` | solo `detached.rs` y `crates/webview-spike/src/configuration.rs`, como antes |
| `unwrap`/`expect` en código nuevo de producción | ninguno |
| Tamaños | ningún archivo en stage de `src/` con más de 300 líneas (`window.rs` pasaba de 300: la función de los menús se fue a `menus.rs`) |
| `.githooks/pre-commit` | pasa sobre el stage |

### Desviaciones y riesgos

- **Acento de `sand`:** `#a65a17` en lugar de `#b5651d`, por el contraste del texto blanco (D-72).
- **ANSI sin ajustar:** compartidos por modo, sobre 3:1 en todos los fondos; con `sand` y `mist` el mínimo baja de 4,2 (`paper`) a 3,9.
- **El destello al abrir** no se puede probar sin la app: Bloque 3G, paso 4.
- **Al unir `feat/dictado`** chocarán en `docs/decisiones.md`, `F3-reporte.md`, `F3-prueba-manual.md`, `menus.rs` (allí la entrada «Dictar» y `bindings()`; aquí la función de los menús y `set_menus` con `Preferences`) y los `.toml`. Los números D-71 y D-72 no se pisan.

### Lo que necesita a Jhon y a la planificadora

- **Pasos 1 a 5 del Bloque 3G** de `F3-prueba-manual.md`.

## Ronda de correcciones del bloque 3G

*2026-12-02. Tras la auditoría independiente: nada bloqueante. La planificadora comprobó con el `.app` que las 7 paletas salen bien al arrancar. D-72 actualizada. Regla nueva: H-012. Sin commit: todo queda en stage.*

### Correcciones

| # | Qué | Cómo |
|---|---|---|
| 1 | Hover de «Abrir»/«Reanudar» (importante) | Texto `on_accent` sobre el fondo de acento. No había otro caso. H-012 marca un `hover` que solo pone el fondo en `accent`, con el divisor del split como excepción |
| 2 | `working` contra `accent` en `forest` (importante) | `working` pasa a `#9ccc65`. Test de CIEDE2000 ≥ 15 entre `attention`, `working`, `accent` y `danger` en toda paleta, con la fórmula comprobada con los pares de referencia de Sharma |
| 3 | `ember` y `sand` | `danger` de `ember` a `#ff6b7a`; `attention` de `sand` a `#665000` |
| 4 | Frontera | Los 16 ANSI pasan a `theme` (`TerminalColors.ansi`, `theme/ansi.rs`); `terminal_view/palette.rs` solo lee. Las pruebas de contraste se mudaron a `theme/test`, con `color_math.rs` y la `every_appearance` de producción. `mod test` vuelve a ser privado |
| 5 | Entradas muertas | Una sola acción, `UseColors(Appearance)`, con un manejador; el menú sale de `every_appearance`. Las filas de Ajustes, también. El mensaje de error de `config` se arma desde `ALL` |
| 6 | Tests | Sin «los ANSI son los del modo»; ahora cada paleta tiene sus 16 ANSI legibles. Grafito y Papel se comparan enteros contra literales tomados de `HEAD`. La prueba de integración compara con el fondo de cada paleta, de hoy o del plan, y no con sí misma |
| 7 | Legibilidad | ANSI de `sand` y `mist` con amarillo `#7f6200` y cian `#237479` (≥ 4,6). Selección de `sand` a `#e6c79a` y de `mist` a `#b3cdee` (≥ 1,5 sobre el fondo, test nuevo) |
| 9 | Línea larga | El comentario de `config_policy.rs` se partió |

**No hecho:**
- **8 (opcional).** Construir `Live` exige un contexto de gpui, y el proyecto no tiene su arnés (D-70).
- **El `match` exhaustivo opcional.** Ya lo cubren el `match` de `scheme_of` y de las etiquetas de Ajustes, más el test de que `every_appearance` lista todo `ALL`.

### Pruebas que vi fallar antes del arreglo

- **Con los valores que señaló la auditoría** (puestos a propósito y restaurados después):
  - la de colores de estado («working and accent differ by 5.0»);
  - la de selección («Sand: selection 1.32»);
  - la de ANSI de las claras nuevas («Sand: ansi 3 is 4.0»);
  - la de Grafito entero, cambiando un solo campo.
- **H-012:** marca la línea de `HEAD` de `pane_view.rs` y no marca su ejemplo bueno.
- **No las vi fallar:** la referencia de CIEDE2000, el mensaje de error armado desde `ALL` y «cada paleta del ajuste está en la lista». Las escribí con su código.

### Checklist de cierre

Corrida después del último cambio de código; después solo cambió el reporte:

| Paso | Resultado |
|---|---|
| `cargo fmt --all --check` | limpio |
| `cargo clippy --all-targets -- -D warnings` | 0 errores, 0 avisos |
| ídem con `--features lithemux-app/webview-spike` | 0 errores, 0 avisos |
| `cargo test` | 854 pasan, 0 fallan |
| ídem con `--features lithemux-app/webview-spike` | 858 pasan, 0 fallan |
| `cargo build --release` | compila; sin WebKit en `otool -L` |
| `cargo deny check` | advisories, bans, licenses y sources ok |
| `scripts/lint-findings` | 12 reglas, 815 archivos, sin hallazgos |
| `unsafe` | solo `detached.rs` y `crates/webview-spike/src/configuration.rs` |
| `unwrap`/`expect` en código nuevo de producción | ninguno |
| Tamaños | ningún archivo en stage de `src/` con más de 300 líneas |
| `.githooks/pre-commit` | pasa sobre el stage |

### Lo que necesita a Jhon y a la planificadora

- **Paso 6 del Bloque 3G,** nuevo: el hover sobre el acento, los puntos de estado en Bosque y Brasa, y la selección y los ANSI en Arena y Bruma.

## Bloque 3E · `.app` instalable y pid reciclado

*2026-12-02, de noche, sin Jhon. §3E. Decisión: D-73. Sin reglas H nuevas: el pid reciclado era un hallazgo de la simulación de reinicio, que no llegó a un commit como bug de código nuevo. Sin commit: todo queda en stage.*

### Qué se hizo

| Parte | Dónde |
|---|---|
| Arma `lithemux.app` (tres binarios en release sin el spike, icono, `Info.plist`, firma ad hoc); `--install`, `--name`, `--id`, `--out` | `scripts/bundle.sh` |
| Cómo instalar, en inglés y en español; la línea de estado ya no dice «fase 0» | `README.md` |
| Una sesión es ajena solo si el pid de su lock es un `claude` de su conversación | `session_host/startup.rs` (`runs_its_conversation`); `hibernate_what_was_left_running` recibe la sesión entera |
| «3 s» → «unos 10 s» en el paso 2 del 3D, en sus dos esperas (al aparecer y al irse) | `F3-prueba-manual.md` |

### Pruebas

- **`session_host/test/startup_test.rs`** (4, sobre líneas de comando de ejemplo):
  - un pid vivo de otro programa, incluido uno con un `-r` que no es `claude`, no es la sesión;
  - un `claude` de otra conversación tampoco;
  - el `claude` de su conversación sí;
  - una sesión sin conversación no tiene `claude`.
- **Integración, `recycled_pid_test.rs`** (3, con el arranque real del host y el lector real de procesos):
  - con el pid del propio test en el lock, se hiberna;
  - con un `claude` falso de otra conversación, se hiberna;
  - con un `claude` falso de su conversación, se deja en `idle`.
- **`.app`:** armado en una carpeta temporal, en sus dos variantes, con `plutil -lint` y `codesign -v --strict`. No hay test automático: compilar en release dentro de `cargo test` costaría minutos en cada corrida.

**Las que vi fallar antes del código:**
- las 3 unitarias de «no es la sesión», contra un esqueleto que daba cualquier pid vivo por la sesión, como hacía el código;
- las 2 de integración que deben hibernar, contra el código anterior: la sesión quedaba en `Idle`. Es el hallazgo de la simulación.

**No las vi fallar:** «el `claude` de su conversación se deja», en sus dos versiones, porque es lo que ya hacía el código.

### Checklist de cierre

Corrida después del último cambio de código; después solo cambió el reporte:

| Paso | Resultado |
|---|---|
| `cargo fmt --all --check` | limpio |
| `cargo clippy --all-targets -- -D warnings` | 0 errores, 0 avisos |
| ídem con `--features lithemux-app/webview-spike` | 0 errores, 0 avisos |
| `cargo test` | 861 pasan, 0 fallan (eran 854) |
| ídem con `--features lithemux-app/webview-spike` | 865 pasan, 0 fallan (eran 858) |
| `cargo build --release` | compila; sin WebKit en `otool -L` |
| `cargo deny check` | advisories, bans, licenses y sources ok |
| `scripts/lint-findings` | 12 reglas, 817 archivos, sin hallazgos |
| `unsafe` | solo `detached.rs` y `crates/webview-spike/src/configuration.rs` |
| `unwrap`/`expect` en código nuevo de producción | ninguno |
| Tamaños | ningún archivo en stage de `src/` con más de 300 líneas |
| `.githooks/pre-commit` | pasa sobre el stage |

La primera corrida falló en la guarda de fuente única («ningún test corre el `claude` real»). Las líneas de comando de ejemplo tenían rutas `…/claude` escritas a mano, y el archivo contiene «Command» (de `CommandLine`), así que la guarda lo toma por uno que lanza procesos. Ahora se arman con la constante `CLAUDE_PROGRAM`.

### Lo que necesita a Jhon y a la planificadora

- **Bloque 3E** de `F3-prueba-manual.md`: instalar con `--install`, la versión de revisión y el pid reciclado con el del Dock.

## Ronda de correcciones del bloque 3E

*2026-12-02, de noche. Tras la auditoría independiente: nada bloqueante. D-73 reescrita. Sin reglas H nuevas: nada llegó a un commit. Sin commit: todo queda en stage.*

### Correcciones

| # | Qué | Cómo |
|---|---|---|
| 1 | `--install` con la app abierta (importante) | Se detiene antes de tocar nada si `pgrep -f` encuentra la app de esa ruta. Copia con `ditto` a `/Applications/.<nombre>.app.new.<pid>`, comprueba la firma, aparta la vieja, pone la nueva y borra la vieja; si algo falla, la vieja queda. D-73 ya no lo presenta como atómico. «Cierra la app» va en la guía y en el README |
| 2 | Binarios viejos (importante) | La carpeta sale de `cargo metadata` (`target_directory`): respeta `CARGO_TARGET_DIR` y `build.target-dir` |
| 3 | `--out /Applications --install` | `--out` y `--install` no van juntos |
| 4 | Nombres de otras apps | Antes de borrar un bundle, en `/Applications` o en `--out`, su `CFBundleIdentifier` debe empezar por `dev.lithemux`. El identificador nuevo también. El enlace de la CLI compara el nombre sin distinguir mayúsculas |
| 5 | `--locked` | En el `cargo build` |
| 6 | `--help` | Sale entero y con 0; una opción desconocida, con 2 |
| 7 | `pipefail` | El script pasa a bash con `set -euo pipefail`. `codesign` solo muestra lo que dice si falla |
| 8 | Orden en el arranque | Primero el pid, luego el lock; las líneas de comando, solo si el lock se tomó y el pid estaba vivo |
| 9 | Ante la duda | Si los procesos no se pueden leer (`read_command_lines_with` da `None`), la sesión se deja como está. El límite del `claude_path` con otro nombre está en D-73 |
| 10 | A `core` | `runs_conversation`, en `launch/domain/conversation_in_use.rs` junto a `conversation_in`, expuesta en su `mod.rs`, con sus 4 pruebas en `domain/test`. `conversations_held` no se reusa: guarda un solo pid por conversación (D-73) |
| 11 | Prueba de integración | El `claude` falso corre en su propio grupo de procesos y lo mata un guardia en `Drop`, con su `sleep`; comprobado que no queda ninguno. Cada prueba tiene su conversación |
| 12 | Docs | `pgrep -x Dock`; el paso 3 lanza `Contents/MacOS/lithemux-app` con `LITHEMUX_HOME`; versión con `plutil -p`; D-73 dice que `CFBundleVersion` nombra `HEAD` aunque haya cambios; con `--install` se arma en una carpeta temporal que se borra |

### Pruebas que vi fallar antes del arreglo

- **`runs_conversation` en `core`:** las 3 de «no la corre» fallaron por aserción contra un esqueleto que daba todo pid vivo por la sesión.
- **El script:** contra un `Safari.app` falso (`com.apple.Safari`) en una carpeta temporal, `--name Safari --out` se detuvo sin tocarlo. `cargo metadata` con `CARGO_TARGET_DIR` da esa carpeta. `-h` sale con 0 y una opción desconocida con 2. Las dos variantes pasan `plutil -lint` y `codesign -v --strict`.
- **No probado:**
  - `--install`: ni el reemplazo en `/Applications` ni la parada con la app abierta, porque la app instalada es la que usa Jhon. Va en la guía;
  - la lectura de procesos que falla: `sysinfo` no se puede hacer fallar desde una prueba.

### Checklist de cierre

Corrida después del último cambio de código; después solo cambió el reporte:

| Paso | Resultado |
|---|---|
| `cargo fmt --all --check` | limpio |
| `cargo clippy --all-targets -- -D warnings` | 0 errores, 0 avisos |
| ídem con `--features lithemux-app/webview-spike` | 0 errores, 0 avisos |
| `cargo test` | 861 pasan, 0 fallan (las 4 unitarias pasaron de la app a `core`) |
| ídem con `--features lithemux-app/webview-spike` | 865 pasan, 0 fallan |
| `cargo build --release` | compila; sin WebKit en `otool -L` |
| `cargo deny check` | advisories, bans, licenses y sources ok |
| `scripts/lint-findings` | 12 reglas, 817 archivos, sin hallazgos |
| `unsafe` | solo `detached.rs` y `crates/webview-spike/src/configuration.rs` |
| `unwrap`/`expect` en código nuevo de producción | ninguno |
| Tamaños | ningún archivo en stage de `src/` con más de 300 líneas |
| `.githooks/pre-commit` | pasa sobre el stage |
| Procesos de prueba | ningún `sleep` del `claude` falso queda vivo |

### Lo que necesita a Jhon y a la planificadora

- **Bloque 3E** de `F3-prueba-manual.md`, reescrito: cerrar la app antes de `--install` (y ver que se detiene si está abierta), la versión de revisión, el rechazo de un nombre ajeno y el pid reciclado con un home de prueba.

## Bloque 3H · Navegador completo

*2026-12-02/03, de noche, en la rama `feat/navegador` (worktree `~/Personal/lithemux-navegador`). Las tres decisiones de Jhon van con la recomendación de la planificadora como valor por defecto, en D-74 a D-76, marcadas «pendiente de confirmar por Jhon». Sin commit: todo queda en stage.*

### Paso 1 · De spike a producto

- **Crate y módulo:** `crates/webview-spike` → `crates/webview` (`lithemux-webview`), y `browser_spike/` → `browser/`.
- **Sin feature:** desapareció `webview-spike`. El navegador entra en todo build de macOS, y el release enlaza WebKit.
  - La CI ya no tiene los pasos del spike, y el checklist ya no corre Clippy ni las pruebas dos veces.
  - Los `cfg` que quedan son solo `target_os = "macos"`.
- **Separación:** `pane_browser.rs` se partió en:
  - `browser/state.rs` (estado) y `browser/page.rs` (la página de WebKit), sin acceso a `Workspace`;
  - `workspace/browser_tab.rs` (acciones), `workspace/browser_view.rs` (vista) y `workspace/browser_measure.rs` (temporizadores de medición, ahora con variables `LITHEMUX_BROWSER_*`).
- **De vuelta a privado:**
  - los campos `layout`, `texts`, `notice`, `browsers` y `browser_clicks`, y `changed`, vuelven a `pub(super)`;
  - la paleta y la ventana usan dos métodos públicos nuevos: `cover_the_pages` y `take_the_keyboard_from_the_pages`.
- **Lints y H-002** cubren `crates/webview`: el test del manifiesto y la exclusión de H-002 apuntan a la ruta nueva.
- **Checklist:** fmt, clippy 0, test 865/0 (las 4 del estado del spike ahora corren siempre), deny ok, lint-findings sin hallazgos, release con WebKit enlazado.
- **Medido para la decisión 3,** con el release, un `LITHEMUX_HOME` temporal, `about:blank` y sin enviar entrada:
  - con una página abierta hay tres procesos de WebKit: WebContent (unos 29 MB), Networking (13 MB) y GPU (27 MB);
  - al cerrarla terminan WebContent y Networking, y el GPU (unos 20 MB) sigue hasta que sale la app.

### Paso 2 · La pestaña en `pane.tabs` y en la disposición guardada

- **`core`:**
  - una página es una pestaña más del panel, con un id `page-<n>` que no se repite y que nunca tiene forma de UUID de sesión (`page_tab.rs`);
  - su URL vive en la disposición (`pages`, con `#[serde(default)]`), que se guarda como JSON. No hizo falta migración: una disposición de antes se lee igual;
  - `open_page`, `page_url`, `set_page_url` y `visible_pages` están en `layout_pages.rs`;
  - mover, reordenar y cerrar siguen siendo las mismas operaciones;
  - `active_session` y `visible_sessions` dejan fuera las páginas, así que lo que corre, despierta o marca leídas las sesiones no las ve;
  - `close_pane` devuelve solo sesiones, y `keep_sessions` conserva las páginas y descarta una pestaña de página sin URL.
- **La app:**
  - `Browsers` guarda las páginas por pestaña. Una página se crea la primera vez que su pestaña se muestra (la carga diferida del arranque sale de aquí), sigue con su pestaña adonde se mueva sin recargarse, se va al cerrarla y solo está en pantalla mientras su pestaña es la visible;
  - la pestaña de página se pinta como la de sesión, con ◎ en lugar del punto de estado, y su título es el de la página, con la URL como respaldo;
  - un solo canal lleva los eventos de cada página: clic, título, carga con su dirección, ventana nueva, descarga, navegación rechazada y atajos.
- **Pruebas:**
  - `core`, `page_tab_test.rs` (10). Vi fallar 9 por aserción contra esqueletos; la de cerrar el panel pasaba con ellos;
  - app, `browser/test/state_test.rs` (7, reescrita): carga diferida, mover sin recargar, cerrar, mostrar solo la visible, tapar y devolver el teclado, reintentar lo que no se pudo crear y el título;
  - app, `address_policy_test.rs` (7), adelantada del paso 3, porque la página ya decide adónde puede ir;
  - no pude ver fallar las de la app contra un esqueleto: la app no compila con la API vieja a medias. **Vistas fallar por mutación:**
    - no soltar la página al cerrar;
    - mostrarla siempre;
    - quitar la regla de `:3000`;
    - aceptar cualquier esquema.
    Cinco pruebas fallaron, y todo se restauró.
- **Checklist:** fmt, clippy 0, test 885/0, deny ok, lint-findings sin hallazgos, release con WebKit. `layout.rs` pasaba de 300 líneas y las páginas se fueron a `layout_pages.rs`.

### Pasos 3 a 6 · Barra, abrir, zoom y lo que dejó el spike

Los cerré con un solo checklist: seguí escribiendo el paso 4 mientras corría el del paso 3, así que ese no valía por separado.

- **Barra (paso 3):**
  - ← → con su estado (`can_go_back`/`can_go_forward`), ⟳ o ✕ según cargue, el campo de dirección y ↗ para abrir en el sistema (`workspace/browser_bar.rs`, `browser_view.rs`);
  - un `TextField` por pestaña de página: al enfocarlo, la página devuelve el teclado de AppKit; Enter pasa por `address_of`; Esc vuelve a la dirección de la página;
  - el campo sigue a la página mientras no se escribe en él.
- **Abrir (paso 4):**
  - `cmd+shift+B` (también en Archivo) y ◎ abren `about:blank` con el teclado en la dirección;
  - el clic en un puerto la abre en el panel de su sesión, y `cmd+clic` en el sistema;
  - `_blank` y `window.open` abren pestaña nueva;
  - las descargas van al sistema;
  - otros esquemas se rechazan con un aviso (D-77).
- **Carga diferida y zoom (paso 5):**
  - la carga diferida sale del paso 2;
  - zoom por página con `cmd+=`, `cmd+-` y `cmd+0`, también en Visualización, por niveles (`zoom_policy`).
- **Lo del spike (paso 6):**
  - `cmd+1…9` desde la página, reenviados por su script de inicio;
  - los tooltips del área de trabajo ocultan las páginas mientras están (`tooltip::over_pages`);
  - `in_whole_points` compensa el redondeo de `set_bounds`;
  - `cmd+a` y las dos pantallas quedan para la guía.

**Pruebas nuevas:**
- `zoom_policy_test` (3);
- `place_policy_test` (2);
- `shortcuts_test` (+1, `cmd+shift+B`).

**Vistas fallar por mutación:** el zoom sin tope (`zoom_stops_at_its_limits`) y el redondeo con `round` (`the_page_covers_its_whole_area_in_whole_points`); todo se restauró.

**Sin test, por no haber arnés de gpui:** la barra, el foco del campo, los menús con la página enfocada, el reenvío de `cmd+N` y los tooltips. Van en la guía (Bloque 3H).

**Medido con el release** (un `LITHEMUX_HOME` temporal, sin enviar entrada, muestras cada 10 s durante 2 min):

| | Procesos de WebKit nuevos | Sockets de red de la app o de esos procesos |
|---|---|---|
| Sin páginas | 0 | 0 |
| Con `about:blank` | 3 | 0 |

Sin rastro en `~/Library/WebKit`, `~/Library/Caches`, `~/Library/HTTPStorages` ni `~/Library/Containers`. Al cerrar la página queda solo el proceso GPU (D-76). Para la red usé `lsof`, no `nettop`: la prueba de 2 min con `nettop` sigue en la guía.

### Checklist de cierre

Corrida después del último cambio de código; después solo cambiaron documentos:

| Paso | Resultado |
|---|---|
| `cargo fmt --all --check` | limpio |
| `cargo clippy --all-targets -- -D warnings` | 0 errores, 0 avisos |
| `cargo test` | 891 pasan, 0 fallan (eran 861 en `main`) |
| `cargo build --release` | compila, y enlaza WebKit, como pide el bloque |
| `cargo deny check` | advisories, bans, licenses y sources ok |
| `scripts/lint-findings` | 12 reglas, 829 archivos, sin hallazgos |
| `unsafe` | solo `detached.rs` y `crates/webview/src/configuration.rs` |
| `unwrap`/`expect` en código nuevo de producción | ninguno |
| Tamaños | ningún archivo en stage de `src/` con más de 300 líneas |
| `.githooks/pre-commit` | pasa sobre el stage |

### Desviaciones y riesgos

- **Los esquemas que no son web se rechazan, no se abren con el sistema.** El plan dejaba las dos salidas, y abrir uno con el sistema desde una página es un riesgo (D-77).
- **Los tooltips del área de trabajo ocultan las páginas** mientras están. Puede verse como un parpadeo al pasar el puntero por la barra; la otra salida del plan era colocarlos fuera, y gpui no deja elegir dónde van.
- **El proceso GPU de WebKit sigue vivo** tras cerrar la última página, unos 20 MB. No hay API pública para terminarlo (D-76).
- **El zoom no se guarda,** y `cmd+=` depende de la tecla `=` de cada distribución (D-38).
- **La línea de medio punto:** la página puede montarse medio punto sobre el borde del panel.

### Lo que necesita a Jhon y a la planificadora

- **Decidir D-74, D-75 y D-76.** Están implementadas con la recomendación como valor por defecto.
- **El `.app` de revisión** desde el worktree, y los pasos 1 a 6 del Bloque 3H de `F3-prueba-manual.md`.

## Ronda de correcciones del bloque 3H (seguridad)

*2026-12-03. Tras la auditoría independiente, que comprobó con páginas de sonda dos bloqueantes de seguridad. D-74 y D-77 actualizadas. Sin reglas H nuevas: los hallazgos no llegaron a un commit. Sin commit: todo queda en stage.*

### Correcciones

| # | Qué | Cómo |
|---|---|---|
| 1 | `window.open` sin gesto (bloqueante) | `setJavaScriptCanOpenWindowsAutomatically(false)` en el bloque `unsafe` que ya existía. La app solo abre pestañas desde la página a la vista, como mucho una por segundo |
| 2 | El IPC confiaba en cualquier página (bloqueante) | El clic cuenta solo con la página a la vista, sin nada encima y con el puntero dentro de su último sitio; además, `webview` exige un botón del ratón pulsado (`pressedMouseButtons`). Las teclas reenviadas, solo de la página a la vista con el teclado. `message_of` acepta solo `click` y `key:cmd-1…9` |
| 3 | Descargas | Ya no se abren solas: un aviso con «Abrir en tu navegador» e «Ignorar», solo desde la página a la vista con el teclado, como mucho uno cada 2 s |
| 4 | `about:srcdoc`, `blob:`, `data:` | `may_load`, más amplio que `may_open`, para lo que cargan los marcos; sin aviso. El aviso de lo rechazado solo sale de la página a la vista |
| 5 | Clic en un `iframe` | El script corre en todos los marcos, escucha en `window` con captura y habla con `window.webkit.messageHandlers.ipc` |
| 6 | `cmd+a`, `x`, `z`, `shift+z` | Deshacer, Rehacer, Cortar y Seleccionar todo como `os_action` en Edición, con sus atajos. La terminal y los campos no hacen nada con ellos, como antes |
| 7 | `nettop` y los procesos XPC | La guía mide también los pids de `com.apple.WebKit.*`, con `nettop` y `lsof -i` |
| 8 | Tooltips | `TooltipWatch`, por cuadros: un tooltip cuenta solo mientras su vista vive y se dibujó en el cuadro anterior, así que no puede quedar pegado. Solo se oculta la página con la que se cruza su área, y el teclado no se mueve |
| 9 | Carga pegada | Detener apaga el indicador. **No hecho:** el aviso de una carga que falla, porque `wry` no informa los fallos (D-77) |
| 10 | Foco tras un clic | `window.focus(&self.focus_handle)`: el campo de dirección suelta las teclas |
| 11 | Menores | Todos: ↗ apagado sin `http(s)`; `devbox:3000`, `[::1]:3000` y `LOCALHOST`; el puerto reutiliza su pestaña; 2 s entre intentos de crear una página; `open` de `page.rs`, `render_page_bar` y `handle` por debajo de 50 líneas; los ganchos `LITHEMUX_BROWSER_*` en D-77; sin el `async-channel` duplicado |

### Pruebas nuevas (+19, 910/0)

- `browser/test/page_events_test.rs` (7):
  - una página que no está a la vista no puede quedarse con el teclado;
  - un clic fuera de su área no cuenta;
  - una página sin sitio no recibe clics;
  - solo la página con el teclado reenvía teclas;
  - las pestañas, solo a la vista y no en ráfaga;
  - las descargas, solo de la página en uso;
  - el tooltip oculta solo la página sobre la que cae.
- `state_test` (cambiada): los reintentos esperan 2 s.
- `address_policy_test` (+2): `host:puerto` y lo que puede cargar un marco.
- `place_policy_test` (+3): `contains`, `overlaps` y `tooltip_area`.
- `app_shell/test/tooltip_test.rs` (3): cuenta mientras se dibuja y vive; deja de contar si no se dibuja; no se desbalancea.
- `webview/src/test/message_test.rs` (2): `message_of`.
- `core`:
  - `local_page_test` (1): `open_in_the_browser` rechaza `file:`, esquemas de app y mayúsculas raras. Solo los rechazos, porque una aceptación abriría el navegador;
  - `page_tab_test` (+1): una página en un panel de una división cuya sesión se borra, el análogo de D-67.

**Vistas fallar por mutación** (puestas a propósito y restauradas):
- el clic sin la comprobación del área;
- las teclas sin la del teclado;
- las pestañas y descargas sin límite;
- el tooltip sin la marca de cuadro;
- `message_of` aceptando `cmd-0`.

Fallaron seis pruebas.

**Sin test, por no haber arnés de gpui ni de WebKit:**
- `setJavaScriptCanOpenWindowsAutomatically`;
- `pressedMouseButtons`;
- el script en los `iframe`;
- el aviso de la descarga;
- los `os_action`.

Van en la guía: Bloque 3H, paso 4b nuevo.

### Riesgos

- **Un clic muy rápido** cuyo mensaje llegue después de soltar el botón no se cuenta, y el panel no pasa a ser el enfocado (D-77).
- **El área del tooltip es una estimación** bajo el puntero, de 360 × 64 puntos.
- **`render_card`** (barra lateral) sigue con 51 líneas, como ya estaba en `HEAD`.

### Segunda ronda (reauditoría: APTO)

- **Teclas reenviadas:** `webview` solo las informa con la tecla ⌘ pulsada (`NSEvent::modifierFlags_class`, API segura). La decisión, junto con la del clic, es pura (`message::heard`), y su prueba la vi fallar al quitar la condición.
- **Descarga ofrecida:** la primera se queda hasta abrirla o ignorarla.
- **Guarda de procesos:** dejaba pasar la tecla ⌘ solo si se escribía de otra forma. Ahora acepta la ruta exacta `NSEventModifierFlags::Command`, con un ejemplo bueno y uno malo nuevos (D-77).
- **Pendientes de la prueba manual,** en D-77 y en la guía: el clic en un panel no enfocado seguido de `cmd+w`, el tooltip volteado junto al borde derecho y el ✕ pegado si una carga falla.
- **Checklist,** después del último cambio de código: fmt, clippy 0, test 911/0, deny ok, lint-findings sin hallazgos, release con WebKit, pre-commit ok, `unsafe` sin cambios.

## Encargos 3F-b, 3F-c y 3F-d · Detener el dictado, rueda, ⌫ y cerrar paneles

*2026-12-07, rama `feat/dictado`, sobre a959493. Pedidos de Jhon tras probar el `.app` de «lithemux Dictado».*

### Qué se hizo

| Encargo | Qué | Dónde |
|---|---|---|
| 3F-b | Perder el foco con texto marcado lo confirma; `unmark_text` también | `terminal_view/composition.rs` (`confirm`), `view.rs`, `ime.rs` |
| 3F-b | El sistema suelta su composición (`discardMarkedText`) y para (`stopDictation:`) | `crates/macos-dictation/src/input.rs`, `start.rs` |
| 3F-b | El botón alterna: detiene lo que inició; el clic no le quita el foco a la terminal | `workspace/dictation_policy.rs` (`dictation_step`), `dictation.rs`, `icon_buttons.rs` |
| 3F-b | Estado de dictado por terminal, con fin por silencio (30 s) | `terminal_view/dictation.rs`, `listening.rs` |
| 3F-b | Botón presionado: fondo de acento, ícono `on_accent`, borde de 1 px | `theme/palette.rs` (`Palette::pressed`) |
| 3F-b | Ícono SVG propio, embebido con un `AssetSource` | `crates/app/assets/icons/`, `app_shell/assets.rs`, `run.rs` |
| 3F-c | La rueda nunca es teclas: reporte de ratón, historial o nada | `terminal_view/wheel.rs`, `pointer.rs`, `session.rs` |
| 3F-c | Registro de modos con `LITHEMUX_MODE_LOG=1` | `terminal_view/mode_log.rs`, `emulator.rs` |
| 3F-c | ⌫ con la selección que termina en el cursor la borra con DEL | `terminal_view/erase_selection.rs`, `selection_rows.rs`, `view.rs` |
| 3F-d | Botón «Cerrar panel» con más de un panel; cmd+w cierra un panel vacío | `workspace/close_policy.rs`, `icon_buttons.rs`, `pane_view.rs`, `shortcuts.rs` |
| 3F-d | Al cerrar el panel con foco, el foco va a un vecino | `core/.../workspace/domain/layout.rs` |
| Lint | H-013 (descartar la composición) y H-014 (rueda → teclas) | `findings/` |

Decisiones: D-71 (ampliada con el 3F-b), D-78 y D-79. Criterios nuevos en PLAN §3F. Pasos 10 a 13 en la guía.

### Pruebas

Escritas desde los encargos. Algunas las escribí con la implementación ya hecha. Para comprobar que detectan el fallo, apliqué mutaciones y las vi fallar, y después restauré el código:

| Mutación | Pruebas que fallaron |
|---|---|
| `confirm` descarta lo marcado (el bug original) | 3 de `composition_test`, entre ellas `losing_the_focus_with_dictated_text_marked_keeps_it` |
| El foco vuelve al primer panel (lo de antes) | `closing_the_pane_in_focus_gives_the_focus_to_a_neighbour` |
| El salto de fila no cuenta | 2 de `erase_selection_test` y `jhons_prompt_of_two_rows_is_erased_whole` |

Nuevas: `dictation_policy_test` (6 más), `listening_test` (5), `theme_test` (1), `composition_test` (3 nuevas y 1 reescrita), `wheel_test` (8), `mode_log_test` (3), `erase_selection_test` (10), `selection_rows_test` (4, sobre un emulador real), `close_policy_test` (5), `layout_test` (2) y `assets_test` (3).

El test viejo `an_abandoned_composition_sends_nothing` usaba `unmark`, que ya no existe. Se reemplazó por `a_composition_the_input_method_takes_back_sends_nothing`, que cubre el caso real: el método de entrada deja de marcar.

### Lo que necesita a Jhon y a la planificadora

- **Con la voz**, pasos 10 a 12 de la guía: que el texto aparezca una sola vez al detener, que el micrófono del sistema se cierre con `stopDictation:` y los tiempos del fin por silencio. `discardMarkedText` y `stopDictation:` solo se comprobaron compilando y viendo que AppKit responde al selector.
- **El registro de modos** de Claude Code (paso 11), para saber si recibe la rueda como ratón.
- **Discrepancia del 3F-d:** «Cerrar panel» termina los programas de sus pestañas, como cmd+shift+W hoy. El encargo decía «no mata procesos». Se dejó un solo camino (D-79); cambiarlo es una decisión de la planificadora.

### Ronda de correcciones de la auditoría del 3F-b/c/d

| # | Hallazgo | Corrección |
|---|---|---|
| 1 | Texto repetido después de lo tecleado: `confirm` reemplazaba lo escrito | `confirm` agrega lo marcado a lo ya escrito y recuerda el rango; el mismo texto sobre ese rango no manda nada |
| 2 | ⌫ contaba la sangría si la selección empezaba en el borde de una fila de continuación | La primera fila también salta la sangría |
| 3a | Detener confirmaba antes de que el sistema diera el texto | Orden: `stopDictation:`, `discardMarkedText` y, 150 ms después, confirmar lo que siga marcado |
| 3b | El texto final podía caer en el panel nuevo | Eco: lo confirmado al perder el foco no se escribe de nuevo en 1 s o menos (`echo_guard.rs`) |
| 4 | Una tecla muerta o un IME presionaban el botón | En curso es solo el dictado que la app pidió |
| 5 | `reset()` dejaba al sistema con su composición | `reset_the_composition`: avisa y suelta la composición en diferido |
| 6 | Dictado con la tecla de macOS al cambiar de panel | Documentado como límite en D-71 |
| 7 | La rueda podía reportar celdas fuera de la grilla | `cell_of` la limita a la última columna y fila |
| 8 | Una fila partida por la terminal perdía su espacio final | Se cuenta completa; el test usa una fila llena |
| 9 | Con el cursor oculto, ⌫ contaba desde un lugar sin sentido | No aplica el borrado; el registro de modos dice si el cursor se oculta |
| 10 | Un doble clic podía arrancar un dictado después de detenerlo | Token por inicio; el inicio diferido comprueba que siga vigente |
| 11 | `layout_test.rs` con 407 líneas | Partido en `layout_test.rs`, `layout_close_test.rs` y `layout_support.rs` |
| — | `cargo deny`: RUSTSEC-2026-0649 y -0650 de `serde_json` | En `ignore` con razón y «review by 2027-03-07» (D-80): todo el JSON que se parsea es local |

**Pruebas que vi fallar antes de corregir:**
- `composition_test`, las 4 del hallazgo 1;
- `erase_selection_test`, las 3 de los hallazgos 2 y 8;
- `with_the_cursor_hidden_the_selection_is_not_erased` (9);
- `hiding_the_cursor_is_named`, del registro;
- `a_pointer_past_the_right_or_the_bottom_names_the_last_cell` (7);
- `text_being_composed_alone_is_not_a_dictation_in_progress` (4);
- `a_stop_before_the_start_runs_cancels_it` (10), que primero no compilaba.

**Escritas junto con el código:**
- `echo_guard_test` (3b): el módulo es nuevo;
- `the_blanks_that_open_a_wrapped_row_are_characters`: pasó de entrada, y queda como guarda.

Los cambios de orden del 3a y del reset (5) son llamadas a AppKit sin test automático: los comprueba Jhon con la voz.

## Unión de `feat/dictado` en `main`

*2026-12-07. `main` en 17ee0e0, que ya tiene el navegador del 3H; `feat/dictado` en cb02932. Pedido de Jhon: una sola app con todo.*

### Conflictos de texto resueltos

| Archivo | Cómo |
|---|---|
| `Cargo.toml` | Miembros y dependencias de los dos lados (`webview` y `macos-dictation`). Un solo `objc2-app-kit` con `NSEvent`, `NSApplication` y `NSResponder` |
| `Cargo.lock` | El de `main`; cargo sumó solo el crate `lithemux-macos-dictation` |
| `crates/app/Cargo.toml` | `lithemux-webview` y `lithemux-macos-dictation`, sin la característica del spike |
| `app_shell/menus.rs` | Menú Edición con las entradas del navegador y, tras un separador, «Dictar» (`edit_items`) |
| `edit_actions.rs` | Los seis atajos de `main` en `bindings()`, que el test de atajos del dictado recorre |
| `workspace/shortcuts.rs` | cmd+w pasa por `close_tab_step`, que ahora usa `active_tab` |
| `core/tests/single_source_guards.rs` | La excepción de lints vale para `webview` y `macos-dictation` |
| `findings/H-002/exclude` | `detached.rs`, `webview/src/configuration.rs` y `macos-dictation/src/start.rs`; nada más |
| `docs/decisiones.md`, `F3-reporte.md`, `locales/*.toml` | Los dos lados; D-71 a D-80 en orden y sin repetidos |

### Decisiones de significado

- **Dictar con una página al frente** da `DictationTarget::PageOnShow`, con su aviso. No se escribe en la página ni en la terminal de detrás. Se quitó la rama del spike (`browsers.choose`). Test nuevo: `a_page_on_show_is_not_dictated_into`, que vi fallar antes de agregar el destino.
- **Darle el teclado a una página termina el dictado de las terminales** como una pérdida de foco (`let_the_terminals_go`). Por el teclado (`focus_what_is_shown`), la página toma el teclado solo después de que el sistema soltó el dictado (corregido en la auditoría de la unión). En `page_clicked`, WebKit ya lo tomó: queda como límite.
- **3F-d con páginas:** cmd+w cierra la pestaña al frente, sea de sesión o de página, y un panel con solo páginas no está vacío. Cerrar un panel cierra sus páginas con el `close_pane` de `main`, y el foco al vecino sigue.
- **La barra:** + micrófono ◫ ⊟ ◎ | cerrar panel, con `flex_none`. Los botones con ícono usan `tooltip::over_pages`.
- **Rueda y ⌫:** viven en `TerminalView`, así que una página no los recibe. Las acciones de edición de la página no pasan por el borrado de selección, que solo mira ⌫ sin modificadores.
- **`view.rs` del área de trabajo** pasaba de 300 líneas con la unión; `Shown` salió a `workspace/shown.rs`.

### Pendiente para Jhon

- El paso 14 de la guía: dictado y páginas, cmd+w y cierre con páginas, tooltips y menú Edición.

### Correcciones de la auditoría de la unión (3383c27)

| # | Hallazgo | Corrección |
|---|---|---|
| 1 | El teclado pasaba a la página antes de que el sistema soltara el dictado | `give_a_page_the_keyboard`: retiene el teclado de la página, manda `discardMarkedText` y `stopDictation:` en una tarea y después lo libera. Lo usan todos los caminos de teclado, que pasan por `focus_what_is_shown`. El clic en una página queda como límite (D-71) |
| 2 | Un segundo blur, sin nada que confirmar, borraba el guardián de eco | `confirmed_on_blur("")` no toca el registro anterior |
| 3 | Faltaba el test de cmd+w con páginas | `cmd_w_with_a_page_on_show_closes_the_page` y `a_pane_with_only_pages_is_not_empty` |
| 4 | Documentos | Ruta de H-002 en `hallazgos.md`, «En el navegador (3H)» en D-80 y el comentario de `scripts/bundle.sh` |

**Pruebas que vi fallar antes de corregir:**
- `a_held_keyboard_reaches_the_page_only_when_released` y `a_keyboard_that_left_while_held_goes_to_no_page` (1): no compilaban;
- `a_blur_with_nothing_to_confirm_keeps_the_last_one` (2);
- las dos del 3, revirtiendo `close_tab_step` a `active_session()` y restaurándolo después.

La tarea que encadena la parada del sistema y la entrega del teclado son llamadas a AppKit. Se prueba su estado (`Browsers` con una página falsa), no el orden real en AppKit: eso queda para el paso 14 de la guía.

## Bloque 3I · Mover sesiones y la carpeta de cada conversación

Rama `feat/mover-sesiones` desde `main` 288b96b (tag v0.1.0), en el worktree `~/Personal/lithemux-mover`. Todo queda en stage, sin commit. PLAN §3I; decisiones D-81 y D-82; regla H-015.

### Qué se hizo

- **Mover** (`session::move_session`), en una transacción `IMMEDIATE`. Tres caminos:
  - arrastrar la tarjeta al encabezado, a una tarjeta o a «Sin sesiones» de otra categoría, con el destino resaltado solo si es válido (`sidebar/drop_policy.rs`);
  - el menú «Mover a categoría ›» (`move_menu`);
  - `lithemux mv <cat>/<sesión> <cat>`.
- **Se conservan** el id, la conversación, el título, el rol, el modelo, `keep_alive`, la fijación, la preview, los no leídos y el aviso.
  - El `cwd` efectivo se congela con la raíz de origen cuando la sesión tiene conversación y no tenía carpeta propia.
  - Un slug o un nombre de mensajería ocupado lleva sufijo, y la coordinadora llega como miembro.
  - La barra avisa del nombre nuevo, de la categoría que queda sin coordinadora y de que, en una sesión activa, el cambio se aplica al reanudar (`sidebar/move_notice.rs`).
- **La carpeta de las conversaciones** (D-82):
  - `TranscriptLocator` ahora dice si una conversación está guardada para una carpeta (`exists_for`) y si una carpeta es de Claude Code (`is_claude_folder`);
  - el importador guarda siempre `cwd`, con candidatos y aviso;
  - ninguna raíz propuesta ni creada cae dentro de la carpeta de Claude Code (`locate_root`);
  - `lithemux doctor [--fix]` y `lithemux set --cwd` comprueban el transcript.
- **Textos** en inglés y español para el menú, los avisos, el error de la raíz y el resultado de la importación.

### Pruebas

Todas escritas desde la especificación. La ejecutora vio fallar cada prueba, o, cuando la escribió junto con el código, rompió el código a propósito para ver que fallara y lo restauró.
- **Caso de uso con puertos en memoria** (`move_session_use_cases.rs`, 13). Contra el caso de uso vacío vieron fallar 10. Las otras 3 describen lo que un caso de uso que no hace nada ya cumple: misma categoría, carpeta propia que se conserva y terminal que sigue a su categoría.
- **SQLite real** (`move_session_test.rs`, 4): el movimiento guardado, el rollback de la transacción, `one_coordinator_per_category` y `UNIQUE(category_id, slug)`. Para ver que el rollback se prueba de verdad, una transacción que confirma aunque el trabajo falle lo rompe.
- **`TranscriptLocator`** (3 nuevas). Se rompió la codificación para cambiar solo `/`, y la comprobación de carpeta para aceptar solo la carpeta exacta: fallaron 2.
- **Política de propuestas del importador** (2 nuevas): fallaron las 2 antes del arreglo.
- **`import_folder_test.rs`** (2): fallaron las 2 con el aviso todavía vacío.
  - Una prueba vieja (`applying_makes_hibernated_sessions…`) esperaba `cwd` vacío para la sesión en la raíz. Se actualizó a la regla nueva.
- **CLI de punta a punta** (`move_and_folders_test.rs`, 7). Se quitaron a la vez la comprobación de la raíz, la del transcript en `set --cwd` y la detección de `doctor`: fallaron las 3 pruebas que las cubren.
- **Barra lateral** (`sidebar/test/move_test.rs`, 8): contra stubs fallaron 7. La que pasó espera «nada», que es lo que devuelve el stub.

### Lo que no se hizo o queda abierto

- **La paleta cmd+p** era opcional y no tiene la entrada de mover.
- **Una sesión movida que hace `/clear` o `/compact` sin reanudarse** recibe el contexto nuevo con su `-n` viejo (D-81). Corregirlo exige una migración.
- **La codificación de la carpeta del proyecto** es observada, no documentada (D-82). Además, no se comprobó con el `claude` real si `--resume` encuentra una conversación desde otra carpeta: el PLAN y la planificadora dicen cosas distintas, y el arreglo vale en los dos casos.
- **Las pruebas de arrastre, menú y voz** son de Jhon y de la planificadora (Bloque 3I de la guía).

### Ronda de correcciones de la auditoría del 3I

En cada punto la ejecutora escribió primero la prueba desde el escenario y la vio fallar.
1. **La importación nunca usa la carpeta de Claude Code.**
   - `check_destination` en `core` la rechaza en `apply_import`, en `--into` y en la propuesta (`claude_rooted`, `folder_is_claude`), y la ventana no la ofrece.
   - Fallaron 3 pruebas de `import_claude_folder_test.rs` (propuesta, categoría existente y raíz nueva), 1 de la ventana y 1 de la CLI (`--into memory`, con y sin `--apply`).
2. **El aviso del sufijo dice la causa** (`RenameCause`), con dos textos.
   - Fallaron la prueba del caso de uso con el nombre de mensajería y la de la barra.
3. **`set` valida todo antes de escribir y escribe en una transacción.**
   - Falló `a_refused_folder_leaves_the_other_changes_unwritten`: el rol quedaba escrito.
4. **El aviso de la tarjeta es una clave traducida**, y `set_cwd` lo limpia.
   - `doctor` reporta también las hibernadas cuya conversación no está en ninguna carpeta.
   - Fallaron 3 pruebas: la traducción, la limpieza con `set --cwd` y `doctor --fix`, y el reporte de `doctor`.
5. **Las rutas se canonicalizan antes de codificar la carpeta del proyecto,** en el localizador, así que valen para el importador, `doctor` y `set --cwd`.
   - Falló la prueba del symlink.
   - La prueba de `doctor --fix` guardaba el transcript bajo `/var/…` y no bajo la ruta real `/private/var/…`. Se corrigió la preparación, porque Claude Code lo guarda bajo la ruta real.
   - Los caracteres fuera del BMP quedan como límite en D-82.
6. **Terminales:**
   - sin el aviso de «al reanudar» (falló su prueba);
   - el PLAN dice «la carpeta de una sesión con conversación nunca cambia».
   - Las pruebas de normalización cubren barra final, `..`, mayúsculas y symlink. Con `is_claude_folder` falló una (`<config>/../work` contaba como dentro). Con `locate_root` ya pasaban, porque `FsDirectories` canonicaliza.
7. **`a_version_that_is_not_a_number…`** ya no depende de 200 ms.
   - La espera del reintento se puede fijar (`retrying_after`) y la prueba la pone en 5 s, con un límite de 2 s.
   - Reintentando también los errores de formato, la prueba falla (5,01 s).
- **Las dos pruebas de tiempo de `doctor`** que fallaron una vez con la suite entera pasaron solas tres veces. La del perfil colgado ronda los 4,6 s contra un límite de 5 s: está al borde con carga.
- **Regla de hallazgos:** ninguna nueva. Lo del punto 1 es un camino que no llamaba a una comprobación, sin un patrón de texto propio. Lo cubren `check_destination` dentro de `apply_import` y las pruebas.

