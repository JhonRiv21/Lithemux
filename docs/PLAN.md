# lithemux · Plan por fases

Gestor de sesiones de terminal y Claude Code, ligero, sin telemetría, con categorías jerárquicas (una sesión coordinadora y las demás sesiones).

> **Terminología (22-nov-2026):** lo que antes se llamaba «madre» es la **sesión coordinadora** (`coordinator` en el código y en la BD) y las «hijas» son las **sesiones** de la categoría (`member`). Los reportes y las decisiones anteriores conservan el término viejo.
Primero macOS; Windows después. Open source (MIT), repo público. No se distribuye firmado.

> **Protocolo de trabajo (obligatorio)**
> - Se ejecuta una fase a la vez. **Al cerrar cada fase te detienes**: corres el checklist de cierre, escribes `docs/fases/F<N>-reporte.md`, dejas todo en stage (`git add`), reportas y esperas. No empiezas la siguiente fase sin orden expresa.
> - **Nunca `git commit` ni `git push`.** Jhon los hace.
> - Código, identificadores, comentarios y README en **inglés**. Los documentos de `docs/` van en español.
> - Si una decisión del plan resulta inviable, **no improvises otra**: documenta el problema con evidencia en `docs/decisiones.md` y repórtalo.

---

## 0. Por qué existe y principios

cmux (la herramienta actual) traba el Mac cada ~15 días. Medido el 21-nov-2026:

- La app ocupaba 910 MB, de ellos 449 MB en superficies de GPU.
- Las 23 sesiones de `claude` estaban siempre vivas (~3,9 GB).
- El swap estaba casi lleno.
- Trae PostHog y Sentry.
- Ejecuta un binario de 55 MB en cada hook.

Tampoco organiza las sesiones por app ni les da contexto entre sí.

Principios no negociables:

1. **Ligero.** La interfaz solo pinta lo visible. Los procesos `claude` que no se usan se hibernan. Los hooks son un binario mínimo que nunca bloquea.
2. **Cero telemetría.** La app no hace ninguna llamada de red. Ni analítica, ni reporte de errores, ni comprobación de actualizaciones. CI falla si entra una dependencia de ese tipo.
3. **Confiable.** El estado vive en SQLite (WAL). La persistencia de las conversaciones la da `claude --resume`, no mantener procesos vivos. Un reinicio del Mac, un cierre de la app y una hibernación se tratan igual.
4. **No envolver a Claude Code.** Se lanza el `claude` del usuario, resuelto desde su PATH en cada arranque, para recibir sus actualizaciones automáticas. Solo se usan interfaces documentadas: flags de la CLI, hooks y `claude agents --json`. **Nunca** se leen archivos internos de `~/.claude/` (`sessions/*.json`, `jobs/`, el formato de los `.jsonl`). La única excepción es comprobar si existe el transcript, cuya ruta sí está documentada (ver 1.3).
5. **Licencias.** No copiar código de cmux (GPL-3.0) ni del `terminal_view` de Zed (GPL). gpui y alacritty_terminal son Apache-2.0 y se pueden usar como dependencias.

## Hechos verificados de Claude Code (v2.1.330)

Son la base del diseño. Fuente: code.claude.com/docs (cli-reference, sessions, hooks, cross-session-messaging, agent-view).

- `-n/--name <nombre>` fija el nombre visible **y la dirección** de la sesión en `ListAgents`/`SendMessage`. Además, `claude --resume <nombre>` reanuda por nombre.
- `--session-id <uuid>` crea la conversación con ese ID. `--resume <uuid>` la reanuda.
- El transcript vive en `~/.claude/projects/<cwd codificado>/<uuid>.jsonl`. `--resume <uuid>` lo encuentra aunque cambie el cwd, siempre que haya un único transcript con ese ID.
- `--settings <json>` se fusiona con el settings.json del usuario. **No se restaura al reanudar**: hay que volver a pasarlo en cada lanzamiento, y lo mismo con `--add-dir`.
- El hook `SessionStart` se dispara con `source` = `startup`, `resume`, `clear`, `compact` o `fork`. Su salida `hookSpecificOutput.additionalContext` llega a Claude como recordatorio del sistema (si pasa de 10.000 caracteres, se trunca a un archivo). Debe redactarse **en forma factual**: el texto que parece una orden del sistema puede activar las defensas contra inyección.
- Si dos procesos reanudan la misma sesión a la vez, se pierden mensajes. Hace falta un candado por sesión.
- Las actualizaciones se aplican en el siguiente arranque del binario. Un proceso abierto sigue con su versión.
- No usar `CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC`: apaga también la actualización automática.

---

## Fase 0 — Núcleo: categorías, contexto y lanzador (sin interfaz)

**Objetivo:** que la jerarquía coordinadora/sesiones y la reanudación funcionen desde ya en cualquier terminal, incluida cmux. La app de la Fase 2 reutilizará este núcleo tal cual.

### 0.1 Andamiaje

- `git init -b main` en `~/Personal/lithemux`.
- Workspace de Cargo con tres crates:
  - `crates/core` (lib): modelo, almacenamiento, contexto y lanzador;
  - `crates/cli` (bin `lithemux`);
  - `crates/hook` (bin `lithemux-hook`).
- Rust estable con edición 2024 y `rust-toolchain.toml` fijado.
- `LICENSE` MIT, `README.md` en inglés con una sección en español al final, y `.gitignore`.
- CI en GitHub Actions sobre `macos-latest`: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` y `cargo build --release`.
- `cargo-deny` con una lista de crates prohibidos: `sentry*`, `posthog*`, `opentelemetry*`, `segment*`, `rudderstack*`, `mixpanel*`, `amplitude*`, `bugsnag*`, `datadog*`. Además, los clientes HTTP (`reqwest`, `hyper`, `ureq`, `isahc`, `surf`) quedan prohibidos en `core`, `cli` y `hook`. Si hiciera falta red algún día, se decide aparte.
- `docs/fases/` (un reporte por fase) y `docs/decisiones.md`.
- Andamiaje de pruebas según la sección «Pruebas» de `CLAUDE.md`: carpetas `test/` por capa, `tests/support`, `tests/fakes/fake-claude`, `tests/arch-fixtures`, test de fronteras, guardas de fuente única, lint de hallazgos vacío y `.githooks/pre-commit`.

### 0.2 Modelo y almacenamiento

Base de datos en `~/Library/Application Support/lithemux/lithemux.db`, usando el crate `directories`. La variable `LITHEMUX_HOME` la sobrescribe, para tests. `rusqlite` con `bundled`, WAL y `busy_timeout` de 250 ms. Migraciones por `PRAGMA user_version`.

```
categories(
  id TEXT PK,                 -- uuid v4
  slug TEXT UNIQUE NOT NULL,  -- [a-z0-9-], ej. "selektal"
  name TEXT NOT NULL,         -- "Selektal"
  root_dir TEXT NOT NULL,     -- cwd por defecto de sus sesiones
  color TEXT, sort INTEGER, created_at INTEGER)

sessions(
  id TEXT PK,                 -- uuid v4 interno de lithemux
  category_id TEXT NOT NULL REFERENCES categories ON DELETE CASCADE,
  slug TEXT NOT NULL,         -- "planificadora"
  role TEXT NOT NULL,         -- descripción libre del rol: "Planifica, revisa y redacta prompts"
  kind TEXT NOT NULL CHECK(kind IN ('coordinator','member')),
  profile TEXT NOT NULL CHECK(profile IN ('claude','shell')),
  cwd TEXT,                   -- NULL = root_dir de la categoría
  claude_session_id TEXT,     -- uuid que se pasa a --session-id/--resume; solo profile=claude
  model TEXT,                 -- NULL = el default del usuario
  keep_alive INTEGER NOT NULL DEFAULT 0,
  state TEXT NOT NULL DEFAULT 'new', -- new|working|idle|waiting|hibernated|ended
  claude_version TEXT,        -- versión con la que arrancó por última vez
  last_activity_at INTEGER, created_at INTEGER, sort INTEGER,
  UNIQUE(category_id, slug))

CREATE UNIQUE INDEX one_coordinator_per_category ON sessions(category_id) WHERE kind='coordinator';

settings(key TEXT PK, value TEXT)   -- language, hibernate_after_hours, etc.
```

- **Nombre de mensajería** = `<category.slug>-<session.slug>`, por ejemplo `selektal-planificadora`. Se calcula, no se guarda, y debe ser único en todo el sistema. Validarlo al crear.
- Una categoría puede no tener coordinadora. En ese caso todas sus sesiones son hermanas.

### 0.3 Lanzador (`core::launch`)

Construye el comando (`plan_launch`), **no lo ejecuta**. Quien lo ejecuta es `open_session`, a través del puerto `SessionRunner`: la CLI lo corre como hijo en la terminal actual y la app lo usará en un PTY.

- **Resolver `claude`** en cada lanzamiento, sin cachearlo nunca. Orden (decisión D-05):
  1. el ajuste `claude_path`, si está definido y es ejecutable;
  2. `$SHELL -lic 'command -v claude'`, con stdin en `/dev/null` y timeout de 3 s; se toma la última línea que sea una ruta absoluta y ejecutable;
  3. si falla o se pasa del tiempo, `$SHELL -lc` como respaldo, con advertencia en `hook.log` y en la salida de `open`.

  En los pasos 2 y 3 se descarta cualquier candidato bajo `$TMPDIR`, `/tmp`, `/private/tmp`, `/var/folders`, `/private/var/folders` o cuya ruta contenga `shims`: son envoltorios que otra herramienta inyectó en el PATH.
- **¿Nueva o reanudar?** Si existe algún archivo `~/.claude/projects/*/<claude_session_id>.jsonl`, se usa `--resume <id>`. Si no, `--session-id <id>`.
- **Argumentos siempre presentes:** `-n <nombre-mensajería>`, `--settings <json-hooks>`, y `--model <m>` si está definido.
- **JSON de hooks** con rutas absolutas a `lithemux-hook`, ubicado junto al binario actual (`std::env::current_exe()`). Solo cinco eventos; nada de `PreToolUse`, que es demasiado frecuente:
  ```json
  {"hooks":{
    "SessionStart":[{"hooks":[{"type":"command","command":"<abs>/lithemux-hook session-start","timeout":5}]}],
    "UserPromptSubmit":[{"hooks":[{"type":"command","command":"<abs>/lithemux-hook prompt-submit","timeout":2}]}],
    "Stop":[{"hooks":[{"type":"command","command":"<abs>/lithemux-hook stop","timeout":2}]}],
    "Notification":[{"hooks":[{"type":"command","command":"<abs>/lithemux-hook notification","timeout":2}]}],
    "SessionEnd":[{"hooks":[{"type":"command","command":"<abs>/lithemux-hook session-end","timeout":2}]}]}}
  ```
- **Entorno del hijo:** `LITHEMUX_SESSION_ID=<id interno>` y `LITHEMUX_HOME` si está definido.
- **Candado:** `flock` sobre `<home>/locks/<session_id>.lock`. Si está tomado, el comando falla con «la sesión ya está abierta (pid N)». Así se evita reanudar dos veces la misma conversación.
- **Spawn + wait, no `exec`** (decisión D-03):
  - `open` toma el candado con un descriptor `CLOEXEC`, lanza `claude` como hijo que hereda el TTY, espera y sale con el código de salida del hijo (128 + señal si lo mató una señal);
  - mientras espera ignora SIGINT y SIGQUIT (los recibe el hijo, que comparte el grupo de foreground) y reenvía SIGHUP y SIGTERM al hijo;
  - escribe el pid del hijo dentro del archivo de candado, para `doctor`, `status` y el mensaje de error;
  - el candado nunca se hereda: un descriptor heredado por `claude` llegaría a los procesos que este deje vivos y la sesión quedaría inabrible.

  En la Fase 2 el candado lo retendrá la propia app, que es dueña del PTY.
- **Versión de Claude** (decisión D-02): antes de lanzar, `open` ejecuta `<claude> --version` con timeout de 2 s y guarda el resultado en `claude_version`. Si falla o se pasa del tiempo, conserva el valor anterior y no bloquea la apertura.
- **Perfil `shell`:** `$SHELL -l` en el cwd, sin hooks ni contexto.

### 0.4 Binario de hook (`lithemux-hook`)

Reglas duras:
- **Siempre `exit 0`** y nunca escribir a stderr: un hook roto no debe estorbar a Claude.
- Termina en menos de 50 ms típicos.
- Los errores van a `<home>/logs/hook.log`, rotado a 1 MB.
- Sin `LITHEMUX_SESSION_ID`, no hace nada y sale con 0. Así es inofensivo fuera de lithemux.

| Evento | Acción |
|---|---|
| `session-start` | Actualiza `state=idle`, `last_activity_at` y `claude_version`. Si el JSON de stdin trae la versión, la usa; si no, la deja tal cual. Imprime el JSON con `additionalContext`, según 0.5. |
| `prompt-submit` | `state=working` y `last_activity_at`. |
| `stop` | `state=idle` y `last_activity_at`. |
| `notification` | Si es una solicitud de permiso o espera de input (mirar `notification_type`/matcher en el JSON de stdin, según la doc de hooks), `state=waiting`. |
| `session-end` | `state=ended`. Si la app la hibernó a propósito, la app ya habrá escrito `hibernated` y el hook no lo pisa. |

Además, después de escribir en la BD, intenta una conexión no bloqueante al socket `<home>/app.sock` y le manda una línea JSON `{"session_id":..,"event":..}`. Si no hay app escuchando, ignora el error. Esto se usará en la Fase 2.

### 0.5 Contexto inyectado (`core::context`)

Texto **factual**, corto (menos de 2.000 caracteres), en el idioma del ajuste `context_language` (por defecto el de la interfaz, y por defecto inglés). Se renderiza desde la BD en cada `SessionStart`, así que siempre refleja el estado actual. Las plantillas viven en `core` y se prueban con snapshots.

Contenido según el caso:

- **Coordinadora:**
  - categoría y carpeta raíz;
  - su nombre de mensajería y su rol;
  - lista de las demás sesiones: nombre de mensajería, rol, estado y última actividad en tiempo relativo;
  - que ella coordina la categoría y es la única que escribe el tablero;
  - ruta del tablero;
  - que la lista es una foto del arranque y `lithemux status <categoria>` da el estado vivo.
- **Sesión de la categoría:**
  - categoría;
  - su nombre y su rol;
  - su coordinadora (nombre de mensajería y rol);
  - sus hermanas;
  - que reporta a la coordinadora al terminar o al bloquearse, y que lo que esté fuera de su rol pasa por la coordinadora;
  - ruta del tablero, de solo lectura salvo que la coordinadora indique otra cosa;
  - `lithemux status`.
- **Sin coordinadora:** las sesiones se presentan como hermanas que coordinan directamente entre sí.

El **tablero** es `<home>/categories/<slug>/board.md`. Se crea vacío, con un encabezado, al crear la categoría. No vive en el repo de la app de usuario.

Ejemplo en español (como referencia de tono, no literal):

```
lithemux: esta sesión pertenece a la categoría «Selektal» (carpeta /Users/x/Linktic/RecruitLine).
Nombre de esta sesión: selektal-ejecutora. Rol: implementa las fases que define la planificadora.
Coordinadora de la categoría: selektal-planificadora (rol: planifica, revisa y redacta prompts).
Hermanas: selektal-documental (rol: requerimientos; estado: hibernada, última actividad hace 3 días).
Las sesiones se comunican con SendMessage usando esos nombres. Al terminar una tarea o al bloquearse, esta sesión reporta a la coordinadora.
Tablero de la categoría (lo mantiene la coordinadora): /Users/x/Library/Application Support/lithemux/categories/selektal/board.md
Esta lista es del momento del arranque; `lithemux status selektal` muestra el estado actual.
```

### 0.6 CLI (`lithemux`)

Con `clap`. Salida legible por defecto y `--json` donde aplique.

```
lithemux cat add <slug> --name <Nombre> --root <dir> [--color]
lithemux cat list | cat rm <slug> [--yes]
lithemux new <cat>/<slug> --role "<texto>" [--coordinator] [--profile claude|shell] [--cwd <dir>] [--model <m>]
lithemux open <cat>/<slug>            # corre la sesión en la terminal actual y sale con su código de salida
lithemux status [<cat>] [--json]      # árbol coordinadora → sesiones con estado y última actividad
lithemux context <cat>/<slug>         # imprime el contexto que recibiría (depuración)
lithemux set <cat>/<slug> --role|--coordinator|--keep-alive|--model ...
lithemux rm <cat>/<slug> [--yes]      # no borra el transcript de Claude
lithemux config get|set|unset <clave> # claves: claude_path (ruta absoluta), context_language (es|en)
lithemux doctor                       # claude elegido y todos los instalados, BD, permisos, sesiones abiertas, prueba en seco del hook
```

- `set` acepta `--coordinator [true|false]`, `--keep-alive [true|false]`, `--model <m>` y `--default-model` (vuelve al modelo por defecto del usuario).
- `cat rm` conserva el `board.md` e imprime su ruta.
- `config` rechaza cualquier otra clave con la lista de las válidas.
- `doctor` lista **todos** los `claude` del PATH (`which -a claude` dentro de `-lic`) con su versión, marca el que se usaría y advierte si hay más de una instalación con versiones distintas.
- `status` muestra además si la sesión está abierta y el pid que la retiene.

`lithemux open` es lo que permite usarlo **hoy dentro de cmux**: una pestaña por sesión, `lithemux open selektal/ejecutora`.

### 0.7 Pruebas

Forma y capas de las pruebas: sección «Pruebas» de `CLAUDE.md`. Regla del equipo: **los tests se escriben desde esta especificación, no desde la implementación.** Escríbelos antes o en paralelo, mirando este documento.

Prueba solo lógica pura que puede fallar:
- unicidad de la coordinadora;
- validación de slugs y de nombres de mensajería;
- elección `--session-id` vs `--resume` según exista o no el transcript (con un `HOME` temporal);
- construcción exacta de los argumentos;
- render del contexto para coordinadora, sesión y sin coordinadora (snapshots con `insta`);
- el hook sin `LITHEMUX_SESSION_ID` sale con 0 sin salida;
- el hook con la BD bloqueada sale con 0.

### Cierre de la Fase 0 · criterios de aceptación

1. CI en verde en local: fmt, clippy `-D warnings`, test, build `--release`, `cargo deny check`.
2. **Prueba manual en cmux,** documentada en el reporte con capturas de texto:
   - crear la categoría `demo` con `planificadora` (coordinadora), `ejecutora` y `documental`, y abrir las tres con `lithemux open`;
   - en la ejecutora, `/list-agents` muestra `demo-planificadora` y `demo-documental` con esos nombres;
   - preguntar a la ejecutora «¿quién es tu coordinadora y quiénes tus hermanas?»: responde correctamente sin que se lo hayas dicho;
   - cerrar las tres (`/exit`) y volver a abrirlas con `lithemux open`: reanudan la misma conversación (recuerdan algo dicho antes) y conservan el nombre;
   - abrir dos veces la misma sesión: la segunda falla por el candado.
3. Medir y anotar el tiempo del hook (`hyperfine` sobre `lithemux-hook stop` con BD real). Objetivo: p95 por debajo de 20 ms.
4. **Detente y reporta.**

---

## Fase 1 — Spike de interfaz nativa (máximo 3 días)

**Objetivo:** decidir con evidencia si la interfaz nativa en Rust con **gpui** + **alacritty_terminal** es viable. Es un go/no-go: el código del spike puede tirarse, salvo el `TerminalView` si sale bien.

### 1.1 Base

- Crate `crates/app`.
- gpui como dependencia git **fijada a un `rev` concreto** del repo de Zed. El crate de crates.io está desactualizado. Anota en `docs/decisiones.md` el `rev` y el motivo.
- `alacritty_terminal` desde crates.io (última estable) y `portable-pty` para el proceso.
- Escribir un `TerminalView` propio sobre la grilla de `alacritty_terminal`: celdas, colores, cursor, selección y scroll. Se puede leer el código de Zed o de `gpui-terminal` para orientarse, **sin copiar** el de Zed (GPL). Revisa la licencia de cualquier otro crate antes de reutilizarlo.

### 1.2 Pruebas del spike

Cada una se marca PASA / FALLA, con nota:

1. Abrir zsh y `claude` dentro: el TUI de Claude se ve completo, con colores truecolor, sin parpadeo ni basura al redibujar.
2. **Teclado en español:** teclas muertas (`´` + `a` = `á`), `ñ`, `¿`, `¡`, y composición de IME (mantener presionada una vocal y elegir el acento).
3. `shift+enter` inserta una línea nueva en el prompt de Claude.
4. Copiar y pegar con cmd+c/v; pegado entre corchetes (bracketed paste) con texto multilínea; selección con el ratón.
5. Redimensionar la ventana: Claude se reacomoda sin romperse.
6. **Dos paneles lado a lado,** cada uno con su PTY, y cambio de foco con el teclado.
7. Rendimiento:
   - `cat` de un archivo de 50 MB no congela la interfaz;
   - CPU en reposo con 2 terminales por debajo de 1 % (sin bucle de repintado);
   - footprint de la app con 2 terminales menor de 150 MB (`footprint <pid>`).

### 1.3 Decisión

Informe en `docs/fases/F1-reporte.md` con la tabla de resultados.

- **GO:** pasan 1–6 y 7 queda en metas o cerca.
- **NO-GO:** falla 1, 2 o 6 y no hay arreglo razonable en el tiempo. El plan B es Tauri 2 + TypeScript sin framework + xterm.js, con el mismo `core`.

**Detente y reporta.** La decisión la toma Jhon con la planificadora.

**Decisión (21-nov-2026): GO.**
- Jhon vio el TUI de Claude completo, con colores y bordes.
- Los acentos y la ñ funcionan en el prompt.
- Los dos paneles funcionan.
- Quedan para la aceptación de la Fase 2: shift+enter, el pegado malicioso, el menú de acentos y el cierre con cmd+q.

---

## Fase 2 — App MVP

Se ejecuta con la tecnología que salga de la Fase 1. Las subfases se describen para gpui.

Por su tamaño, la Fase 2 se ejecuta en **cuatro bloques**, cada uno con su checklist de cierre, su auditoría independiente y su commit:
1. §2.0;
2. §2.1;
3. §2.2 y §2.3;
4. §2.4 a §2.6.

Los criterios de aceptación de la fase se verifican al cerrar el último bloque.

### 2.0 Correcciones de la auditoría de la Fase 0 (antes de cualquier otra cosa)

La auditoría independiente del commit `ac69f71` encontró estos fallos.

- Cada bug se corrige con un test que lo reproduce primero.
- Los bugs 1, 2, 3 y 5 se vuelven reglas `H-00N` cuando sean verificables desde el código, o tests de integración cuando no.
- Esta subfase cierra con su propio checklist y un commit aparte, antes de la §2.1.

**Bugs (los tres primeros los reprodujo la auditoría):**
1. **`resolve_claude` puede colgarse.**
   - Dónde: `platform/process/capture.rs`.
   - Qué pasa: el plazo solo cubre el `try_wait`. Si el `.zshrc` deja un proceso en segundo plano que hereda el stdout, el `read_to_string` se bloquea. La auditoría midió 20 s con un `sleep 10 &`.
   - Arreglo:
     - leer el stdout en un hilo, con plazo;
     - lanzar el shell en su propio grupo de procesos y matar el grupo entero (`killpg`) al vencer;
     - devolver `None`.
   - Test: un fake-shell con `sleep 30 &` hace que `open` y `doctor` terminen en menos de 7 s.
2. **Migraciones con dos procesos a la vez.**
   - Dónde: `platform/store/migrations.rs`.
   - Qué pasa: 8 procesos sobre un home vacío fallaron en 12 de 20 rondas con `table already exists`.
   - Arreglo: `BEGIN IMMEDIATE`, volver a leer `user_version` dentro de la transacción y migrar solo si sigue atrasada.
   - Test: N procesos en paralelo sobre un `LITHEMUX_HOME` vacío; todos terminan con exit 0.
3. **`SessionStart` con `source=compact` pasa la sesión a `idle` en pleno turno,** y también borra `waiting`.
   - Arreglo: con `compact`, no tocar `state`; solo actualizar la actividad y devolver el contexto.
4. **`waiting` no vuelve a `working` tras aprobar el permiso.**
   - Arreglo:
     - agregar el evento `PostToolUse` al hook (sexto binding, timeout 2 s, o con `async` si está documentado en la versión instalada) con una sola transición: `waiting` → `working`, sin tocar ningún otro estado;
     - medir que el p95 del hook siga por debajo de 20 ms;
     - documentarlo como decisión.
5. **Comprobación de tiempo contra uso (TOCTOU) en `open`:** el plan se decide antes de tomar el candado.
   - Arreglo: tomar el candado **antes** de `plan_launch`, de modo que `transcript_exists` se evalúe con el candado puesto.
6. **El candado deja ver un pid viejo:** `acquire` no trunca el archivo.
   - Arreglo:
     - `set_len(0)` al adquirir;
     - que `holder()` no tome el flock para consultar (leer el pid y comprobar que el proceso vive), o en su defecto un reintento corto en `acquire` ante `WouldBlock`.
7. **`LITHEMUX_HOME` relativo:** se reenvía tal cual al hijo.
   - Arreglo: volverlo absoluto al leerlo.
8. **Contexto de SessionStart:**
   - el nombre de la categoría no se aplana: un salto de línea mete líneas arbitrarias;
   - el tope de 2.000 caracteres no se cumple cuando `shown == 0`.
   - Arreglo: aplanar todos los textos del usuario y truncar al final como último recurso.
9. **`open` no comprueba que exista `lithemux-hook`.**
   - Arreglo: si no es ejecutable, que `open` falle con un mensaje claro antes de lanzar.
10. **Conexión al socket bloqueante** en `socket_app_notifier.rs`.
    - Arreglo: socket no bloqueante **antes** de `connect`.
    - Test: un servidor que acepta pero nunca lee no retrasa el hook más allá de su presupuesto.

**Guardas que no disparaban (la auditoría lo comprobó con casos malos):**

11. **`real_programs`.** Un test con `cargo_bin("lithemux")` sin `env_clear` hereda el `SHELL` y el `PATH` reales y pasa la guarda.
    - Arreglo: exigir que toda invocación de los binarios en los tests pase por el `Sandbox` con `env_clear`.
    - Agregar el fixture `bad` correspondiente.
12. **`arch_boundaries`.** `use crate::modules::<otro>::<caso_de_uso>` dentro de un `domain/` pasa, porque la puerta re-exporta casos de uso.
    - Arreglo: en `domain/`, solo se permiten tipos de otros módulos (una lista explícita de lo que cada puerta expone desde su `domain`).
    - Agregar el fixture `bad`.

**Tests que faltan:**

13. Propiedades de D-03:
    - un descendiente vivo de `claude` no retiene el candado (`CLOEXEC`);
    - SIGTERM → 143 y SIGHUP → 129, ambos reenviados al hijo;
    - SIGINT no mata al padre;
    - el tope de 48 caracteres del slug (D-07).
14. El test `open_test.rs`, «The lock dies with the process», celebra que el `claude` huérfano siga vivo sin candado.
    - Arreglo:
      - que el test compruebe lo que de verdad se garantiza;
      - documentar en D-03 el riesgo de doble reanudación si el padre muere por SIGKILL;
      - en la Fase 2 el SessionHost es el dueño del PTY y mata al hijo al cerrar (anotarlo en la §2.1).

**Orden y reglas de `CLAUDE.md`:**

15. `cli/src/commands/doctor.rs` hace E/S propia (prueba de escritura del directorio de datos, spawn del hook en seco), y `commands/category.rs` hace `canonicalize`.
    - Mover esos chequeos a casos de uso de `core`.
16. Separar los tipos de su caso de uso, como ya se hace en `launch_ports.rs` y `hook_ports.rs`: `ContextPorts`, `ClaudeInspection` y `ResolvedClaude`.
17. Unificar el cálculo del tiempo relativo, que hoy está duplicado en `cli/src/output/elapsed.rs` y en `templates/en.rs`, en un solo lugar de `domain`.
18. Partir `handle_hook_event` y `compose`, que están en el límite de las ~50 líneas.

**Hallazgos de la prueba manual de la Fase 1:**

19. **Variables de entorno heredadas de Claude Code.**
    - Qué pasó: la app se lanzó desde una sesión de Claude Code y el `claude` de adentro mostró «Transcript saving is off — inherited CLAUDE_CODE_CHILD_SESSION marker». **La conversación no se guardó.**
    - Arreglo: tanto `core::launch` como el SessionHost deben quitar del entorno del hijo los marcadores de sesión de Claude Code y de cmux. Como mínimo:
      - `CLAUDECODE`;
      - `CLAUDE_CODE_CHILD_SESSION`;
      - `CLAUDE_CODE_ENTRYPOINT`;
      - `CLAUDE_CODE_SSE_PORT`;
      - `CMUX_*`.
    - La lista exacta sale de la documentación y de inspeccionar el entorno real. No se quitan las variables de configuración que el usuario fija a propósito (`CLAUDE_CODE_MAX_OUTPUT_TOKENS`, etc.).
    - Test: el fake-claude, lanzado con esas variables en el entorno del padre, no las recibe.
    - Se vuelve regla `H-00N`: todo lanzamiento de procesos pasa por el filtro de entorno.
20. **La primera tecla muerta no compuso.**
    - Qué pasó: el primer `´` + `a` llegó a Claude como «´a». Después `á`, `é` e `í` salieron bien.
    - Qué hacer: investigar si es la primera composición tras ganar el foco o el primer foco de la ventana, y corregir.

### 2.1 Gestor de sesiones (sin interfaz)

- **`SessionHost`** (`crates/app/src/session_host/`) es dueño de los PTYs.
  - Es un struct de Rust **sin dependencias de gpui**: la vista lo observa por un canal o un callback de «cambió». Así se prueba con fakes en una PTY real, sin ventana.
  - Cada sesión viva tiene su `TerminalSession` (el de la Fase 1), que **sigue parseando la salida aunque no se vea**. Solo se despierta la vista si la sesión está visible.
- **Scrollback:** 5.000 líneas por defecto (medido en la Fase 1), configurable en la §2.6.
- **Solo los paneles visibles se pintan.** Las terminales ocultas no consumen GPU.
- **Lanzamiento desde la app.** Mismas reglas que `core::launch`, pero sin el supervisor de la CLI:
  - `core` expone por separado:
    - tomar el candado;
    - planificar, eligiendo `--resume` o `--session-id` **con el candado ya tomado**;
    - el comando limpio (`CleanCommand`, sin marcadores).
  - La CLI (`open`) y la app usan esas mismas piezas. La CLI las envuelve en su supervisor con spawn+wait; la app, en un PTY.
  - **El candado lo tiene la app mientras viva el hijo,** con el descriptor `CLOEXEC`, y se suelta cuando el hijo sale.
  - Si una sesión ya está abierta en otra terminal (`lithemux open` desde cmux), la app no la lanza: la muestra como «abierta en otra terminal», con el pid del dueño.
- **El SessionHost mata al hijo** al cerrar la sesión o la app: SIGHUP al grupo, una gracia y SIGKILL, como en la Fase 1. Así se cierra el riesgo de doble reanudación que queda en la CLI cuando el padre muere por `SIGKILL` (D-03, §2.0 punto 14).
- **Una sola instancia de la app:** `<home>/app.lock` con flock. Una segunda instancia sale con un mensaje claro; enfocar la primera queda para la Fase 3.
- **Socket `<home>/app.sock`:**
  - Permisos 0600.
  - Al arrancar, si existe y nadie responde, se borra.
  - Un hilo de fondo acepta conexiones y lee mensajes cortos, uno por línea: `{"session_id": …, "event": …}`. El estado **no** viaja en el mensaje: la app vuelve a leer la sesión de la BD, que es la fuente de verdad, y avisa a la vista.
  - Mensajes malformados o de sesiones desconocidas: se ignoran sin caerse.
  - El hook ya se conecta sin bloquear (§2.0 punto 10).
- **Fin del hijo.** Si `claude` sale solo, la sesión queda en `ended`, con su pantalla visible y la opción de reanudar. Reanudar vuelve a pasar por el candado y elige `--resume`.
- **Perfil shell:** misma ruta, sin hooks ni `--resume`; se lanza en el `cwd` de la sesión.
- **Verificación sin interfaz final:** la ventana del spike gana un argumento **temporal**, `lithemux-app --open <cat>/<sesión> [--open <cat>/<sesión>]`, que abre esas sesiones con el SessionHost en los paneles. Sirve para verificar este bloque con capturas, y lo reemplaza la barra lateral en el bloque siguiente.
- **Criterios de cierre del bloque:**
  - **Interoperabilidad con la CLI:**
    - una sesión abierta por la app no se puede abrir con `lithemux open` (`already open`), y viceversa;
    - `lithemux status` ve el estado en vivo de las sesiones de la app.
  - **Ciclo de vida:**
    - cerrar la app mata a sus `claude`, sin huérfanos (`pgrep`);
    - reabrir con `--open` reanuda la misma conversación.
  - **Eventos y estado:**
    - un evento del hook llega a la app y cambia el estado en memoria en menos de 100 ms;
    - con 6 sesiones vivas, 2 visibles: CPU en reposo por debajo de 1 % y footprint registrado.
  - **Tests:** el SessionHost se prueba con fake-claude y fake-shell en PTY real. Ningún test ejecuta el `claude` real (guarda D-13).

### 2.2 Barra lateral

**Arrastrado del bloque 2.1:**
- **La app siempre arranca con el SessionHost.** El modo spike de dos shells sin host desaparece, porque hoy permite varias instancias y se salta `app.lock`. `--open` se retira cuando la barra lateral lo reemplace.
- **Reabrir una sesión justo después de cerrarla,** mientras su programa todavía se está yendo, hoy da `OpenElsewhere` con el pid del propio hijo. Debe mostrarse como «cerrando» y reabrirse sola cuando el candado quede libre.
- **Al relanzar una sesión,** la etiqueta muestra su último estado guardado (por ejemplo `ended`) hasta que llega SessionStart. Mientras está en fase `Opening`, la etiqueta dice «abriendo», no el estado viejo.

La referencia es la barra de cmux, que Jhon usa a diario. La implementación es propia.

- Cada sesión es una **tarjeta** con:
  - el título (nombre de la sesión o título personalizado);
  - una línea de vista previa del último mensaje;
  - el estado en texto («Claude is waiting for your input», «Needs input», idle);
  - un contador de no leídos;
  - el cwd abreviado;
  - los **puertos en escucha** del árbol de procesos de la sesión (p. ej. `:52844`). Se detectan con `libproc`, sin red; al hacer clic se abre `http://localhost:<puerto>` en el navegador por defecto.
- **Vista previa sin leer archivos internos:** solo se usan campos documentados de los hooks:
  - el `message` de Notification;
  - el `prompt` de UserPromptSubmit;
  - el último mensaje de Stop, si la entrada documentada lo trae en la versión instalada.
  Nunca se lee el transcript.
- **Sesiones fijadas** (pin) arriba, fuera de su categoría.
- Las sesiones de shell también tienen tarjeta.
- Categorías colapsables. La **coordinadora es la cabecera** de su categoría y las demás sesiones cuelgan de ella. Una categoría sin coordinadora muestra a sus sesiones al mismo nivel.
- Indicador de estado por sesión: trabajando, idle, esperando permiso (resaltado), hibernada y terminada. También indicador de no leído: hubo actividad mientras no se veía.
- Crear, renombrar, reordenar y borrar categorías y sesiones. Marcar una sesión como coordinadora (respetando una por categoría). Activar `keep_alive`.

### 2.3 Área de trabajo

- **Por defecto, un solo panel.** Los splits se crean cuando el usuario los pide: el layout de dos paneles fijos de la Fase 1 era solo de prueba.
- **Árbol de splits** de hasta 4 paneles, horizontales o verticales, con divisores que se arrastran.
- **Cada panel tiene pestañas** (varias terminales o sesiones por panel) y una barra con botones, como la de cmux:
  - nueva pestaña de terminal;
  - dividir a la derecha;
  - dividir hacia abajo;
  - el botón de navegador está reservado para la §3.7.
- Abrir una sesión desde la barra lateral en el panel activo. Arrastrar una pestaña a otro panel.
- Atajos de teclado para dividir, cambiar de foco, cambiar de pestaña y cerrar.
- La disposición y el contenido de los paneles se guardan en la BD.

### 2.4 Ciclo de vida y hibernación

- **Hibernar:** la sesión no está visible, `keep_alive=0`, `state=idle` (nunca `working` ni `waiting`) y lleva **más de `hibernate_after_hours`** sin actividad. Ese valor es **48 h por defecto**, configurable.
  - *Ajuste del 22-nov-2026, tras la prueba con el `claude` real:* si el usuario rechaza un permiso con Esc, Claude Code no emite ningún evento documentado y la sesión se queda en `waiting` indefinidamente (medido: más de 3 min sin `idle_prompt`). Por eso, una sesión en `waiting` **también** se hiberna cuando lleva más de `hibernate_after_hours` sin ningún evento. `working` nunca se hiberna. La válvula de memoria sigue sin tocar las `waiting`.
  - Acción: escribir `state=hibernated` en la BD, mandar SIGHUP al grupo de procesos y SIGKILL a los 5 s si sigue vivo.
- **Válvula de memoria (activada por defecto, desactivable):** se escucha la presión de memoria de macOS (`DISPATCH_SOURCE_TYPE_MEMORYPRESSURE`). En estado **crítico**, se hiberna la sesión idle no visible más antigua (que no sea `keep_alive`). Como máximo una cada 60 s.
  - *Ajuste del 22-nov-2026:* en macOS el nivel crítico casi nunca llega, porque jetsam actúa antes, y esta Mac pasa el día en «warning». Por eso la válvula también actúa en **warning**, pero solo con sesiones idle no visibles que lleven **al menos 30 min** sin actividad. En crítico, sin ese mínimo. Siempre como máximo una cada 60 s. Se lee el nivel con `sysctl kern.memorystatus_vm_pressure_level` cada 30 s, sin `unsafe` (D-49, aceptada).
- **Despertar:** al enfocar una sesión hibernada se relanza con `core::launch` (que resuelve `--resume`). El usuario solo ve un indicador de «reanudando».
- Si el proceso termina solo, la sesión queda en `ended` con un botón para reanudar.
- **Nada en la app debe hacer perder una conversación:** nunca se borra un transcript y nunca se relanza con `--session-id` si el transcript existe.

### 2.5 Arranque y restauración

Al abrir la app:
- se restauran ventana, barra lateral y paneles;
- todas las sesiones de `claude` aparecen hibernadas;
- **solo las de los paneles visibles se reanudan solas;**
- las de perfil shell se relanzan en su cwd.

### 2.6 Ajustes e idioma

- Ventana de Ajustes y menú nativo de macOS (Archivo, Edición, Visualización, Ventana, Ayuda).
- **Idioma de la interfaz: inglés por defecto, español opcional.** Los textos van en archivos de recursos (`locales/en.toml` y `locales/es.toml`) y nunca en el código. Si falta una clave en español, se usa la inglesa. El cambio aplica sin reiniciar, o como mucho con un reinicio avisado.
- Otros ajustes:
  - `context_language` (por defecto, el de la interfaz);
  - horas para hibernar y la válvula de memoria;
  - scrollback;
  - fuente y tamaño;
  - `claude_path` (opcional);
  - tema claro, oscuro o del sistema.

### Cierre de la Fase 2 · criterios de aceptación

1. Checklist de CI en verde.
2. Prueba con **20 sesiones** en 4 categorías, 2 visibles y el resto hibernadas:
   - footprint de la app por debajo de 200 MB;
   - solo los procesos `claude` visibles están vivos;
   - CPU en reposo por debajo de 1 %.
3. Cerrar la app con `cmd+q` y abrirla: la disposición se restaura, las visibles se reanudan y las demás quedan hibernadas sin perder nada.
4. **Reiniciar el Mac** y repetir el punto 3.
5. Coordinadora y sesiones funcionan en la app igual que en la Fase 0.
6. La interfaz completa funciona en español y en inglés.
7. `nettop`/Little Snitch con la app abierta 10 min: **cero conexiones salientes** de la app. Las de los procesos `claude` son de Claude, no nuestras.
8. **Detente y reporta.**

---

## Fase 3 — Robustez y pulido

Se ejecuta en **cuatro bloques**, cada uno con su checklist de cierre, su auditoría independiente y su commit:
1. **3A:** §3.1, §3.2, §3.3 y §3.6;
2. **3B:** §3.4 y §3.5;
3. **3C:** el spike de la §3.7, con su propia decisión go/no-go;
4. **3D:** §3.8, filtro de la barra lateral y tema a mano (agregado el 1-dic-2026).

Criterio 4 de la Fase 2 (reiniciar el Mac): **cerrado el 2-dic-2026 por simulación**, a pedido de Jhon, que no quiere reiniciar otra vez. Los locks son `flock`, que el kernel suelta al morir el proceso; para lithemux, un reinicio equivale a matar la app y sus hijos de golpe (`kill -9`) más los pids que quedan escritos en los locks y que el sistema recicla. Con el `.app` del commit 83b2c69 y un home de prueba:
- las sesiones de Claude que estaban trabajando, idle o esperando quedan hibernadas; la visible se reanuda con `--resume <id>` y las terminales se abren limpias;
- **hallazgo:** si el lock de una sesión guarda un pid que el sistema le dio a otro proceso vivo (se probó con el del Dock), `settle_what_was_left_running` la toma por ajena y la deja en `idle` sin proceso. Se corrige sola en el siguiente arranque, porque ese arranque vacía el lock. El arreglo va en el bloque 3E.

- **3.1 Aviso al terminar** (rediseñado el 22-nov-2026 a pedido de Jhon; reemplaza las notificaciones nativas y D-53):
  1. **Un sonido simple** cuando una sesión que corre en la app termina un turno (`Stop`) y **no está a la vista**. «A la vista» significa en la pestaña visible y con la ventana activa. Usa un sonido del sistema vía `afplay`, sin banners ni `osascript`. Se apaga por categoría y suena como mucho una vez cada 2 s.
     - No hay aviso para `waiting`: el contador de la tarjeta basta.
  2. **La sesión le reporta a su coordinadora** con la mensajería entre sesiones del propio Claude Code, la misma que usan la planificadora y la ejecutora de este proyecto:
     - cada sesión se lanza con `-n <categoría>-<slug>`, que la hace direccionable;
     - el contexto de cada sesión le dice a quién reportar al terminar una tarea encargada (`SendMessage` a la coordinadora);
     - a la coordinadora le dice cómo encargar con aviso al quedar libre.

     Lithemux no lee ni escribe los sockets de Claude: solo usa el flag documentado y el contexto. Si la categoría no tiene coordinadora, o la sesión es la coordinadora, no hay reporte.
- **3.2 Versión de Claude:** comparar `claude --version` con el `claude_version` de cada sesión viva. Si hay una versión nueva, mostrar un aviso discreto: «Hay una versión nueva de Claude Code: reanudar las sesiones idle», en lote y solo con las idle.
- **3.3 Medidor de memoria** por sesión y total, a partir del árbol de procesos (`libproc`), en la barra de estado.
  - *Ajuste del 22-nov-2026 (D-54):* se mide con `sysinfo` porque `darwin-libproc` choca con `vte`. La cifra es la memoria residente (RSS), no el *footprint*. El mapa de padres se rehace con un barrido completo cada 30 s, de unos 5 ms. La planificadora lo aceptó.
- **3.4 Importador desde cmux:** lee `~/Library/Application Support/cmux/session-com.cmuxterm.app.json`, que trae workspaces con `customTitle`, `currentDirectory` y `terminal.agent.sessionId`. Propone categorías y sesiones que conservan su `claude_session_id`, para no perder las conversaciones actuales. Solo lectura sobre cmux.
- **3.5 Búsqueda y salto rápido** de sesiones (paleta con cmd+p) y navegación completa con teclado.
- **3.7 Navegador embebido (spike con go/no-go).**
  - Una pestaña de navegador dentro de un panel, como el botón del globo de cmux.
  - En gpui no hay vista web: habría que incrustar un `WKWebView` nativo en la ventana, y Zed no lo hace. Spike de máximo 2 días.
  - Si no es viable, se queda con abrir el navegador por defecto desde los puertos de la §2.2.
  - Lo que navegue el usuario es tráfico suyo; la app sigue sin conexiones propias.
  - *Criterios del spike (22-nov-2026).* El código vive tras un feature de cargo `webview-spike`, apagado por defecto y fuera del binario de release. Es **GO** solo si se cumplen todos:
    1. una pestaña de navegador ocupa exactamente el área de su panel y la sigue al redimensionar la ventana, arrastrar divisores, dividir, cerrar paneles y mover la ventana entre pantallas con distinta escala;
    2. se oculta cuando su pestaña o su panel no están a la vista y reaparece sin recargar la página;
    3. **los elementos de gpui que se dibujan encima** (paleta cmd+p, menús contextuales, diálogos, arrastre de pestañas) no quedan tapados por la vista nativa, o hay una salida aceptable y medida (ocultar la vista mientras haya algo encima);
    4. el teclado va a la web cuando tiene el foco y los atajos de la app (cmd+p, cmd+alt+↑/↓, cmd+w, cambio de pestaña) siguen funcionando; el foco vuelve a la terminal con clic o atajo;
    5. **cero red propia**: sin aviso de sitios fraudulentos (Safe Browsing) ni ninguna otra llamada de WebKit que el usuario no haya pedido, comprobado con un registro de conexiones (`nettop` o `lsof -i`) en una página `about:blank` durante 2 min;
    6. el costo se mide: footprint de la app y de los procesos `WebContent`/`Networking` con una pestaña abierta en `localhost` y tras cerrarla; los procesos de WebKit cuentan en el medidor de la §3.3 o se explica por qué no;
    7. las dependencias nuevas pasan `cargo-deny` y no exigen Xcode completo;
    8. no rompe la terminal: CPU en reposo y latencia de tecleo iguales a las de antes, medidas como en la Fase 2.

    Si alguno falla y no tiene arreglo dentro de los 2 días, es **NO-GO**: se borra el código del spike y queda el reporte con lo medido. En ambos casos **se detiene y reporta**. Si es GO, la pestaña completa (botón del globo, barra de dirección, atrás/adelante/recargar, abrir desde los puertos, guardar la URL en la disposición) se planifica como un bloque aparte.
- **Arrastrados del 3B, al inicio del 3C:** el panel conserva «open elsewhere (pid N)» después de que la tarjeta ya volvió a hibernada, hasta pulsar Abrir; un `claude_path` inválido en Ajustes cae en silencio al `claude` del PATH, y debe avisar en vez de lanzar otro binario.
- **3.8 Filtro de la barra lateral y tema a mano** (pedido de Jhon, 1-dic-2026; bloque **3D**, después del 3C).
  1. **Filtro por estado** arriba de la barra lateral: «Todas · Activas · Inactivas», cada opción con su número. La elección se guarda en los ajustes.
     - *Activa* = su proceso está vivo: trabajando, esperando permiso o idle con el proceso corriendo. *Inactiva* = hibernada o cerrada. «Abierta en otro lado» cuenta como activa.
     - **La coordinadora manda.** Una categoría con coordinadora entra entera en «Activas» si la coordinadora está activa, con todas sus sesiones debajo, vivas o no. Si la coordinadora no está activa, la categoría entera va a «Inactivas», aunque alguna sesión siga viva.
     - Una categoría sin coordinadora se filtra sesión por sesión, y se oculta si no le queda ninguna.
  2. **Filtro de texto** arriba de la barra lateral, con `cmd+f`, para buscar sesiones por nombre:
     - no distingue tildes ni mayúsculas, con el mismo plegado que la paleta;
     - se combina con el filtro por estado;
     - si una sesión coincide, su coordinadora se muestra como cabecera atenuada, aunque no coincida, para no perder la jerarquía;
     - `Esc` lo vacía;
     - `cmd+alt+↑/↓` recorre solo lo que la barra muestra, con cualquier filtro, y salta las coordinadoras atenuadas;
     - una categoría plegada con coincidencias se despliega mientras haya texto.
  - *Los números* de cada opción cuentan las sesiones que la barra mostraría con ese filtro, con la regla de la coordinadora aplicada y sin el texto. Activas + Inactivas = Todas.
  3. **Tema a mano.** El selector ya existe en Ajustes (D-51: sistema, claro u oscuro), pero Jhon no lo encontró. Se agrega «Visualización → Tema» con las tres opciones marcadas, y se comprueba de punta a punta que cambiarlo en Ajustes o en el menú cambia la app sin reiniciar.
  - Pruebas desde la especificación: la política de filtrado es pura (domain) y cubre la coordinadora activa, la hibernada, la categoría sin coordinadora, «abierta en otro lado», el texto con tildes y la combinación de los dos filtros.
- **3.6** Panic hook que escribe en `<home>/logs/app.log` (rotado), sin enviar nada. Smoke test automatizado del ciclo: crear sesión → abrir → hibernar → reanudar.
- **Cierre:** checklist de CI, reporte de la fase, **detente y reporta.**

**Estado al 2-dic-2026.** 3A, 3B, 3C y 3D están en `main` (3D = 83b2c69). La planificadora hizo las pruebas con la app real del 3C (pasos 3 a 5) y del 3D (pasos 1 a 6): todo pasa, salvo el 4.5 (cambiar el aspecto de macOS), que queda para Jhon. «Abierta en otro lado» tarda unos 10 s en aparecer, no 3 s; la guía `F3-prueba-manual.md` se corrige. El spike del navegador es **GO**: latencia de tecleo con mediana 1,17 ms sin el feature, 1,08 ms con el feature y 1,38 ms con una página abierta (p95 2,45 / 2,56 / 2,35 ms).

- **3E Empaquetado y arreglo del reinicio** (siguiente bloque):
  1. **`.app` instalable.** Un script `scripts/bundle.sh` que:
     - compila en release los tres binarios (sin `webview-spike`);
     - arma `lithemux.app` con `lithemux-app` como ejecutable y `lithemux-hook` y `lithemux` a su lado en `Contents/MacOS` (el hook se busca junto al binario que corre);
     - genera `AppIcon.icns` desde `assets/icon/AppIcon-1024.png` con `sips` e `iconutil`;
     - escribe un `Info.plist` con `CFBundleIdentifier` `dev.lithemux.app`, nombre `lithemux`, versión de `Cargo.toml` y el hash corto del commit como `CFBundleVersion`;
     - firma ad hoc (`codesign -s -`);
     - con `--install`, copia a `/Applications`, enlaza `~/.local/bin/lithemux` al CLI del bundle (el contexto de la coordinadora usa `lithemux status`) y registra la app con `lsregister`.

     La planificadora ya armó uno a mano el 2-dic-2026 y está instalado; el script lo reemplaza. `README` bilingüe con cómo instalar.
  2. **Pid reciclado al arrancar.** Antes de dar una sesión por ajena, comprobar que el proceso de ese pid sea de verdad un `claude` de esa conversación, con el mismo lector de líneas de comando que usa «abierta en otro lado». Si es otro proceso, la sesión se hiberna como las demás. Pruebas desde la especificación: pid vivo de otro programa, pid de un `claude` de otra conversación y pid del `claude` correcto.
  3. **Guía de pruebas:** en `F3-prueba-manual.md`, paso 2 del 3D, cambiar «3 s» por «unos 10 s».
- **3G Variantes de color** (pedido de Jhon, 2-dic-2026; va en `main`, después del micrófono de la §3F).
  1. **Qué se guarda.** `theme` sigue siendo el modo: sistema, claro u oscuro. Se agregan dos ajustes, `dark_colors` y `light_colors`, que eligen la paleta de cada modo; con «sistema», macOS decide el modo y la app usa la paleta elegida para ese modo. Los valores por defecto son las paletas de hoy, así que a quien no toque nada no le cambia nada.
  2. **Paletas** (nombres internos en inglés; etiquetas en `locales/*.toml`):
     - oscuras:
       - `graphite`: la actual;
       - `midnight`: añil, como el icono, con fondo ~`#14162a` y acento ~`#7aa2ff`;
       - `forest`: verde azulado, con fondo ~`#121a17` y acento ~`#4fb38a`;
       - `ember`: cálida, con fondo ~`#1a1514` y acento ~`#e0875a`;
     - claras:
       - `paper`: la actual;
       - `sand`: cálida, con fondo ~`#fbf7ef` y acento ~`#b5651d`;
       - `mist`: fría, con fondo ~`#f4f7fb` y acento ~`#2f6fb3`.

     Cada paleta trae su versión de la `Palette` de la interfaz y los colores por defecto de la terminal: fondo, texto, cursor y selección. Los 16 ANSI pueden quedarse compartidos por modo, ajustados si no se leen bien sobre el nuevo fondo.
  3. **Dónde se elige:**
     - «Visualización → Tema»: los tres modos, una línea separadora y los submenús «Colores oscuros» y «Colores claros», cada opción marcada como ya se hace con el modo;
     - una fila por modo en Ajustes;
     - `lithemux config set dark_colors midnight`.

     Todo se aplica en vivo, sin reiniciar, también en las terminales abiertas.
  4. **Que la elección se respete al arrancar.** La paleta guardada se aplica antes del primer cuadro: si el tema es oscuro, la ventana no aparece blanca ni un instante. Se prueba cerrando y abriendo la app con cada modo.
  5. **Pruebas desde la especificación:**
     - resolver modo y paleta es una política pura: los tres modos por los dos estados de macOS y por cada paleta;
     - un valor desconocido en la BD cae a la paleta por defecto sin error;
     - el contraste de `text` y de `text_faint` contra `window`, `sidebar` y `surface` llega como mínimo a 4,5:1 en todas las paletas, comprobado por un test que recorre la lista, para que una paleta nueva no pueda saltárselo;
     - el menú marca la paleta guardada.
- **3H Navegador completo** (planificado el 2-dic-2026; va después del 3E y de unir el micrófono). El spike fue GO (D-66). Este bloque lo vuelve una pestaña de verdad.
  - **Decisiones de Jhon antes de empezar.** Mi recomendación va primero:
    1. **El `unsafe` de `configuration.rs` se queda.** Es lo que apaga el aviso de sitios fraudulentos; sin él, WebKit consulta a Apple al navegar y se rompe el principio de cero red propia. Sigue limitado a ese archivo por H-002.
    2. **Lo que guarda la página sigue en memoria** (D-65): cookies y sesiones se pierden al cerrar. Lo que se abre es local y efímero. Si Jhon quiere recordar inicios de sesión, la alternativa es `dataStoreForIdentifier`, que guarda en `~/Library/WebKit` fuera de nuestro `LITHEMUX_HOME`.
    3. **Los procesos de WebKit terminan al cerrar la última página.** Hoy siguen vivos hasta que sale la app, unos cientos de MB.
  - **De spike a producto:**
    - el crate pasa a llamarse `crates/webview` y el módulo de la app `browser/`;
    - el feature desaparece y el navegador entra en el release;
    - se separan vista, estado, acciones y temporizadores, que hoy se mezclan en `pane_browser.rs` (D-66);
    - se devuelven a privado los campos y métodos de `Workspace` que el spike abrió;
    - el test de lints y H-002 siguen cubriendo el crate.
  - **La pestaña:**
    1. **Una pestaña más del panel:**
       - vive en `pane.tabs` y en la disposición guardada, con su URL;
       - se mueve, se reordena y se cierra como las de sesión, y la página no se recarga al moverla;
       - cerrar la última pestaña de un panel funciona igual, tenga página o no;
       - el título es el de la página, con la URL como respaldo.
    2. **Barra de la página:**
       - atrás, adelante y recargar (o detener mientras carga);
       - campo de dirección con la URL;
       - botón «abrir en el navegador del sistema».
       - En el campo de dirección:
         - `localhost:3000`, `:3000` o `127.0.0.1:8080` se completan a `http://`;
         - un texto sin esquema ni punto se busca como `http://localhost/…`, no en un buscador: no hay buscador por defecto;
         - solo `http`, `https` y `about:blank`; cualquier otro esquema se abre con el sistema o se rechaza con un aviso.
    3. **Abrir:**
       - `cmd+shift+B` y el botón ◎ abren una pestaña en blanco con el foco en la dirección;
       - el clic en un puerto de la barra lateral (§2.2) abre `http://localhost:<puerto>` en una pestaña del panel de esa sesión, y cmd+clic lo abre en el navegador del sistema;
       - los enlaces con `target=_blank` y `window.open` abren pestaña nueva en el mismo panel;
       - las descargas no se manejan: se le pasan al navegador del sistema.
    4. **Al arrancar:** las pestañas guardadas vuelven con su URL, pero la página carga solo cuando su pestaña se muestra por primera vez, así que abrir la app no levanta WebKit si no hay una página a la vista.
    5. **Zoom de la página** con `cmd+=`, `cmd+-` y `cmd+0` mientras la página tiene el foco.
  - **Lo que dejaron las pruebas del spike:**
    - desde la pestaña del navegador, `cmd+N` hacia la pestaña de sesión que estaba elegida debajo no hace nada; debe mostrarla;
    - los tooltips de gpui quedan detrás de la página: la página se oculta mientras hay uno encima, como con la paleta, o el tooltip se coloca fuera de su área;
    - `set_bounds` redondea a puntos enteros: se compensa para que no quede una línea de 0,5 pt;
    - `cmd+a` dentro de la página: verificarlo a mano;
    - escala con dos pantallas: si Jhon tiene una segunda pantalla, se prueba; si no, queda anotado como no probado.
  - **Criterios de cierre:**
    1. todo lo anterior funciona;
    2. **cero red propia:** `nettop` durante 2 min con `about:blank`, y con la app abierta sin páginas, no muestra conexiones de la app ni de WebKit;
    3. sin rastro en disco: nada en `~/Library/WebKit`, `~/Library/Caches`, `~/Library/HTTPStorages` ni `~/Library/Containers` (con la decisión 2 como está);
    4. latencia de tecleo y CPU en reposo como en la Fase 2, ahora con el navegador siempre compilado;
    5. el `lithemux-app` de release enlaza WebKit, pero sin páginas abiertas no hay procesos `WebContent`;
    6. textos en los dos idiomas.

    Las pruebas de teclado y clics las hace la planificadora con Jhon.

- **3F Dictado dentro de la sesión** (pedido de Jhon, 2-dic-2026; rama `feat/dictado`, por si sale mal). Un botón de micrófono en la sesión: Jhon dicta y el texto aparece escrito.
  - **Viabilidad.** La vista de la terminal ya es un cliente de texto nativo de macOS (`EntityInputHandler` en `terminal_view/ime.rs`, que gpui expone como `NSTextInputClient`). El dictado del sistema escribe por esa misma vía: el texto provisional llega como texto en composición (`setMarkedText`) y el definitivo como `insertText`, igual que un IME. Por eso es de esperar que el dictado de macOS ya funcione hoy, con la tecla del sistema y sin código nuevo.
  - **Paso 0, antes de escribir código (Jhon, 1 min):**
    1. activar Ajustes del Sistema → Teclado → Dictado;
    2. abrir lithemux, poner el foco en una sesión y pulsar la tecla de dictado (la del micrófono o fn dos veces);
    3. dictar una frase con tildes y ñ.

    Si el texto llega a la sesión, lo único que falta es el botón (opción A). Si no llega, se averigua por qué antes de seguir, y la opción B pasa al frente.
  - **Opción A, recomendada: botón que abre el dictado del sistema.**
    - Un botón con un micrófono en la barra de pestañas de cada panel, junto a `+`. Al pulsarlo, el foco pasa a la terminal de ese panel y se llama `[NSApp startDictation:nil]`. Funciona igual si el teclado estaba en la búsqueda de la barra lateral o en la paleta.
    - Un atajo y una entrada de menú: «Edición → Dictar» (`fn fn` sigue siendo del sistema).
    - El texto entra como si se tecleara. **Nunca se manda Enter** por su cuenta: Jhon revisa y envía.
    - El texto provisional se ve en la superposición de composición que ya existe y no llega al pty hasta que el sistema lo da por definitivo. Hay que verificarlo con Claude Code abierto, porque es lo que evita que lleguen frases a medias.
    - **El `unsafe`:** llamar a `startDictation:` exige un envío de mensaje de Objective-C. Va en un crate pequeño, `crates/macos-dictation`, con `unsafe_code = "deny"` y un único `#[allow(unsafe_code)]` en una función, igual que el spike del navegador (D-64). La regla `H-002` se amplía a ese archivo. Usa `objc2` y `objc2-app-kit`, que ya están en `Cargo.lock` y pasan `cargo-deny`. **Jhon decide si acepta ese `unsafe`**; sin él, queda solo la tecla del sistema.
    - **Privacidad:** lithemux no abre conexiones; el dictado es de macOS. En Apple Silicon, el español se reconoce en el equipo. Si «Mejorar Siri y Dictado» está apagado, Apple no guarda nada. Va como decisión documentada en `docs/decisiones.md`.
  - **Opción B, solo si A no sirve: transcripción local con whisper.cpp.**
    - Grabar con `AVAudioEngine`, transcribir con un modelo local y escribir el resultado en la sesión.
    - Es completamente fuera de línea, pero pesa más:
      - un modelo de 150 a 550 MB;
      - no hay texto en vivo, solo al terminar de hablar, con 1 a 3 s de espera;
      - pide permiso de micrófono con `NSMicrophoneUsageDescription`, así que necesita el `.app` del 3E;
      - suma dependencias nuevas que deben pasar `cargo-deny`.
  - **Criterios de cierre (opción A):**
    1. lo dictado llega a la sesión con foco, con tildes, ñ y puntuación;
    2. el botón funciona aunque el teclado estuviera en otro sitio, y el texto cae en el panel del botón;
    3. nunca se envía Enter solo;
    4. con Claude Code abierto, el texto provisional no llega a Claude;
    5. la app no abre conexiones (`nettop` mientras se dicta);
    6. la latencia de tecleo y la CPU en reposo no cambian, medidas como en la Fase 2;
    7. textos de la interfaz en `locales/en.toml` y `locales/es.toml`;
    8. **(3F-b)** detener con el mismo botón, el menú o el atajo conserva lo dicho: aparece una sola vez, en el panel donde se dictó. Perder el foco a media frase también lo conserva;
    9. **(3F-b)** el ícono del botón es un SVG propio embebido en el binario, pintado con el color del tema;
    10. **(3F-b)** mientras escucha, solo el botón del panel que dicta se ve presionado, con o sin el puntero encima, y su etiqueta dice «Detener dictado». Se suelta apenas termina el dictado, por cualquier causa: el botón, el menú, el atajo, Esc, el cambio de panel o de foco, el fin que decide el sistema (silencio o su tecla), o el cierre de la pestaña o de la sesión.

    Las pruebas de dictado con voz las hace Jhon. Las pruebas automáticas cubren lo que no necesita voz: el foco va al panel correcto y el menú y el botón disparan la misma acción.

  - **3F-c, rueda y ⌫** (pedido de Jhon, 7-dic-2026; D-78). Criterios:
    1. el touchpad no muestra el historial de prompts de Claude Code: la rueda nunca se convierte en teclas;
    2. ⌫ con el prompt seleccionado lo borra completo.
  - **3F-d, cerrar un panel** (pedido de Jhon, 7-dic-2026; D-79). Criterios:
    1. los paneles se cierran desde su barra, con un botón que solo aparece si hay más de uno;
    2. cmd+w cierra un panel vacío, salvo que sea el único.

    **Unido con el navegador del 3H** (7-dic-2026): el botón y cmd+w respetan las pestañas de página (`page-<n>`), así que un panel con solo páginas no está vacío, y cerrar un panel cierra sus páginas. Con una página al frente no se dicta (D-71, D-79).

  - **3F-e, clics al programa, clic mueve el cursor y pegar imágenes** (pedido de Jhon, 9-dic-2026; rama `feat/clic-mueve-cursor` desde `main` 9154788; D-83). Jhon quiere hacer clic en los shells y agentes que Claude Code muestra, como en cmux, y clic en el prompt para corregir una palabra sin las flechas. Claude Code en pantalla completa pide el ratón (1049, 1003 y 1006 en el registro de modos de Jhon) y atiende él mismo los clics; D-83 reemplaza el punto de D-78 que solo reportaba la rueda.
    - **Clics al programa:** si el programa pidió 1000, 1002 o 1003, el botón izquierdo sin Shift se le reporta y no hace selección local: presionar es el botón 0, soltar es SGR «m» o el botón 3 en la forma clásica. Con 1002 o 1003 se reporta el arrastre (32 + botón); con 1003, el movimiento sin botón (35). Solo se reporta un cambio de celda. La codificación es la de la rueda (`mouse_report.rs`), sin modificadores. El clic que da foco también se reporta, y uno reportado limpia la selección local.
    - **Shift** fuerza la selección local de siempre, también con doble y triple clic. Ahí ⌫ sobre la selección sigue como en 3F-c.
    - **Clic que mueve el cursor**, solo de respaldo: sin ratón pedido y en la pantalla normal (zsh, Claude Code clásico), un clic simple dentro del prompt manda ← o → hasta la letra del clic (`click_to_move.rs`), si no llega un segundo clic en 500 ms. El prompt es la caja de Claude Code si hay un borde arriba; si no, la fila del cursor y las unidas a ella por WRAPLINE. Una sugerencia gris del shell no es texto. En la pantalla alterna sin ratón no manda nada.
    - **cmd+v:** con texto en el portapapeles pega el texto, aunque también haya imagen. Con solo una imagen, en una sesión de Claude manda ctrl+v (0x16), sin bracketed paste, y Claude Code lee la imagen él mismo; en una de shell no manda nada. Vacío, no manda nada.
    - **Fuera:** cmd+clic para abrir URLs (pendiente) y soltar archivos sobre la terminal.
    - **Criterios de cierre:**
      1. en Claude Code, un clic en un agente o tarea lo abre;
      2. un clic en el prompt ubica el cursor;
      3. Shift + arrastre selecciona localmente;
      4. cmd+v con una captura en el portapapeles la adjunta como [Image #N];
      5. en zsh, un clic en la línea mueve el cursor;
      6. nunca se mandan ↑ ni ↓ (H-014, H-016).

- **3I Mover una sesión a otra categoría** (pedido de Jhon, 7-dic-2026; rama `feat/mover-sesiones` desde `main` 288b96b, tag v0.1.0; D-81). Jhon importó desde cmux y todo quedó en JHONRIVERO. Después creó SELEKTAL y quiere pasar ahí sesiones como «Selektal ejecutor». Hoy `category_id` queda fijo desde la creación.
  1. **Qué se mueve.** Una sesión pasa de la categoría A a la B en cualquier estado: corriendo, idle, hibernada, terminada o «abierta en otro lado». También se puede mover desde «Fijadas».
  2. **Tres caminos y un solo caso de uso** (`session::application::move_session`):
     - **barra lateral:** se arrastra la tarjeta sobre el encabezado de una categoría, sobre una tarjeta de su lista o sobre «Sin sesiones». Mientras se arrastra, solo se resalta un destino válido. Soltar en la misma categoría no hace nada;
     - **menú de la tarjeta** (clic derecho): «Mover a categoría ›» abre la lista de las otras categorías;
     - **CLI:** `lithemux mv <cat>/<sesión> <cat-destino>`, con la salida y los errores como el resto de la CLI.
     - La entrada en la paleta cmd+p era opcional y queda fuera.
  3. **Se conserva todo:**
     - id, `claude_session_id`, título, rol, modelo, `keep_alive`, la fijación y su orden, preview, no leídos y avisos;
     - **la carpeta de una sesión con conversación nunca cambia,** porque la conversación de Claude depende de ella. Antes de mover una sesión con conversación y `cwd` vacío, se le fija `cwd` = la raíz de A, dentro de la misma transacción. Una terminal sin conversación y con `cwd` vacío sigue la raíz de B (D-81);
     - si la sesión está abierta en un panel, sigue en ese panel y su proceso no se reinicia;
     - los locks van por id y no cambian.
  4. **Reglas:**
     - **slug repetido en B:** se le agrega `-2`, `-3`… y la barra avisa con el nombre final y la causa: el slug ocupado en B o el nombre de mensajería de otra sesión;
     - **nombre de mensajería** (`<categoría>-<slug>`): no puede chocar con otro existente. Se reusa la política de siempre (`name_owner`), y un choque también lleva sufijo;
     - **una coordinadora llega a B como miembro.** A queda sin coordinadora, y la barra lo avisa;
     - **orden:** la sesión va al final de la lista de B. En A no hay que compactar: el orden se lee por `sort` y los huecos no cambian nada.
  5. **Una sesión viva** conserva el nombre `-n` y el contexto con que arrancó hasta que se reanude, y entonces toma los de B. Al moverla, la barra avisa «Se aplica la próxima vez que se reanude». A una terminal no se le dice, porque no tiene nombre ni contexto propios.
     - El hook y el aviso a la coordinadora (§3.1) identifican la sesión por `LITHEMUX_SESSION_ID`, no por la categoría guardada al lanzar.
     - El contexto que el hook entrega en `SessionStart` se arma desde la BD. Si la sesión hace `/clear` o `/compact` mientras sigue viva tras el cambio, ese contexto ya describe B, pero el `-n` sigue siendo el viejo hasta reanudarla (D-81).
  6. **Atomicidad:** todo va en una transacción de SQLite (`IMMEDIATE`). Si algo falla, no cambia nada.
  7. **El tablero** (`board.md`) de las dos categorías no se toca.
  8. **Carpeta de las sesiones importadas** (bug del importador de cmux en los datos de Jhon, añadido al 3I el 7-dic-2026; D-82).
     - **Qué pasó:** el importador creó una categoría «memory» con raíz en la carpeta de memoria de Claude Code (`~/.claude/projects/…/memory`) y le dio tres sesiones con `cwd` vacío.
       - Una tenía su conversación en el proyecto del HOME: con la raíz de la categoría como carpeta, `--resume` no la encontraría.
       - Las otras dos sí empezaron en esa carpeta, y solo se reanudan desde ahí.
     - **La causa:** el importador toma el `currentDirectory` del workspace de cmux, que es la carpeta actual de la terminal y no la carpeta donde arrancó la conversación. Además deja `cwd` vacío, así que la sesión hereda la raíz de la categoría.
     - **Arreglos:**
       1. **Mover congela la carpeta** (punto 3).
       2. **El importador guarda siempre un `cwd` explícito** para cada sesión con conversación: la carpeta donde existe su transcript.
          - Se comprueba solo con `TranscriptLocator`, la única lectura permitida (principio 4).
          - Candidatos, en orden: el `currentDirectory` de cmux, la raíz de la categoría que recibe la sesión y el HOME del usuario.
          - Si ninguno tiene el transcript, la sesión se importa con el aviso «No se encontró la conversación» en la tarjeta, y la salida de la importación la nombra.
          - Ninguna categoría propuesta tiene la raíz dentro de la carpeta de Claude Code, y tampoco se elige una existente con esa raíz. Las sesiones cuya carpeta real está ahí van con las del HOME, a elección del usuario, con su `cwd` intacto.
       3. **Una raíz de categoría dentro de la carpeta de Claude Code se rechaza** con un mensaje claro, en el diálogo y en `lithemux cat add`. Hoy la raíz no se edita después de crear la categoría, así que no hay `cat set --root` que revisar.
       4. **`lithemux doctor` revisa cada sesión con conversación** y avisa si su transcript no está en su carpeta efectiva.
          - Con `--fix` busca la carpeta correcta entre los mismos candidatos y la guarda en `cwd`; si no la encuentra, no toca nada.
          - `lithemux set <cat>/<sesión> --cwd <dir>` lo arregla a mano. Si la sesión tiene conversación, primero comprueba que el transcript esté en esa carpeta.
       5. **Lint de hallazgos:** D-82 dice si el patrón cabe como regla `H-0NN`.
     - **Las carpetas de proyecto de Claude Code:** el principio 4 documenta `~/.claude/projects/<cwd codificado>/<uuid>.jsonl`, pero no cómo se codifica la ruta. Se usa la codificación observada: cada carácter que no es letra ni dígito pasa a `-`. Vive solo en `transcript_locator.rs`. Si no coincide, la respuesta es «no encontrado», es decir, un aviso, nunca un cambio a ciegas.
     - **Los datos de Jhon no se tocan:** la planificadora los arregla con la CLI cuando esto esté instalado.
  - **Pruebas desde esta especificación** (ninguna usa la base real ni el `claude` real):
    - el caso de uso con puertos en memoria:
      - conserva todos los campos;
      - el sufijo de slug;
      - coordinadora a miembro;
      - categoría inexistente;
      - misma categoría;
      - nombre de mensajería en conflicto;
      - `cwd` efectivo fijo;
      - un fallo a mitad no deja nada;
    - integración con SQLite real en un home temporal: la transacción, `one_coordinator_per_category` y `UNIQUE(category_id, slug)`;
    - la CLI de punta a punta con `assert_cmd`;
    - la política pura del destino del arrastre, el submenú y los avisos de la barra;
    - el importador: el `cwd` explícito por candidato, sin transcript con aviso, y la carpeta de Claude Code nunca como raíz;
    - el rechazo de la raíz, `doctor` con y sin `--fix`, y `set --cwd`, con el transcript comprobado.
  - **Criterios de cierre:**
    1. los tres caminos mueven la sesión, y la conversación se reanuda en B con su `cwd`;
    2. una sesión abierta en un panel sigue ahí y su proceso no se reinicia;
    3. sufijo, coordinadora a miembro y sesión viva se avisan en la barra;
    4. un fallo no deja nada a medias;
    5. ninguna sesión importada queda sin `cwd`, y la carpeta de Claude Code no se acepta como raíz;
    6. textos en los dos idiomas.

## Fase 4 — Extensiones y Windows (se planifica en detalle al llegar)

- Perfiles genéricos definidos por configuración (comando, args, si soporta resume, adaptador de hooks): Codex, modelos locales (Ollama) y comandos propios.
- Port a Windows: ConPTY (portable-pty), rutas, socket → named pipe, señales → `TerminateProcess`, y presión de memoria con la API de Windows.

---

## Fase 5 — Panel de estadísticas de uso (futuro lejano; se planifica en detalle al llegar)

**Objetivo:** ver cuántos tokens gasta Jhon, en qué y cuándo, sin leer archivos internos de Claude Code y sin que nada salga de la máquina.

### Fuente de datos

- **La exportación OpenTelemetry documentada de Claude Code,** apuntada a un receptor **local** de la app.
  - Se activa con `CLAUDE_CODE_ENABLE_TELEMETRY=1`, `OTEL_METRICS_EXPORTER`/`OTEL_LOGS_EXPORTER=otlp`, `OTEL_EXPORTER_OTLP_PROTOCOL=http/json` y `OTEL_EXPORTER_OTLP_ENDPOINT=http://127.0.0.1:<puerto>`, en el entorno del `claude` que lanza `core::launch`.
  - Los datos van de Claude a lithemux, dentro de la máquina; no salen a ningún servicio. Hay que verificar al llegar que esa variable no active también ningún envío propio de Anthropic. Si lo hace, la fase se replantea.
- **Qué trae, según la documentación de entonces** (verificar al llegar):
  - tokens por tipo (input, output, cache read, cache creation) y por modelo;
  - costo estimado;
  - eventos de petición a la API con duración;
  - uso de herramientas;
  - el `session.id`, que se cruza con nuestras sesiones y categorías.
- **El receptor:** un listener mínimo en `127.0.0.1`, solo OTLP/HTTP con JSON, implementado sin un framework HTTP para no romper la guarda de Cargo.lock.
  - Es la única excepción al principio de «cero red»: solo loopback.
  - Va en un único módulo, con una guarda que lo verifique.
  - Requiere su propia decisión documentada.
- **Persistencia:** los datos se agregan en la BD (`usage_events` crudos con retención configurable, más agregados por día).
- **Limitación conocida:** solo hay datos desde que se activa. El histórico anterior está en los transcripts, que son formato interno. Un importador opcional, de una sola vez y marcado como frágil, se decide al llegar a esta fase; no se hace por defecto.

### Vistas

- **Mapa de calor anual estilo GitHub:** una celda por día, con la intensidad según los tokens (o el costo, a elegir) y el detalle del día al pasar el puntero.
- **Totales por día, semana y mes,** con comparación contra el periodo anterior.
- **Tops:**
  - modelos más usados;
  - sesiones y categorías («agentes») que más gastan;
  - subagentes, si los eventos los distinguen.
- **Desglose:**
  - input frente a output y cache;
  - tiempo de respuesta (duración de las peticiones);
  - tiempo activo por sesión, a partir de los estados working/idle que ya registra el hook.
- Filtros por categoría, sesión, modelo y rango de fechas.
- Exportar a CSV o XLSX, local.

### Riesgos

- Los nombres de las métricas y de los atributos de OTel pueden cambiar entre versiones de Claude Code: se aíslan en un traductor con tests de contrato.
- El volumen de eventos: hay que agregar y podar para que la BD no crezca sin límite.

---

## Checklist de cierre de cada fase

1. `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`, `cargo build --release` y `cargo deny check` en verde. Mientras exista el feature `webview-spike`, Clippy y los tests se corren también con `--features lithemux-app/webview-spike`.
2. `docs/fases/F<N>-reporte.md` con:
   - qué se hizo, por subfase;
   - qué quedó fuera y por qué;
   - mediciones con números;
   - desviaciones del plan, con su justificación;
   - riesgos detectados.
3. `git add -A` (revisando que no entren binarios, `target/` ni secretos). **Sin commit.**
4. Reporte breve a la sesión planificadora y a Jhon: resultado de los criterios de aceptación, punto por punto.
5. Esperar. Mientras tanto, la planificadora lanza una **auditoría independiente** con un agente Opus 5.5.
   - El auditor recibe el plan de la fase, `CLAUDE.md` y el diff de la fase, pero no el reporte de la ejecutora, para que su lectura no parta de esas conclusiones.
   - Revisa:
     - que se cumpla la especificación;
     - las reglas de arquitectura;
     - los bugs;
     - los tests que solo confirman la implementación;
     - que los checks del punto 1 se hayan ejecutado de verdad.
   - Cada hallazgo confirmado se corrige antes del commit. Si es un bug, se vuelve una regla `H-00N`.
