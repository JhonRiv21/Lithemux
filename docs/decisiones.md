# Decisiones

Decisiones tomadas durante la ejecución, con fecha y porqué. Las aprueba la sesión planificadora; el plan (`docs/PLAN.md`) se actualiza cuando una decisión lo contradice.

| ID | Fecha | Fase | Decisión |
|---|---|---|---|
| D-01 | 2026-11-21 | 0 | El hook sigue el `session_id` que reporta Claude Code |
| D-02 | 2026-11-21 | 0 | `open` guarda la versión de Claude |
| D-03 | 2026-11-21 | 0 | `open` hace spawn + wait, no `exec` |
| D-04 | 2026-11-21 | 0 | Qué notificaciones pasan a `waiting` |
| D-05 | 2026-11-21 | 0 | Orden de resolución de `claude` y filtro de envoltorios |
| D-06 | 2026-11-21 | 0 | `lithemux config` con dos claves validadas |
| D-07 | 2026-11-21 | 0 | Slugs sin guion inicial ni final |
| D-08 | 2026-11-21 | 0 | `cat rm` conserva el tablero |
| D-09 | 2026-11-21 | 0 | Telemetría y clientes HTTP: lista en `deny.toml` + guarda sobre `Cargo.lock` |
| D-10 | 2026-11-21 | 0 | Capas como módulos privados; la puerta re-exporta nombres concretos |
| D-11 | 2026-11-21 | 0 | El tiempo entra a los casos de uso como parámetro |
| D-12 | 2026-11-21 | 0 | Toolchain de Rust instalado por Homebrew |
| D-13 | 2026-11-21 | 0 | Guarda: ningún test corre un shell real ni el `claude` real |
| D-14 | 2026-11-21 | 1 | gpui: `rev` fijado, `runtime_shaders` y `font-kit` |
| D-15 | 2026-11-21 | 1 | `cargo deny` con gpui: objetivos, fuente git y licencias |
| D-16 | 2026-11-21 | 1 | Cero red con gpui en el árbol |
| D-17 | 2026-11-21 | 1 | Codificación de teclas del terminal |
| D-18 | 2026-11-21 | 1 | Forma del `TerminalView` |
| D-19 | 2026-11-21 | 1 | La prueba de fronteras reconoce la puerta de una funcionalidad de la app |
| D-20 | 2026-11-21 | 2.0 | Eventos sexto y séptimo del hook: `PostToolUse` y `PostToolUseFailure` |
| D-21 | 2026-11-21 | 2.0 | `SessionStart` con `source=compact` no cambia el estado |
| D-22 | 2026-11-21 | 2.0 | Marcadores de sesión que no se heredan |
| D-23 | 2026-11-21 | 2.0 | Captura de la salida de un comando con plazo |
| D-24 | 2026-11-21 | 2.0 | Guardas más estrictas, sobre tokens y `syn` |
| D-25 | 2026-11-21 | 2.0 | Contexto de `SessionStart`: una línea por texto del usuario y tope duro |
| D-26 | 2026-11-21 | 2.0 | La comprobación del directorio de datos vive en `platform` |
| D-27 | 2026-11-21 | 2.0 | La sonda del shell corre sin terminal: el único `unsafe` del workspace |
| D-28 | 2026-11-21 | 2.0 | El último `claude` bueno se recuerda y va antes que el shell no interactivo |
| D-29 | 2026-11-21 | 2.0 | Un presupuesto de espera compartido para las consultas al shell |
| D-30 | 2026-11-21 | 2.1 | Las piezas del lanzamiento que comparten la CLI y la app |
| D-31 | 2026-11-21 | 2.1 | Forma del `SessionHost` |
| D-32 | 2026-11-21 | 2.1 | Una sola instancia y el socket de eventos |
| D-33 | 2026-11-21 | 2.1 | El host no espera: abrir y cerrar en segundo plano |
| D-34 | 2026-11-21 | 2.1 | Las salidas de la app y el fin del grupo de procesos |

---

## D-01 · El hook sigue el `session_id` que reporta Claude Code

**Contexto.** El plan guardaba `claude_session_id` una sola vez, al crear la sesión. Pero `/clear`, un fork o un `/resume` hacia otra conversación cambian el ID de sesión de Claude. Tras un `/clear`, el siguiente `lithemux open` habría reanudado la conversación anterior al clear.

**Decisión.** Regla: lithemux sigue la conversación que la pestaña tiene abierta. En `session-start`, con cualquier `source` (`startup`, `resume`, `clear`, `compact`, `fork`), si el `session_id` del stdin difiere del guardado, el hook lo actualiza y registra el cambio viejo → nuevo en `hook.log`. Nunca se borra nada. Solo se acepta un ID con forma de UUID.

**Consecuencia.** Dos sesiones de lithemux pueden terminar apuntando a la misma conversación si desde una se hace `/resume` hacia la conversación de la otra. El candado es por sesión de lithemux, así que ese caso no queda protegido (ver riesgos del reporte de la Fase 0).

## D-02 · `open` guarda la versión de Claude

**Contexto.** El plan esperaba la versión en el stdin del hook, pero la documentación de hooks no define ningún campo de versión. `claude_version` habría quedado siempre vacío.

**Decisión.** `lithemux open` ejecuta `<claude> --version` antes de lanzar, con timeout de 2 s, y guarda el primer token de la salida. Si falla o se pasa del tiempo, conserva el valor anterior y no bloquea la apertura. El hook mantiene la regla «si viene, la usa».

## D-03 · `open` hace spawn + wait, no `exec`

**Contexto.** Para que un `flock` sobreviva a un `exec` hay que quitarle `FD_CLOEXEC` al descriptor. Entonces lo heredan también los procesos que `claude` lance; uno que sobreviva al `/exit` mantendría el candado y la sesión quedaría inabrible sin explicación.

**Decisión.** `open` retiene el candado (descriptor con `CLOEXEC`), lanza `claude` como hijo que hereda el TTY, espera y sale con el código del hijo. Mientras espera ignora SIGINT y SIGQUIT y reenvía SIGHUP y SIGTERM. El pid del hijo se escribe en el archivo de candado y aparece en `doctor`, en `status` y en el mensaje «la sesión ya está abierta (pid N)». Cuesta un proceso extra de pocos MB por sesión abierta. En la Fase 2 el candado lo tendrá la app.

**Añadido en la §2.0 (2026-11-21).**

- **Riesgo conocido: doble reanudación si el padre muere por `SIGKILL`.** `SIGKILL` no se puede atrapar ni reenviar. Si `lithemux open` muere así, el kernel suelta el candado y el `claude` hijo queda huérfano y vivo. Un segundo `open` de la misma sesión arranca entonces otro `claude` sobre la misma conversación, que es justo lo que el candado quería impedir. La CLI no lo evita. En la Fase 2 lo cierra el SessionHost, que es dueño del PTY y mata al hijo al cerrar (anotado en la §2.1 del plan).
- El test que antes mataba al padre con `SIGKILL` y celebraba poder reabrir ahora termina al padre con `SIGTERM`, comprueba que el hijo murió y solo entonces reabre: eso es lo que de verdad se garantiza.
- **El candado se toma antes de decidir el plan.** `open` toma el candado y después mira si existe el transcript. Antes era al revés, y dos `open` simultáneos podían concluir los dos que la conversación era nueva.
- **Qué hay en el archivo de candado.** Al tomarlo se escribe el pid del propio `lithemux` (lo que hubiera de un proceso muerto se reemplaza al instante); cuando arranca el hijo, el suyo; al soltarlo, queda vacío. `holder()` ya no toma el `flock` para preguntar: lee el pid y comprueba que el proceso vive, así que consultar el estado nunca hace fallar un `open`. Costo: un pid reciclado tras una caída puede hacer que `status` diga «abierta» por error; `acquire` sigue siendo lo único que decide.

## D-04 · Qué notificaciones pasan a `waiting`

**Decisión.** `permission_prompt`, `elicitation_dialog` y `elicitation_url_dialog` → `waiting`. `idle_prompt` **no**.

**Porqué.** `idle_prompt` se dispara unos 60 s después de cualquier turno terminado sin que el usuario escriba. Tratarlo como espera dejaría todas las sesiones en `waiting`, y la regla de hibernación de la Fase 2 exige `idle`.

## D-05 · Orden de resolución de `claude` y filtro de envoltorios

**Contexto.** El plan resolvía con `$SHELL -lc 'command -v claude'`. Medido en la máquina de Jhon el 21-nov-2026: ese shell de login no interactivo no carga `~/.zshrc` y `path_helper` reordena el PATH, así que encuentra el cask de Homebrew (2.1.280, sin autoactualización) en vez del instalador nativo de `~/.local/bin` (2.1.330), que es el que Jhon usa. Además, dentro de cmux el PATH heredado trae un `claude` de `$TMPDIR/cmux-cli-shims/`.

**Decisión.**
1. El ajuste `claude_path`, si está definido y es ejecutable.
2. `$SHELL -lic 'command -v claude'`, con stdin en `/dev/null` y timeout de 3 s; la última línea que sea ruta absoluta y ejecutable.
3. `$SHELL -lc` como respaldo, con advertencia en `hook.log` y en la salida de `open`.

En 2 y 3 se descartan los candidatos bajo `$TMPDIR`, `/tmp`, `/private/tmp`, `/var/folders`, `/private/var/folders` o cuya ruta contenga `shims`. `claude_path` no pasa por ese filtro: es una elección explícita del usuario. Si `claude_path` está definido pero no es ejecutable, se sigue con el paso 2 y se advierte. *Reemplazado por D-63 (22-nov-2026): un `claude_path` que no sirve ya no cae al paso 2; el lanzamiento falla y lo dice.*

**Consecuencia.** Quien instale `claude` con un gestor de versiones basado en `shims` (asdf, mise) tendrá que fijar `claude_path`.

## D-06 · `lithemux config` con dos claves validadas

**Decisión.** `lithemux config get|set|unset <clave>` entra en la Fase 0. Claves: `claude_path` (ruta absoluta) y `context_language` (`es` o `en`). Cualquier otra se rechaza con la lista de las válidas.

**Porqué.** Sin este comando no había forma de fijar `claude_path` ni de pedir el contexto en español.

## D-07 · Slugs sin guion inicial ni final

**Decisión.** Además de `[a-z0-9-]`, un slug no puede empezar ni terminar en guion, y tiene un máximo de 48 caracteres.

**Porqué.** El slug termina en `claude -n <nombre>`; un `-foo` se leería como un flag.

## D-08 · `cat rm` conserva el tablero

**Decisión.** `lithemux cat rm` borra la categoría y sus sesiones de la base de datos, pero deja `board.md` en disco e imprime su ruta. Si la categoría se vuelve a crear, el tablero existente no se sobrescribe.

**Porqué.** El tablero es contenido escrito por la madre; borrarlo no se puede deshacer.

## D-09 · Telemetría y clientes HTTP: lista en `deny.toml` + guarda sobre `Cargo.lock`

**Contexto.** El plan pedía prohibir `sentry*`, `posthog*`, etc., pero `cargo-deny` no admite comodines en nombres de crate.

**Decisión.** `deny.toml` lista los crates concretos conocidos. Los prefijos se hacen cumplir con un test (`crates/core/tests/single_source_guards.rs`) que recorre `Cargo.lock` y falla si aparece un paquete con esos prefijos o un cliente HTTP. Reemplaza al script sobre `cargo tree` que se había acordado al principio: una sola fuente, y corre con `cargo test`.

**Pendiente para la Fase 1.** gpui trae clientes HTTP como dependencia. La guarda hoy mira todo el `Cargo.lock`; al entrar `crates/app` habrá que acotarla a `core`, `cli` y `hook`.

## D-10 · Capas como módulos privados; la puerta re-exporta nombres concretos

**Decisión.** En cada `modules/<dominio>/mod.rs` las capas se declaran privadas (`mod domain; mod application; mod ports; mod infrastructure;`). La puerta re-exporta, por nombre, la API de `application`, los tipos de `domain`, los traits de `ports` y los constructores de `infrastructure`.

**Porqué.** Con las capas privadas, el compilador ya impide que otro módulo o un binario importe el interior de un módulo. Los traits y los constructores tienen que salir por la puerta porque Rust no tiene contenedor de inyección: los binarios cablean a mano (`crates/cli/src/wiring.rs`) y los tests implementan puertos en memoria.

## D-11 · El tiempo entra a los casos de uso como parámetro

**Decisión.** Los casos de uso reciben `now: i64` en vez de depender de un puerto `Clock`. Los binarios pasan `platform::clock::system_clock::now_unix()`.

**Porqué.** Es la forma más simple de que el dominio y la aplicación sean deterministas en los tests, sin un trait más que cablear.

## D-12 · Toolchain de Rust instalado por Homebrew

**Contexto.** La máquina no tenía Rust.

**Decisión.** `brew install rustup hyperfine cargo-deny` y `rustup default stable`. No se tocó `~/.zshrc`. Como `rustup` de Homebrew es keg-only, `cargo` no queda en el PATH: hay que anteponer `/opt/homebrew/opt/rustup/bin`. El pre-commit lo busca ahí por su cuenta.

Versiones: rustup 1.29.3, rustc/cargo 1.100.0 (fijado en `rust-toolchain.toml`), cargo-deny 0.21.0, hyperfine 2.0.0.

## D-13 · Guarda: ningún test corre un shell real ni el `claude` real

**Contexto.** Durante la Fase 0 un test de la CLI usó `/bin/sh` como `SHELL` con un `PATH` mínimo. El `sh` de login reconstruyó el PATH desde `/etc/paths.d`, encontró el `claude` de Homebrew y lo ejecutó. Salió con error por falta de entrada, sin llamar a la API ni tocar nada fuera del directorio temporal, pero es justo lo que la regla «ningún test ejecuta el `claude` real» prohíbe. Se corrigió con `tests/fakes/fake-shell`.

**Decisión.** No va como regla `H-001` del lint de hallazgos, porque no llegó a un commit. Va como guarda de fuente única en `crates/core/tests/single_source_guards.rs` (lógica en `tests/guards/real_programs.rs`), que revisa todo el código de test (`tests/` y las carpetas `test/` de `src/`) y falla si:

| Regla | Qué marca |
|---|---|
| `real-shell` | cualquier mención de `/bin/sh`, `/bin/zsh` o `/bin/bash`, aunque sea como dato |
| `shell-env` | una línea que define o lee `"SHELL"` sin apuntar a un fake |
| `real-claude` | en un archivo que puede lanzar procesos (`Command`, `cargo_bin`, `LoginShellProbe`, `TerminalSessionRunner`, `.spawn(`, `.output(`), una ruta que termina en `/claude` o el programa `"claude"` |

Tiene fixtures `good` y `bad` en `tests/guard-fixtures/real-programs/`: el `bad` reproduce el caso original y cada archivo dispara exactamente la regla que lleva en el nombre.

**Ampliación (Fase 1, auditoría).** La guarda no veía un shell nombrado sin ruta. Regla nueva `shell-by-name`: en un archivo de test que puede lanzar procesos (ahora también cuentan `ShellCommand` y `TerminalSession`), marca un literal cuyo programa sea `zsh`, `bash`, `sh` o `fish`, con ruta o sin ella, o que los lance con `env` (`/usr/bin/env bash -l`). No marca nada que lleve `fake` en la ruta, ni la palabra dentro de una frase. Además, el soporte de los tests de `crates/app` arranca los fakes con el entorno vacío y un `PATH` que solo tiene la carpeta de fakes, `/usr/bin` y `/bin`.

**Consecuencia.** En los tests con puertos en memoria, las rutas de `claude` siguen permitidas como datos (no pueden lanzar nada); el shell de ejemplo pasó a ser `/fake/zsh`. Los únicos programas que un test puede ejecutar son `tests/fakes/fake-claude` y `tests/fakes/fake-shell`.

## D-14 · gpui: `rev` fijado y `runtime_shaders`

**Fecha:** 2026-11-21 (Fase 1).

**Contexto.** El plan pide gpui como dependencia git fijada a un `rev` del repo de Zed. Esta máquina solo tiene CommandLineTools: `xcrun -f metal` falla, así que los shaders no se pueden compilar al construir.

**Decisión.**

- `rev = d01b134cddf5e4f71964deb2d6f81cdb38fcf1e7`, que es el tag **`v1.29.3`** de Zed (2026-11-20), la última versión estable publicada ese día. Se eligió un tag estable y no la punta de `main` porque es código que ya salió a usuarios y porque un tag se puede volver a encontrar.
- En ese `rev` gpui está partido en dos crates que hay que declarar: `gpui` (0.2.2) y `gpui_platform`, que trae la plataforma (`gpui_platform::application()`).
- `default-features = false` en ambos, para no arrastrar Wayland ni X11.
- Feature **`font-kit`** en `gpui_platform`: es el que le da a macOS su sistema de texto real (ver la corrección de abajo).
- Feature **`runtime_shaders`** en `gpui_platform`: compila los shaders de Metal al arrancar la app, con lo que no hace falta Xcode. Comprobado: la app abre su ventana en esta máquina.
- `alacritty_terminal` 0.26 y `portable-pty` 0.9 desde crates.io, como dice el plan.

**Corrección tras la prueba manual (2026-11-21).** La primera versión dejó fuera `font-kit` a propósito, creyendo que era una dependencia opcional. No lo es: sin ese feature `gpui_macos` usa `NoopTextSystem`, que no conoce ninguna fuente y rasteriza cada glifo a cero bytes. La app pintaba fondos, bordes y cursor, y ningún texto. gpui lo avisa con `log::warn!`, pero la app no instala un registrador y el aviso se perdió. Jhon lo vio en la prueba 1.

- Se activó `font-kit`. Trae `zed-font-kit` (el fork de Zed, MIT/Apache-2.0) desde git, que entra en `allow-git` de `deny.toml` (D-15). No añade crates de red: `Cargo.lock` no cambió, porque cargo ya lo tenía bloqueado.
- `lithemux-app --check-text` comprueba sin ventana que la fuente del terminal existe y que un glifo se rasteriza a píxeles no vacíos. Un test de integración ejecuta el binario con esa opción, y uno unitario comprueba que la sonda rechaza `NoopTextSystem`.
- Los errores de pintado de texto ya no se descartan: el primero de cada proceso sale por stderr. Al arrancar, la app avisa por stderr si el sistema de texto no tiene fuentes.

**Consecuencia.** La primera compilación en limpio tarda unos 5 minutos en debug. `Cargo.lock` pasa a 620 paquetes, porque cargo bloquea también los de Linux, Windows y web; en macOS se compilan 380.

## D-15 · `cargo deny` con gpui: objetivos, fuente git y licencias

**Contexto.** Con gpui en el árbol, `cargo deny check` fallaba en tres frentes: fuentes git, licencias y avisos de crates sin mantenimiento.

**Decisión.**

- **Objetivos.** `deny.toml` evalúa solo `aarch64-apple-darwin` y `x86_64-apple-darwin`, que es lo que lithemux compila hoy. Sin esto fallaba por crates de Linux (`zbus`, `oo7`, `wgpu`) que aquí no se compilan. Cuando llegue Windows (Fase 4) hay que añadir su objetivo y revisar de nuevo.
- **Fuente git.** Se permite una sola, nominal: `https://github.com/zed-industries/zed`. Las otras fuentes git del `Cargo.lock` (`wgpu`, `font-kit`, `oo7`) quedan fuera del grafo de macOS y siguen prohibidas.
- **Licencias.** Se añaden `BSD-2-Clause` (`arrayref`) y `BSD-3-Clause` (`exr`, `lebe`, `tiny-skia`, `tiny-skia-path`), permisivas. **No hay ningún crate GPL ni AGPL en el árbol**; los crates de Zed que se usan (`gpui`, `gpui_platform`, `gpui_macos`, `gpui_apple`, `http_client`, `collections`, `sum_tree`...) son Apache-2.0.
- **Avisos.** Se ignoran tres, uno por uno y con motivo en `deny.toml`. Son avisos de «sin mantenimiento», no vulnerabilidades, de crates que gpui usa en ese `rev`: `ttf-parser` (RUSTSEC-2026-0192), `rustybuzz` (RUSTSEC-2026-0206) y `chrono` (RUSTSEC-2026-0543).

Cada aviso ignorado lleva fecha de revisión en `deny.toml` (2027-02-21) y se revisa antes si cambia el `rev` de gpui.

**Consecuencia.** La lista de `bans` sigue pasando. Tras la auditoría se amplió, en `deny.toml` y en la guarda de `Cargo.lock`, con `tungstenite`, `rustls`, `native-tls` y los crates de telemetría y red de Zed que quedan a una dependencia git de distancia: `telemetry`, `telemetry_events`, `reqwest_client` y `client`.

**Añadido tras la prueba manual.** `allow-git` incluye también `https://github.com/zed-industries/font-kit`, el fork de font-kit que usa `gpui_apple` con el feature `font-kit` (D-14). Es el único crate de esa fuente.

## D-16 · Cero red con gpui en el árbol

**Contexto.** Se esperaba que gpui trajera clientes HTTP de forma transitiva.

**Lo que se encontró.** La guarda de `Cargo.lock` (D-09) **pasa sin cambios**: no entra `reqwest`, `hyper`, `ureq`, `h2` ni ningún SDK de telemetría. En el grafo que se compila para macOS, lo relacionado con red es:

| Crate | Por qué entra | Qué es |
|---|---|---|
| `http`, `http-body`, `bytes`, `url` | `gpui` → `http_client` (crate de Zed) | Solo tipos y un trait de cliente; no trae transporte. lithemux no registra ningún cliente |
| `polling` | `alacritty_terminal` | `kqueue` para su propio bucle de PTY, que no se usa (el PTY es de `portable-pty`) |

`Cargo.lock` nombra además `tokio`, `socket2`, `async-net`, `zbus` y parecidos: pertenecen a otras plataformas o a features opcionales de gpui (por ejemplo `hot-reload`) que no están activas, y no se compilan.

**Decisión.** No hizo falta acotar la guarda ni lista de permitidos. Se añade una comprobación en tiempo de ejecución al cierre de cada fase con interfaz: con la app abierta y dos terminales, `lsof -nP -i -a -p <pid>` no debe listar nada. En la Fase 1 no lista nada.

**Riesgo.** La guarda sigue siendo global sobre `Cargo.lock`. Si una versión futura de gpui activa un cliente HTTP por defecto, saltará, y ahí sí habrá que decidir crate por crate.

## D-17 · Codificación de teclas del terminal

**Decisión.**

- Secuencias clásicas de xterm. El protocolo de teclado de kitty queda apagado (`kitty_keyboard: false`): implementarlo entero no cabe en el spike.
- **`shift+enter` envía `ESC` + `CR`**, lo mismo que `option+enter`, que Claude Code interpreta como línea nueva en cualquier terminal.
- **`option` + tecla de carácter es texto, no prefijo meta.** En el teclado español `option` escribe `@`, `#`, `[`, `]`, `{`, `}` y `~`; tratarlo como meta los rompería. Solo `option` con flechas, borrar y enter tiene secuencia propia.
- El texto nunca pasa por la tabla de teclas: llega por el método de entrada del sistema (`NSTextInputClient`, vía `EntityInputHandler` de gpui). Así funcionan las teclas muertas, el menú de acentos al mantener una vocal y los IME.
- El menú de acentos sustituye una letra que ya se envió al programa: se manda un borrado (`DEL`) por cada carácter reemplazado y luego el texto nuevo.
- `cmd+c` y `cmd+v` son copiar y pegar; `cmd+←`, `cmd+→` y `cmd+borrar` se traducen a inicio de línea, fin de línea y borrar línea.

**Lo que cuesta.**

- **`option` como texto anula los atajos meta de Claude Code**, como `option+p` y `option+t`: la tecla escribe el carácter de la distribución (`π`, `†`) en vez de mandar `ESC` + letra. Queda como ajuste para la Fase 2 («option como meta»), igual que en Terminal.app e iTerm2.
- **`shift+enter` como `ESC` + `CR` sale del modo inserción en vim** y en cualquier programa donde `ESC` signifique algo: ahí se comporta como `esc` seguido de enter. La salida limpia es el protocolo de teclado de kitty, que queda fuera del spike.
- **El `DEL` del menú de acentos borra un carácter real si el programa no insertó la letra.** lithemux no sabe qué hizo el programa con la `a`; si la ignoró o la usó como comando (por ejemplo en el modo normal de vim), el borrado se lleva lo que hubiera antes del cursor.
- En el pegado entre corchetes se quitan del texto `ESC`, el CSI de un byte (U+009B) y `ctrl+c`. Un texto que los contenga a propósito llega sin ellos.

## D-18 · Forma del `TerminalView`

**Decisión.** `crates/app/src/terminal_view/`, con la vista, el estado y la entrada en archivos separados:

| Archivo | Responsabilidad |
|---|---|
| `view.rs` | entidad de gpui: foco, teclado, ratón, rueda, portapapeles |
| `ime.rs` | la vista como cliente de entrada de texto |
| `paint.rs` | dibuja la grilla con primitivas de gpui |
| `session.rs` | la sesión: lo que la vista le pide a un terminal en marcha |
| `emulator.rs` | grilla (`alacritty_terminal::Term`), analizador de secuencias y respuestas al programa |
| `pump.rs` | hilos que mueven bytes entre el PTY y el emulador |
| `grid.rs` | foto de la grilla ya resuelta a colores y agrupada en tramos; sin tipos de gpui |
| `pty.rs` | proceso y pseudo-terminal (`portable-pty`) |
| `keys.rs`, `paste.rs`, `composition.rs` | teclas, pegado y composición a bytes; puros |
| `palette.rs` | colores del terminal a RGB |

- La vista recibe una sesión ya arrancada, así que crearla no puede fallar y la sesión se prueba sin gpui.
- **El programa siempre arranca en un directorio que existe** (añadido en la §2.0): el de la sesión si existe; si no, `HOME` si existe; si no, `/`. `portable-pty`, dejado a su aire, usa `HOME` sin comprobarlo, y un `HOME` inexistente impedía arrancar el terminal con un error que nombraba al programa.
- Un hilo lee el PTY y alimenta el emulador; otro escribe. La vista nunca bloquea en E/S. El candado del emulador es el `FairMutex` de alacritty, para que el hilo lector no deje sin turno al de la interfaz cuando hay mucha salida.
- No hay repintado periódico: la vista solo se redibuja cuando llega salida o entrada. El cursor no parpadea.
- No se leyó el `terminal_view` ni el crate `terminal` de Zed (GPL); solo los ejemplos y el código de `gpui`, que son Apache-2.0.

**Cambios tras la auditoría de la Fase 1.**

- **Actualización sincronizada sin cerrar.** Un tercer hilo espera el plazo (150 ms) y muestra lo retenido si el programa se queda callado o muere. La auditoría proponía leer el PTY con `poll`; no se hizo así porque `poll` sobre el descriptor de `portable-pty` exige `unsafe`, y el workspace lo prohíbe. El efecto es el mismo y el analizador pasó a vivir bajo el mismo candado que la grilla.
- **Cierre.** Al soltar la sesión se manda `SIGHUP` al grupo de procesos del hijo y, si a los 200 ms no terminó, `SIGKILL` al grupo. Si el hijo ya fue recogido no se manda nada, porque su pid puede ser de otro proceso. Queda una ventana de microsegundos entre que `wait` devuelve y se anota la marca.
- **Historial:** 5.000 líneas por terminal (antes 10.000, el valor por defecto). Será configurable en la Fase 2.
- **Mínimo de 2 columnas** en `TerminalSession`: con 1 columna y un carácter ancho, la reacomodación de alacritty no termina y consume memoria sin límite.
- **Cursor oculto:** la foto guarda siempre la posición y aparte si se ve, para que el menú de acentos y el texto en composición salgan en su sitio.
- **Consultas de color** (OSC 4, 10, 11): se responden con el color que el programa haya fijado y, si no fijó ninguno, con la paleta.
- La sesión expone `paste`, `press` y `report_focus`, que aplican el modo que pidió el programa, para que se puedan probar de punta a punta sin gpui.

## D-19 · La prueba de fronteras reconoce la puerta de una funcionalidad de la app

**Contexto.** La regla `no-barrels` solo dejaba re-exportar nombres en `modules/<módulo>/mod.rs`. CLAUDE.md dice que la app se organiza por funcionalidad en `crates/app/src/<feature>/`, y el `mod.rs` de `terminal_view` necesita exponer `TerminalView`, `TerminalSession` y sus tipos.

**Decisión.** `app/src/<feature>/mod.rs` (un solo nivel bajo `app/src/`) cuenta como puerta y puede re-exportar nombres concretos. Los `mod.rs` más adentro siguen pudiendo solo declarar submódulos, y los `pub use x::*` siguen prohibidos en todas partes. Fixtures nuevos: `good/app/src/terminal_view/` y `bad/app/src/terminal_view/no_barrels_inner/`.

**Corrección tras la auditoría.** La primera versión buscaba `app/src/` en cualquier parte de la ruta, así que aceptaba `crates/tauri-app/src/...` y un `app/src/` anidado dentro de otro crate. Ahora la ruta, relativa a `crates/`, tiene que empezar por `app/src/`. Hay un fixture `bad` para cada caso y un test que los nombra.

## D-20 · Sexto evento del hook: `PostToolUse`

**Fecha:** 2026-11-21 (§2.0, bug 4).

**Contexto.** Una sesión que pedía un permiso pasaba a `waiting` y se quedaba ahí hasta el `Stop`, aunque el usuario ya hubiera aprobado y Claude siguiera trabajando.

**Decisión.** Se agrega `PostToolUse` → `lithemux-hook post-tool-use`, con timeout de 2 s. Tiene una sola transición: `waiting` → `working`. Con cualquier otro estado no escribe nada, ni siquiera la actividad.

- **Síncrono, no `async`.** Con `async` el hook de una herramienta podría terminar después de una notificación posterior y pisar un `waiting` legítimo. Síncrono, el orden de los eventos es el de Claude Code. No comprobé si `async` está documentado en la v2.1.330, porque no se iba a usar.
- **Costo medido** (hyperfine, 500 corridas, binario de release, carga de 9 en la máquina): `post-tool-use` p95 = 9,6 ms; los otros cinco eventos, entre 9,3 y 10,5 ms. La meta es 20 ms. Se paga en cada herramienta que Claude ejecuta.
- **Límites.**
  - Si el usuario **niega** el permiso a mano no hay ningún evento: la documentación dice que `PermissionDenied` solo se dispara en modo automático. La sesión sigue en `waiting` hasta el `Stop`.
  - Con herramientas en paralelo, una que termina puede pasar la sesión a `working` mientras otra todavía espera permiso.

**Añadido tras la auditoría: séptimo evento, `PostToolUseFailure`.** `PostToolUse` solo se dispara si la herramienta termina bien. Si falla después de aprobada, la sesión se quedaba en `waiting`. `PostToolUseFailure` está documentado en code.claude.com/docs/en/hooks («Runs when a tool that started executing fails») y entra con la misma transición y el mismo timeout. La página no da versión mínima. De paso verifiqué que `async` sí está documentado para hooks de tipo `command`; se mantiene síncrono por lo dicho arriba.

## D-21 · `SessionStart` con `source=compact` no cambia el estado

**Fecha:** 2026-11-21 (§2.0, bug 3).

**Decisión.** Una compactación ocurre en mitad de un turno. Con `compact` el hook solo actualiza `last_activity_at`, sigue la conversación si cambió el id y devuelve el contexto. No toca `state`, así que ni `working` ni `waiting` se pierden.

## D-22 · Marcadores de sesión que no se heredan

**Fecha:** 2026-11-21 (§2.0, punto 19).

**Contexto.** La app se lanzó desde una sesión de Claude Code dentro de cmux. El `claude` de adentro heredó `CLAUDE_CODE_CHILD_SESSION`, se creyó anidado y no guardó el transcript. La documentación lo describe: un `claude` interactivo iniciado así queda excluido de `--resume` y del historial.

**Decisión.** Una sola lista, en `core::platform::process::session_markers`, que usan el lanzador de `core`, sus sondas y la app. Todo proceso que lithemux arranca hereda el entorno menos estos nombres:

| Origen | Variables |
|---|---|
| Documentadas como «las pone Claude Code» (code.claude.com/docs/en/env-vars) | `CLAUDECODE`, `CLAUDE_CODE_CHILD_SESSION`, `CLAUDE_CODE_SESSION_ID`, `CLAUDE_CODE_BRIDGE_SESSION_ID`, `CLAUDE_CODE_MESSAGING_SOCKET`, `CLAUDE_CODE_MESSAGING_TOKEN`, `CLAUDE_PID`, `CLAUDE_EFFORT`, `CLAUDE_JOB_DIR` |
| Vistas en el entorno real de una sesión de la v2.1.330, sin documentar | `CLAUDE_CODE_ENTRYPOINT`, `CLAUDE_CODE_EXECPATH`, `CLAUDE_CODE_SESSION_ATTENDED`, `CLAUDE_CODE_CHILD_NOTES_DIR` |
| Nombrada en el plan; no la vi en esta máquina ni en la documentación | `CLAUDE_CODE_SSE_PORT` |
| Vista en el entorno real; la encontró la auditoría | `AI_AGENT` |
| Vista en el entorno real de una sesión de diciembre de 2026, sin documentar (3F-e): Claude Code la exporta a sus hijos y hacía fallar un test de `core` corrido desde esa sesión | `CLAUDE_CODE_STARTER_READS_FOLDER_SETTINGS` |
| cmux | todo lo que empiece por `CMUX_` (vi 28 variables distintas en una pestaña) |

**Añadido tras la auditoría: lo que no es un simple nombre.** La lista dejó de ser un filtro de nombres y pasó a ser una limpieza del entorno (`without_session_markers`), siempre en el mismo archivo:

| Caso | Qué se hace |
|---|---|
| `GIT_EDITOR`, `COREPACK_ENABLE_AUTO_PIN`, `NoDefaultCurrentDirectoryInExePath` | Se quitan **solo si `CLAUDECODE` venía en el entorno del padre**. Claude Code las pisa para sus herramientas; fuera de él son del usuario. Con `GIT_EDITOR=true` heredado, un `git commit` sin `-m` en una sesión shell aborta |
| `NODE_OPTIONS` | Se le quita solo la opción que carga el script de cmux (`--require=<ruta>`, `--require <ruta>` o `-r <ruta>` con `cmux-claude-node-options`). El resto del valor se conserva; si no queda nada, se quita la variable |
| `PATH` | Se le quitan las entradas que tengan una carpeta llamada `cmux-cli-shims` y la carpeta `bin` del bundle de cmux, identificada por su ruta (`…/cmux.app/Contents/Resources/bin`) y no por lo que contiene. Esa carpeta trae un `open` que taparía al de macOS. El resto conserva su orden |

Lo de cmux estaba previsto para la §2.1 y se adelantó para dejar la lista completa en un solo cambio.

**Lo que no se quita.**

- La configuración que el usuario fija a propósito: `CLAUDE_CONFIG_DIR`, `CLAUDE_CODE_MAX_OUTPUT_TOKENS`, `CLAUDE_CODE_SUBAGENT_MODEL`, `ANTHROPIC_*` y el resto. La lista es de nombres exactos, no del prefijo `CLAUDE_`, justamente para no llevarse estas.
- `CLAUDE_ENV_FILE`, `CLAUDE_CODE_REMOTE*`, `TRACEPARENT` y `CLAUDE_CODE_SAFE_MODE`: la documentación las describe como configuración o como propias de sesiones en la nube, no como marca de anidamiento.
- `GHOSTTY_*` y `TERMINFO`, que deja el terminal desde el que se lanzó la app. No rompen el transcript. `TERM`, `COLORTERM` y `TERM_PROGRAM` sí los fija la app. Queda anotado como posible ajuste si la integración de shell de Ghostty se activa donde no debe.

**Cómo se sostiene.**

- **El constructor filtrado devuelve un envoltorio** (`CleanCommand`), no un `Command`. No tiene `envs` ni `env_clear`, y su `env(clave, valor)` descarta en silencio las claves marcadoras. Antes, `command_without_session_markers(x).envs(std::env::vars_os())` devolvía todos los marcadores sin nombrar nada prohibido.

- La documentación no ofrece una forma de limpiar el marcador heredado; su remedio es `CLAUDE_CODE_FORCE_SESSION_PERSISTENCE=1`. No se usa: quitar la causa cubre también las demás marcas (mensajería, pid, id de sesión) y no depende de una variable más.
- Regla `H-001` del lint de hallazgos: en `crates/*/src` solo dos archivos pueden construir un proceso, y los dos aplican el filtro.
- Una versión nueva de Claude Code puede añadir marcadores. La lista se revisa al subir de versión.

## D-23 · Captura de la salida de un comando con plazo

**Fecha:** 2026-11-21 (§2.0, bug 1).

**Decisión.** `stdout_within` lanza el comando en su propia sesión y grupo de procesos, lee su salida sin bloquear y mata el grupo entero cuando el comando termina o cuando vence el plazo. (Estado final; las dos correcciones de abajo cuentan cómo se llegó.)

**Desviación del plan.** El plan pedía devolver `None` siempre que algo retuviera la salida. Se devuelve `None` solo si el comando no termina a tiempo o falla. Si el comando **ya terminó bien**, su salida está completa aunque un proceso que dejó en segundo plano siga con la tubería abierta. Motivo: un `.zshrc` que arranca algo con `&` es común, y con `None` `lithemux` no encontraría `claude` nunca en esas máquinas.

**Corrección del mismo día (TTY).** La primera versión ponía al comando en su propio grupo con `process_group(0)`. Con una terminal de verdad eso lo rompía todo: ver D-27.

**Corrección tras la auditoría (M1).** La primera versión leía en un hilo y, al salir el comando, esperaba 200 ms por si la tubería cerraba. En esa ventana un trabajo en segundo plano del perfil pudo escribir `/bin/ls`, y `lithemux` lo tomó por `claude`. Ahora no hay hilo ni espera: la tubería se lee sin bloquear mientras el comando corre y una última vez cuando sale. Lo que llegue después no se lee. Con eso desaparece también el hilo lector que quedaba bloqueado.

**Corrección tras la auditoría del delta: la respuesta va entre marcas.** Leer solo hasta que el shell sale no bastaba: un trabajo del perfil podía escribir una ruta justo mientras el shell respondía, y la auditoría vio a `doctor` elegir `/bin/ls` 11 veces de 30. Ahora la sonda envuelve el script entre dos líneas con una marca aleatoria (`printf '\n<marca>\n'; <script>; printf '\n<marca>\n'`) y solo cuenta lo que hay entre ellas. Lo que el perfil imprime antes, lo que un gancho de salida imprime después y casi todo lo que escribe un trabajo quedan fuera. Queda una ventana de microsegundos, la de la ejecución del propio script; para eso está la regla del nombre de D-28.

**Límite.** Un shell con control de trabajos pone cada trabajo en segundo plano en su propio grupo, así que `killpg` no lo alcanza. Ese proceso sigue vivo: es del usuario, y su perfil lo arrancó a propósito.

## D-24 · Guardas más estrictas

**Fecha:** 2026-11-21 (§2.0, puntos 11 y 12).

**Reescritas tras la auditoría.** Las tres guardas nuevas del bloque eran de texto y la auditoría las esquivó con casos realistas: una macro, un alias, un `super::super::`, un espacio. Por decisión de la planificadora leen ahora el código de verdad:

- **Tokens** (`proc-macro2`, en `tests/guards/tokens.rs`): el código como lista plana de identificadores, literales y `::`. Ni los espacios, ni los comentarios, ni el contenido de un string engañan, y se ve el interior de las macros, que `syn` no analiza.
- **`syn`** donde hay que entender los `use`: alias, grupos anidados, globs.

`syn` y `proc-macro2` son dependencias de desarrollo de `core`. Ya estaban en `Cargo.lock` (las traen las macros de otros crates), así que la guarda de `Cargo.lock` y `cargo deny` no cambian.

| Guarda | Regla ahora |
|---|---|
| `real_programs` · `workspace-binary` | Los binarios del workspace solo se obtienen en archivos llamados `sandbox.rs` (uno por crate de tests). Fuera de ellos no puede aparecer un identificador que empiece por `cargo_bin` (función o macro), ni un literal con `CARGO_BIN_EXE_`, ni una ruta a `target/debug` o `target/release` |
| `real_programs` · `inherited-env` | Dentro de un `sandbox.rs`, cada binario necesita su propio `env_clear()` |
| `real_programs` · `machine-env` | Ningún test lee el entorno real de la máquina con `env::vars()` ni `var("PATH")`, `var("HOME")` o `var("TMPDIR")`: es la forma de devolverle la máquina a un entorno limpio |
| `arch_boundaries` · `domain-purity` | En un `domain/`, toda ruta hacia `crate::modules`, escrita como sea (import directo, del módulo entero, con alias, con `super::`, dentro de una macro), tiene que acabar en un tipo que la puerta exponga con `pub use domain::…`. Vale también para la puerta del **propio** módulo. Un archivo de `domain/` no puede re-exportar nada de fuera de su propio dominio |
| Procesos (`H-001`) | Fuera de tres archivos, el código de producción no puede ni nombrar `Command` ni `CommandBuilder`. Para que la regla sea así de simple, el enum de la CLI pasó a llamarse `CliCommand` |

Los fixtures `bad` nuevos son los casos de la auditoría, uno por archivo. La regla de dominio ya no pierde los `pub use domain::{a::A, b::B}` anidados, que antes solo registraban el último.

**Ajustes tras la auditoría del delta, con el criterio de `CLAUDE.md`** (las guardas protegen contra errores honestos, no contra la evasión deliberada):

- `machine-env` marca también `env!` y `option_env!` de una variable que no sea de cargo ni de lithemux (el `PATH` de quien compiló es un error natural), cualquier `vars()` sea cual sea el alias de `std::env`, y `var(…)` con cualquier argumento que no sea un literal `LITHEMUX_…` o `CARGO_…`.
- `workspace-binary` marca `current_exe` fuera de `sandbox.rs`.
- `inherited-env`: el `env_clear` tiene que estar en el mismo bloque (el cuerpo de la función) que obtiene el binario, después de él. Uno por binario.
- La regla de dominio marca `use crate::modules::*;`.
- Todas normalizan `r#nombre`. La de procesos y `H-002` revisan todos los archivos bajo `src/`, no solo los `.rs`; lo que no es Rust se revisa por palabras.

**Fuera de alcance, a propósito.** Solo existen para esquivar, y nadie los escribe de buena fe:

- `extern crate self as otro` para llegar a `crate::modules` por otro nombre;
- `concat!` para armar `CARGO_BIN_EXE_` o un nombre de variable por trozos;
- una macro `#[macro_export]` definida en otra capa que construya la ruta prohibida;
- `include!` o `#[path]` hacia un archivo que no sea `.rs`, salvo en la guarda de procesos y en `H-002`, donde revisar todo `src/` era barato.

**Límites que quedan.**

- La regla de dominio resuelve alias dentro de un archivo. Un nombre que llegue re-exportado desde *otro* archivo que no sea una puerta no se sigue.
- `machine-env` mira tres variables concretas y `vars()`. Otra variable real leída a mano no se detecta.

## D-25 · Contexto de `SessionStart`: texto del usuario en una línea y tope duro

**Fecha:** 2026-11-21 (§2.0, bug 8).

**Decisión.** Todo texto que viene del usuario se aplana a una línea antes de entrar al contexto: el nombre de la categoría (máximo 80 caracteres), la carpeta raíz y la ruta del tablero (240) y el rol (160, como antes). **Corrección tras la auditoría (M6).** La primera versión añadía un corte final como red. Con los topes por campo esa rama era inalcanzable, así que se quitó. En su lugar hay un test con todos los campos en su máximo y más sesiones de las que caben, que demuestra que el texto entra.

## D-26 · La comprobación del directorio de datos vive en `platform`

**Fecha:** 2026-11-21 (§2.0, punto 15).

**Desviación del plan.** El plan pedía mover la E/S de `doctor` a casos de uso de `core`. La prueba en seco del hook es ahora el caso de uso `inspect_hook` (módulo `launch`, con su puerto `HookProbe`), y la resolución de carpetas es `locate_directory` (módulo `category`, puerto `Directories`). La prueba de escritura del directorio de datos quedó como `Home::check_writable` en `platform/paths`: no tiene regla de negocio ni pertenece a ninguno de los seis módulos, y crear un módulo para una sola comprobación no cuenta nada del dominio. La CLI ya no hace E/S propia en ninguno de los tres casos.

## D-27 · La sonda del shell corre sin terminal: el único `unsafe` del workspace

**Fecha:** 2026-11-21 (§2.0, regresión del bug 1 encontrada por la planificadora).

**Qué pasó.** El arreglo del bug 1 puso a la sonda `$SHELL -lic` en su propio grupo de procesos para poder matarla con lo que dejara atrás. Sin terminal funciona. Con una terminal de verdad, que es el uso real, ese grupo queda en segundo plano: el shell interactivo intenta tomar la terminal, el kernel lo detiene y la sonda agota sus 3 s. `lithemux` caía al shell no interactivo y abría `/opt/homebrew/bin/claude` 2.1.280 en vez de `~/.local/bin/claude` 2.1.330. Ningún test lo vio porque todos corrían sin terminal. **Fue un error mío.**

**Decisión.** La sonda arranca en una sesión nueva (`setsid`), sin terminal que la controle. No tiene nada que tomar, así que no se detiene, y sigue liderando su grupo, de modo que `killpg` funciona igual. Solo afecta a los comandos cortos que se capturan (`stdout_within`); el `claude` interactivo sigue heredando la terminal.

**El `unsafe`.** En Rust estable, hacer algo en el hijo entre `fork` y `exec` solo se puede con `CommandExt::pre_exec`, que es `unsafe`. `CommandExt::setsid` existe pero es inestable (rust-lang/rust#105376).

- Vive en una función de cinco líneas, `detach_from_terminal`, en `crates/core/src/platform/process/detached.rs`. El cierre hace una sola llamada al sistema, `setsid`, que es segura entre `fork` y `exec`; no reserva memoria ni toma candados.
- `unsafe_code = "forbid"` no admite excepciones, así que `core` pasó a `deny` con un `#[allow(unsafe_code)]` en esa función. `cli`, `hook` y `app` siguen en `forbid`.
- Regla `H-002`: la palabra `unsafe` no puede aparecer en `crates/*/src` fuera de ese archivo.
- **Cargo no deja heredar los lints del workspace y sobrescribir uno solo:** `[lints] workspace = true` es todo o nada. Por eso `core` repite la tabla. Para que la copia no se desvíe hay un test, `core_has_the_lints_of_the_workspace_except_for_unsafe_code`, que exige que los lints de Clippy de `core` sean exactamente los del workspace, que `unsafe_code` sea la única diferencia y que `cli`, `hook` y `app` sigan heredando.

**Alternativas descartadas.**

- *Un trampolín sin `unsafe`* (relanzar el propio binario, que llama a `rustix::process::setsid()` y hace `exec`). No tiene `unsafe`, pero la sonda vive en `core`, que es una biblioteca: dependería de qué binario la aloja, y bajo los tests ese binario es el arnés de pruebas. Más piezas y más formas de fallar que cinco líneas.
- *Ignorar `SIGTTOU`/`SIGTTIN`.* No sirve: un shell interactivo se detiene a sí mismo a propósito hasta estar en primer plano.
- *Darle a la sonda una PTY propia.* Mezcla stdout con stderr y añade secuencias de terminal a una salida que hay que analizar.
- *Depender de `perl` o `script` del sistema* para hacer el `setsid`. Frágil.

**Tests.** `on_a_terminal_test.rs` corre `doctor` y `open` dentro de una PTY real, con un shell falso (`fake-shell-interactive`) que cambia los ajustes de su terminal, como hace un shell interactivo. Antes del arreglo tardaban 9,0 s y 6,0 s; ahora menos de 1 s.

## D-28 · El último `claude` bueno se recuerda y va antes que el shell no interactivo

**Fecha:** 2026-11-21 (§2.0). Amplía D-05.

**Contexto.** Cuando la sonda interactiva fallaba, el respaldo (`$SHELL -lc`) encontraba un `claude` más viejo y lo abría con solo un aviso en el log. En la máquina de Jhon eso es pasar de la 2.1.330 a la 2.1.280.

**Decisión.** Orden nuevo:

1. `claude_path`, si es ejecutable.
2. El shell interactivo. Cuando acierta, la ruta se guarda en el ajuste interno `last_claude_path` (solo si cambió).
3. **Nuevo:** si el shell interactivo no responde, la ruta recordada, siempre que siga siendo ejecutable y no sea un envoltorio. Con aviso.
4. El shell no interactivo, con aviso.

- Se recuerda la **ruta**, no la versión: el instalador nativo se actualiza en su sitio, así que la misma ruta es siempre la versión al día. Comparar versiones obligaría a ejecutar `--version` en cada candidato durante el lanzamiento.
- `last_claude_path` no se puede cambiar con `lithemux config`: lo escribe el lanzador. Un `claude_path` fijado por el usuario no lo modifica.
- Efecto lateral: `doctor` también lo escribe, porque resuelve `claude` igual que un lanzamiento.
- Queda sin cubrir la primera vez: si la sonda interactiva falla y no hay nada recordado, se cae al paso 4 con su aviso.

**Añadido tras la auditoría del delta.**

- **Solo se acepta y se recuerda un archivo que se llame `claude`.** Vale para lo que encuentre cualquier shell y para la ruta recordada. No vale para `claude_path`, que es elección explícita del usuario. Una ruta envenenada como `/bin/ls` ya no puede elegirse ni quedar guardada.
- **`doctor` muestra lo recordado** en la línea `claude remembered`, y se borra con `lithemux config unset last_claude_path`. `config get` lo lee; `config set` lo rechaza: lo escribe el lanzador.
- **Recordar es de mejor esfuerzo.** Si la escritura falla (la base ocupada), el lanzamiento sigue.

## D-29 · Un presupuesto de espera compartido para las consultas al shell

**Fecha:** 2026-11-21 (auditoría de la §2.0, M2).

**Contexto.** Cada consulta al shell del usuario tenía su propio plazo de 3 s. Con un perfil que se cuelga, `open` tardaba 6 s (dos consultas) y `doctor` 9 s (tres).

**Decisión.** Un lanzamiento, o un `doctor`, dispone de **4 s en total** para esperar al shell (`ShellBudget`). Cada consulta sigue teniendo su tope de 3 s, pero nunca más de lo que queda. Sin saldo, el shell ya no se consulta.

**Corrección tras la auditoría del delta: se descuenta el tiempo transcurrido.** La primera versión descontaba lo concedido cuando no había respuesta, sin mirar el reloj. Un shell que fallaba en milisegundos le quitaba 3 s al respaldo, y `open` llegó a decir «could not find claude» con un perfil de 1,5 s. Además, una consulta lenta que sí respondía no descontaba nada, y `doctor` tardó 5,81 s.

- Ahora cada consulta, con respuesta o sin ella, descuenta `min(transcurrido, concedido)`.
- El reloj es del puerto (`ShellProbe::now`): el adaptador real usa el del sistema y el de los tests lo inventa, así que los casos de uso siguen sin depender del tiempo real.
- Con un perfil colgado: la consulta interactiva gasta 3 s y el respaldo recibe 1 s. `open` y `doctor` tardan 4 s.
- No cubre `claude --version`, que no pasa por el perfil del usuario y conserva sus plazos.

## D-30 · Las piezas del lanzamiento que comparten la CLI y la app

**Fecha:** 2026-11-21 (§2.1).

**Decisión.** `core::launch` expone el lanzamiento en piezas, y las dos lo usan igual:

- **`prepare_launch`** hace todo menos arrancar el proceso: busca la sesión, **toma el candado** y después decide el comando (`--resume` o `--session-id`, mirando el transcript ya con el candado puesto). Devuelve un `PreparedLaunch` con el plan y el candado dentro.
- **`PreparedLaunch`** suelta el candado cuando se destruye. Quien arranca el proceso lo conserva mientras el proceso viva, y le anota el pid con `started(pid)`.
- **El comando limpio.** La CLI usa `CleanCommand`; la app, que necesita un PTY, usa `child_env`, que limpia el entorno con la misma función (`without_session_markers`). Es una sola lista (D-22).
- **`open_session`** queda como lo que es: `prepare_launch` más el supervisor de la CLI (spawn y espera). El `runner` salió de `LaunchPorts` y es un parámetro suyo, porque la app no tiene ninguno.

La sesión shell se prepara sin candado, como antes.

**Comprobado.** Los tests de `open` no cambiaron de resultado: los de PTY, los de señales y los de D-03 siguen en verde.

**Lanzada desde el Dock** (lo normal desde la §2.2), la app recibe un entorno mínimo: `PATH=/usr/bin:/bin:/usr/sbin:/sbin`. Comprobado con `env -i` y ese entorno: la resolución de `claude` no depende de él, porque pregunta al shell de login interactivo, y encontró `~/.local/bin/claude` 2.1.330; un `zsh -lic` desde ahí reconstruye el `PATH` completo del usuario, así que las sesiones shell (`$SHELL -l` en un PTY) también. Sin `SHELL` en el entorno se usa `/bin/zsh`. No hace falta compensar nada.

## D-31 · Forma del `SessionHost`

**Fecha:** 2026-11-21 (§2.1).

**Decisión.** `crates/app/src/session_host/` no depende de gpui y se prueba sin ventana.

| Archivo | Qué contiene |
|---|---|
| `host.rs` | `SessionHost`: abre, cierra, sabe el estado y lee su buzón |
| `hosted.rs` | una sesión abierta aquí: su terminal y su `PreparedLaunch` |
| `mailbox.rs` | lo que los hilos de fondo le dejan dicho al host |
| `event_socket.rs` | `app.sock` |
| `instance_lock.rs` | `app.lock` |
| `config.rs`, `error.rs` | de dónde saca su entorno; sus errores |

- **Un solo hilo con buzón.** El host vive en el hilo de la interfaz. Los hilos de fondo (el del socket y el que espera a cada hijo) no tocan nada suyo: dejan un mensaje en un canal y avisan por otro. La interfaz espera ese aviso y llama a `process_pending()`. Así no hay estado compartido ni candados propios, y la base de datos se usa desde una sola conexión.
- **El terminal es compartido, no cedido.** El host guarda cada `TerminalSession` en un `Rc`; la vista recibe otro. Una sesión sin vista sigue viva y su emulador sigue leyendo; nadie consume sus avisos de repintado, así que no cuesta pintarla. `resize` pasó a tomar `&self`.
- **El estado no viaja.** Un mensaje del socket solo nombra la sesión. El host relee esa fila de la base de datos.
- **Fin del hijo.** El hilo que espera al hijo avisa. El host suelta el candado y, si es una sesión de Claude, escribe `ended` (respetando `hibernated`): normalmente ya lo hizo el hook `SessionEnd`, y esto cubre a un `claude` que murió sin avisar. El terminal se conserva. Volver a abrir pasa otra vez por `prepare_launch`.
- **Cierre.** `shut_down()`, que también corre al destruir el host, cuelga a todos los grupos, espera hasta 1,5 s a que desaparezcan (SIGHUP, 200 ms de gracia y SIGKILL, como en la Fase 1) y solo entonces suelta los candados.
- **«Abierta en otra terminal».** `open` devuelve `OpenElsewhere { pid }` y no lanza nada.

**Cambios tras la auditoría de la §2.1.** El host ya no espera nada salvo al salir (D-33), el candado lo suelta el hilo que espera al hijo, y las señales cierran en orden (D-34). Lo que sigue describe el estado final.

**Límites conocidos.**

- **`SIGKILL` a la app.** No se puede atrapar. El kernel cuelga a los hijos al cerrarse sus PTY y los candados se sueltan solos, pero un hijo que **ignore** SIGHUP sobrevive, y los estados de la base de datos quedan como estaban. Reconciliar al arrancar es de la §2.5.
- **Procesos que se van a su propia sesión** (`setsid`): salen del grupo y quedan fuera de alcance.
- **Reabrir justo después de cerrar.** La sesión sigue con candado hasta que su programa desaparece (hasta 200 ms, más si hay que matarlo). Si se pide abrirla en ese rato, la fase es «abierta en otra terminal», con el pid del propio hijo que se está yendo. La barra lateral de la §2.2 tendrá que tratarlo.
- **`status` de una sesión shell:** no tiene hooks ni candado, así que la CLI no puede saber que la app la tiene abierta.
- **Estado guardado viejo en la etiqueta.** Una sesión que se relanza muestra su último estado guardado (`ended`, por ejemplo) hasta que el hook `SessionStart` lo cambia. Con el `claude` falso, que no dispara hooks, se queda así.
- El `Rc` ata el host al hilo de la interfaz. Es deliberado.

## D-32 · Una sola instancia y el socket de eventos

**Fecha:** 2026-11-21 (§2.1).

- **`<home>/app.lock`** con `flock`, tomado antes de tocar el socket. Una segunda instancia termina con «lithemux is already running (pid N)» y código 1. El kernel lo suelta si la app muere.
- **`<home>/app.sock`**:
  - Si el archivo existe y alguien responde, la app no arranca (con el candado ya tomado solo puede ser otro programa). Si nadie responde, es resto de una caída y se borra.
  - Permisos 0600, puestos justo después de crearlo. Queda una ventana mínima entre el `bind` y el `chmod`; el home del usuario ya es privado.
  - Un hilo acepta conexiones y da a cada una un hilo corto, con **200 ms en total** para mandar su línea (hasta 1 KB), la reparta como la reparta. Así un cliente callado o lento no frena a los demás: con cinco callados y uno que goteaba un byte cada 150 ms, un evento tardaba 3,3 s; ahora menos de 150 ms. Lo malformado y lo que nombra una sesión desconocida se ignora.
  - Si `accept` falla (sin descriptores, por ejemplo) espera 50 ms antes de reintentar, en vez de girar en vacío.
  - Al cerrar, el archivo se borra.
- **Bug encontrado por los tests.** El hook escribe y cuelga al instante, a menudo antes de que la app acepte la conexión. En macOS no se puede poner un tiempo de espera de lectura en una conexión así, y la primera versión abandonaba el mensaje al fallar eso. Se perdían eventos. Ahora el fallo se ignora: lo enviado ya está esperando.
- **Límite del sistema.** La ruta de un socket Unix no puede pasar de unos 104 bytes. Con el home por defecto (`~/Library/Application Support/lithemux`) sobra; con un `LITHEMUX_HOME` muy largo la app no arranca y lo dice («path must be shorter than SUN_LEN»). El hook, en ese caso, simplemente no avisa.

## D-33 · El host no espera: abrir y cerrar en segundo plano

**Fecha:** 2026-11-21 (auditoría de la §2.1, I4 y punto 6).

**Contexto.** En la primera versión, `open` preparaba el lanzamiento en el hilo de la interfaz (hasta 3 s de sonda del shell y 2 s de `--version`), y `close` esperaba hasta 1,5 s. Con la barra lateral eso congelaría la ventana.

**Decisión.**

- **Abrir.** `open` solo busca la sesión en la base de datos y devuelve al instante. La sesión queda en fase `Opening` mientras un hilo, con su propia conexión, toma el candado y decide el comando. El resultado llega por el buzón; el host arranca entonces el PTY, que es rápido. Las fases son `Opening`, `Running`, `Ended`, `OpenElsewhere { pid }` y `Failed(motivo)`.
- **Cerrar.** `close` deja de mostrar la sesión, cuelga a su programa y vuelve. No espera.
- **El candado lo suelta el hilo que espera al hijo,** no el host: en cuanto no queda nada del grupo del programa. Antes se soltaba cuando la interfaz procesaba el aviso, o a los 1,5 s aunque el programa siguiera vivo.
- **Cada arranque tiene un número.** El aviso «terminó» lo lleva, y el host ignora el de un arranque anterior de la misma sesión.
- **`shut_down()` es lo único que espera,** hasta 3 s, y solo al salir de la app. También cierra el socket y borra su archivo, porque la app puede salir sin llegar a destruir el host.
- **El entorno de las sesiones sale de la configuración** (`HostConfig.environment`), no de `std::env` directamente. La app pasa el suyo; los tests, uno mínimo.

`PreparedLaunch` es de solo lectura (su plan no se puede cambiar una vez decidido con el candado) y `HeldSessionLock` es `Send`, para poder dárselo a ese hilo.

## D-34 · Las salidas de la app y el fin del grupo de procesos

**Fecha:** 2026-11-21 (auditoría de la §2.1, I1 e I2).

**Qué pasaba.** SIGTERM, SIGINT y SIGHUP mataban a la app sin cerrar nada. Un hijo que ignorase SIGHUP seguía vivo con el candado libre, y un `lithemux open` lanzaba un segundo `claude` sobre la misma conversación. SIGHUP es el caso cotidiano: cerrar la terminal desde la que se lanzó la app.

**Salidas de la app.**

| Cómo sale | Qué cierra las sesiones |
|---|---|
| SIGTERM, SIGINT, SIGHUP | `signal_hook` avisa al hilo de la interfaz, que llama a `shut_down()` y después a `quit` |
| cmd+q, cerrar la ventana, la petición de salida de macOS (la del Dock) | `on_app_quit` de gpui, que llama a `shut_down()` |
| SIGKILL, una caída | Nada. Es el límite de D-31 |

Las señales cierran por su cuenta y no a través de `on_app_quit` porque **gpui sin ventana no instala el delegado de la aplicación** y esos avisos no corren. Los tests del binario usan ese modo (`--no-window`), así que la ruta de las señales tenía que valer sin ventana.

**Fin del grupo de procesos** (en el PTY, vale para todo terminal):

- Al colgar: SIGHUP al grupo y, si el programa no ha muerto tras 200 ms, SIGKILL al grupo.
- **Cuando el programa termina, por lo que sea,** el hilo que lo esperaba mira si queda alguien en su grupo. Si queda: SIGHUP, 200 ms y SIGKILL, y espera hasta 1 s a que el grupo quede vacío. Antes, un hijo terco de un `claude` que moría (o que salía solo) se quedaba vivo.
- Una sesión está «ida» solo cuando su grupo está vacío, y es entonces cuando se suelta el candado.

**Costo aceptado.** Lo que un programa deje en su grupo muere con él. Un shell interactivo pone sus trabajos en segundo plano en grupos propios, así que esos no se tocan.

**Comprobado a mano con ventana y dos hijos que ignoran SIGHUP:** con SIGHUP a la app y con la petición de salida del sistema, la app se va, los hijos mueren, el socket se borra y `status` dice `closed`.

**Sobre `osascript … "lithemux-app" to quit`.** No cierra la app, y no es un fallo suyo: el binario no es un bundle y AppleScript no lo encuentra por ese nombre (no da error, simplemente no llega). La misma petición enviada por id de proceso (`NSRunningApplication.terminate()`, que es lo que hace el Dock) sí la cierra en orden. Cuando la app sea un `.app` (Fase 3), `osascript` funcionará por nombre.

## D-35 · La app siempre arranca con el gestor de sesiones; `--open` solo queda sin ventana

*2026-11-22, bloque §2.2–§2.3.*

`lithemux-app` sin argumentos abre la ventana con la barra lateral y el área de trabajo, y **antes de mostrar nada** arranca el `SessionHost` (candado de instancia única y socket de eventos). El modo spike desapareció: `lithemux-app <programa>` ya no se entiende y sale con código 2.

`--open <cat>/<sesión>` **se retiró de la ventana**: con ventana, las sesiones se abren desde la barra lateral, y pasarlo sale con código 2 y un mensaje que lo dice. **Se conserva solo junto a `--no-window`**, el modo sin interfaz que usan los tests de la salida de la app (señales, segunda instancia), porque un test no puede hacer clic en una barra lateral. Es una desviación menor de «`--open` se retira»: la alternativa era dejar sin pruebas la salida del binario real.

Regla `H-003`: solo `app_shell/run.rs` pone en marcha gpui.

## D-36 · Puertos en escucha: `listeners` y `sysinfo` en vez del crate `libproc`

*2026-11-22.*

El plan pide detectar los puertos «con `libproc`, sin red». Probé primero el crate `libproc` y lo descarté por dos razones:

- Para leer el puerto hay que leer una `union` (`soi_proto.pri_tcp`), que en Rust es `unsafe`. Sería una segunda excepción a `H-002`, y esa regla dice que cualquier otra se decide antes con la planificadora.
- Trae `bindgen` como dependencia de compilación (necesita `libclang` para compilar) y, por esa cadena, `libloading`, de licencia ISC, que `cargo deny` rechaza.

Lo que quedó, en `core::platform::process::listening_ports`:

- **`listeners` 0.6 (MIT, sin dependencias en macOS):** recorre los descriptores de cada proceso con la API de `libproc` del sistema (`proc_pidinfo`, `proc_pidfdinfo`) y devuelve los sockets TCP en `LISTEN` con su pid.
- **`sysinfo` 0.40 (MIT), solo con la característica `system`:** da el padre de cada proceso, para armar el árbol de la sesión.

Ninguno abre sockets ni hace red: leen las tablas de procesos del kernel. Nuestro código no tiene `unsafe` nuevo. El escaneo se hace cada 3 s en un hilo de fondo, **solo si hay sesiones en marcha**.

**Costo, tras la auditoría del bloque 3.** La primera versión refrescaba todos los procesos de la máquina con `sysinfo` para armar el árbol. Ahora se parte de quién escucha (pocos procesos) y se sube por sus padres, uno a uno y con memoria, hasta dar con la raíz de una sesión: `sysinfo` solo mira esos pids. Medido en release con ~680 procesos, 60 corridas: **de 8,2 ms a 3,7 ms de mediana** (p95 de 9,9 a 4,7 ms). Cada 3 s eso es un 0,12 % de CPU.

**Lo que no se pudo: consultar solo los pids de la sesión.** Ninguna versión de `listeners` lo permite (la 0.3 tenía `get_ports_by_pid`, que por dentro recorre toda la máquina y filtra). Los 3,7 ms que quedan son ese recorrido. Bajarlo de ahí exige `proc_pidfdinfo` por pid, es decir, el crate `libproc` con su lectura de `union` (`unsafe`) y su licencia ISC: lo mismo que se descartó arriba. Queda a decisión de la planificadora.

Abrir `http://localhost:<puerto>` lo hace `/usr/bin/open` a través de `command_without_session_markers` (`platform::process::local_page`), así que `H-001` sigue cumpliéndose y la app no abre ninguna conexión.

**Si la planificadora prefiere el crate `libproc`:** hace falta aceptar la lectura de la `union` como segunda excepción de `unsafe` y la licencia ISC en `deny.toml`.

**Límite conocido.** El árbol se arma por padre. Un proceso que se desliga del todo (doble `fork`, queda colgando de `launchd`) ya no es descendiente y su puerto no aparece.

## D-37 · Vista previa y no leídos: solo campos documentados de los hooks

*2026-11-22. Fuente: <https://code.claude.com/docs/en/hooks>, consultada ese día (Claude Code instalado: 2.1.330).*

| Evento | Campo documentado | Qué hace en la tarjeta |
|---|---|---|
| `UserPromptSubmit` | `prompt` | Vista previa. No cuenta como no leído |
| `Notification` que pide algo al usuario (`permission_prompt`, `elicitation_dialog`, `elicitation_url_dialog`) | `message` | Vista previa y +1 no leído |
| Cualquier otra `Notification` | — | Nada |
| `Stop` | `last_assistant_message` | Vista previa (si viene) y +1 no leído |

- **`Stop` sí trae el último mensaje.** La referencia documenta `last_assistant_message` («the text content of Claude's final response») y recomienda usarlo «instead of reading the transcript». La página no dice desde qué versión existe, así que el campo se trata como opcional: si no viene, la vista previa anterior se queda y el turno cuenta igual.
- **Solo cuentan las notificaciones que bloquean a Claude esperando al usuario** (corrección de la auditoría del bloque 3). Son las mismas tres que ponen la sesión en `waiting`. Las demás informan (`auth_success`, `quota_*`, `agent_completed`, `plugin_notification`…) o repiten un turno ya contado (`idle_prompt`, a los 60 s de reposo): no suman ni tapan lo último que dijo Claude. Un tipo que la app no conozca tampoco cuenta.
- La vista previa se guarda en una sola línea y con tope de 200 caracteres. **Nunca se lee el transcript.**
- **El hook escribe y la app marca como leído.** El hook suma no leídos aunque la app esté cerrada; la app los pone en cero cuando el usuario la está mirando: la pestaña mostrada de un panel **y la ventana activa**. Con la ventana en segundo plano no se marca nada; al volver a ella, sí. La decisión es una función pura (`workspace/read_policy.rs`).

Costo en el hook: una escritura más, unos 3 ms (media de 16 ms con `hyperfine`, 300 corridas).

## D-38 · Atajos de teclado del área de trabajo

*2026-11-22.* Son los de iTerm y cmux, que Jhon ya usa:

| Atajo | Qué hace |
|---|---|
| `cmd+t` | Nueva terminal en el panel con foco |
| `cmd+d` | Dividir a la derecha |
| `cmd+shift+d` | Dividir hacia abajo |
| `cmd+w` | Cerrar la pestaña (termina el programa de la sesión) |
| `cmd+shift+w` | Cerrar el panel con todas sus pestañas |
| `cmd+alt+→` / `cmd+alt+←` | Foco al panel siguiente / anterior |
| `cmd+shift+→` / `cmd+shift+←` | Pestaña siguiente / anterior |
| `cmd+1` … `cmd+9` | La pestaña de ese lugar en el panel con foco |
| `cmd+]` / `cmd+[` | Panel siguiente / anterior (teclado US) |
| `cmd+shift+]` / `cmd+shift+[` | Pestaña siguiente / anterior (teclado US) |
| `cmd+,` | Ajustes |
| `cmd+m` | Minimizar |
| `cmd+q` | Salir |

**Por qué los corchetes no servían (bloque 4, parte 0).** gpui nombra cada tecla por el carácter que produce. Con Shift sobre una tecla que no es una letra, macOS informa el carácter ya desplazado y gpui descarta el Shift: «cmd+shift+]» llega como `cmd-}`. El atajo estaba escrito como `cmd-shift-]`, que no coincide nunca, ni siquiera en un teclado US. Ahora está como `cmd-}` / `cmd-{`. En un teclado latinoamericano esa tecla da `´` y `¨`, y los corchetes piden Option, así que ahí los corchetes no son prácticos: **cada acción tiene al menos un atajo que no depende de la distribución** (letras, dígitos y flechas). Un test construye las pulsaciones como las construye gpui en macOS y lo comprueba.

Solo valen con el foco en el área de trabajo, para que no interfieran con un formulario de la barra lateral.

**Sin `ctrl+tab`** (corrección de la auditoría del bloque 3): gpui resuelve los atajos antes de que la tecla llegue al terminal, así que se los quitaba al shell y a los programas de dentro. Todos los atajos llevan `cmd`, que un terminal no usa.

## D-39 · Renombrar cambia el título, nunca el slug

*2026-11-22.* El slug de una sesión es su nombre para Claude (`-n`, `--resume <nombre>`, la dirección de `SendMessage`) y el de la categoría forma parte de esa dirección. Cambiarlos rompería la mensajería entre sesiones. Por eso:

- Renombrar una sesión guarda un **título** (`sessions.title`); vacío vuelve al slug.
- Renombrar una categoría cambia su `name`; el slug queda.
- Al crear desde la barra lateral se escribe un nombre libre y el slug se deriva (`slug_from_name`: «API de pagos» → `api-de-pagos`). Si el nombre no era ya un slug, queda como título. Una categoría con slug repetido recibe `-2`, `-3`…

## D-40 · «Nueva terminal» crea una sesión de shell en una categoría

*2026-11-22.* El plan dice que las sesiones de shell tienen tarjeta y que el contenido de los paneles se guarda, y el modelo exige que toda sesión pertenezca a una categoría. Así que el botón (y `cmd+t`) crea una sesión de perfil `shell` llamada `terminal`, `terminal-2`…:

- en la categoría de la sesión que muestra ese panel;
- si el panel está vacío, en la primera categoría;
- **si no hay ninguna categoría, no crea nada** y dice que primero hay que crear una.

## D-41 · Qué arranca y qué termina un programa

*2026-11-22.*

- **Al restaurar** el layout: en el bloque 3 ninguna pestaña arrancaba su programa. **Desde el bloque 4 lo visible se reanuda solo (D-50).**
- **Clic en una tarjeta:** muestra la sesión en el panel con foco (o va a la pestaña que ya tiene) y arranca su programa si la app no lo tiene. Si terminó aquí, se ve su última pantalla con el botón «Reabrir».
- **Cerrar una pestaña** (o el panel) termina el programa de la sesión. Ocultar sin terminar llegará con la hibernación (§2.4).
- **Una sesión, una pestaña:** un terminal tiene un solo canal de repintado, así que no puede verse en dos sitios.
- **Cerrar el último panel** no existe: el único panel se vacía. Un panel de un split que se queda sin pestañas desaparece y su vecino ocupa el sitio.

## D-42 · El layout se guarda como JSON en una tabla de una fila

*2026-11-22.* Migración 2 (`user_version = 2`):

- `sessions`: `title`, `pin_sort` (NULL = no fijada), `preview`, `unread`.
- `categories`: `collapsed`.
- `workspace_layout(id = 1, layout TEXT)`: el árbol de splits, los paneles con sus pestañas y el foco, en JSON.

El árbol es un dominio nuevo de `core` (`modules/workspace`), puro y con sus tests. Lo que vuelve de la BD **se valida** (hasta 4 paneles, ids únicos, una sesión en una sola pestaña, foco existente); si no cuadra o no es JSON, la app arranca con un panel vacío en vez de fallar. Las pestañas de sesiones borradas se quitan al restaurar. Cada cambio se guarda al momento; el arrastre de un divisor, 400 ms después de que se detiene (un antirrebote: cada movimiento descarta el guardado pendiente del anterior) y al salir.

Una base de la versión 1 se migra conservando sus datos (test con el esquema del commit de la Fase 0).

## D-43 · Estado de la tarjeta y fase «cerrando»

*2026-11-22.*

- **La interfaz pide la reapertura** (corrección de la auditoría del bloque 3). El host sabía reabrir, pero la ventana no se lo pedía: trataba «cerrando» como «ya la tengo» y había que hacer clic dos veces. La decisión de pedir o no es ahora una función pura con su test (`workspace/start_policy.rs`): se pide siempre, salvo que la sesión esté abriéndose, en marcha o terminada con su pantalla a la vista.
- **`Phase::Closing`.** Al cerrar una sesión, el host la deja en «cerrando» hasta que no queda nada suyo: ni el programa (y su grupo) ni un lanzamiento que se estuviera preparando, que también tiene el candado. Si se pide abrirla mientras tanto, el host lo apunta y **la abre él solo** en cuanto el candado queda libre (`Opened::WhenClosed`). Ya no se pide el candado mientras lo tiene nuestro propio hijo, así que no puede salir `OpenElsewhere` con su pid.
- **Etiqueta.** `Opening` → «abriendo», sea cual sea el estado guardado. Y con el programa ya en marcha pero sin que Claude haya avisado (el estado guardado sigue siendo `ended`, `hibernated` o `new`, de la corrida anterior), también «abriendo».
- **Una sesión que la app no tiene** muestra el estado de la BD: puede estar abierta con `lithemux open` en otra terminal. Tras una caída ese estado puede ser viejo; lo corrige la §2.5.

## D-44 · La interfaz no se prueba con el soporte de tests de gpui

*2026-11-22.* Lo intenté (`gpui` con `test-support`, ventana simulada, atajos y comandos reales). No sirve aquí: su planificador exige que todo ocurra en el hilo del test y aborta con «Your test is not deterministic» en cuanto un hilo de verdad despierta una tarea, que es justo lo que hacen el PTY y el buzón del host. Además traía ~40 crates de desarrollo. Lo revertí.

Lo que sí se prueba sin gpui: el árbol de paneles y su guardado, el árbol de la barra lateral, los estados, los menús, el orden, las acciones sobre SQLite real, el campo de texto, el host con PTY reales y el binario real en sus salidas. **Lo que no tiene test automático es el cableado de gpui** (clics, arrastres, foco, el menú flotante, escribir en un campo): se verifica a mano (`docs/fases/F2-prueba-manual.md`, pasos G a K).

## D-45 · El socket de la app cuando la ruta del home no cabe

*2026-11-22, corrección de la auditoría del bloque 3.*

La dirección de un socket Unix admite 103 bytes en macOS. Con un `LITHEMUX_HOME` largo o un nombre de usuario largo, `<home>/app.sock` no cabía y la app no arrancaba.

`core::platform::paths::app_socket` es el único sitio que decide la ruta (regla `H-004`), y lo usan la app y el hook:

- Si `<home>/app.sock` cabe, va ahí, como antes.
- Si no, va en `/tmp/lithemux-<uid>/<hash>.sock`. El hash (FNV-1a de 64 bits, escrito a mano para que dé lo mismo en los dos binarios) sale de la ruta del home, así que cada home tiene su socket.
- **`/tmp` es de todos.** La app crea el directorio con modo 0700 y se niega a arrancar si no es un directorio de verdad (no un enlace), del usuario y cerrado a los demás. El hook hace la misma comprobación antes de conectar: si no se cumple, no avisa a nadie (y, como siempre, termina con 0).

Se usa `/tmp` y no `$TMPDIR` porque en macOS este último ya es largo.

## D-46 · Borrar una sesión que está abierta

*2026-11-22, corrección de la auditoría del bloque 3.*

`lithemux rm` de una sesión que la app tenía en marcha dejaba a su `claude` vivo y sin tarjeta. Se cierran las dos puertas:

- **La CLI se niega** a borrar una sesión abierta, esté en la app o en otra terminal: «the session is already open (pid N)». `lithemux cat rm` se niega si alguna de las sesiones de la categoría lo está, y dice cuál. Lo comprueba con el candado de la sesión (`ensure_closed`).
- **La app cierra lo que ya no existe.** Cada vez que relee el tablero, cierra en el host las sesiones que la base de datos ya no tiene. Hace falta porque las sesiones de shell no toman candado (la CLI no puede saber que están abiertas) y por si la base cambia por otra vía.

Borrar desde la barra lateral no cambia: pide confirmación, cierra el programa y borra.

## D-47 · Ajustes a la tarjeta y a las pestañas tras la prueba con clics del bloque 3

*2026-11-22, bloque 4, parte 0.*

- **Puertos: solo los de lo que la sesión arrancó.** Claude Code 2.1.330 escucha él mismo en un puerto local por sesión, que no sirve al usuario. El proceso raíz de una sesión (el `claude`, o el shell) nunca aporta puertos; sus descendientes, sí.
- **La tarjeta nombra hasta 3 puertos** y cuenta el resto («+2»). El texto de estado es el que cede, con puntos suspensivos; los puertos no se cortan.
- **En un panel estrecho mandan las pestañas.** Los botones del panel ceden primero su sitio (queda al menos el de nueva terminal); después las pestañas se encogen hasta unas letras con puntos suspensivos, y solo entonces la fila se desplaza.
- **La vista previa no muestra markdown en crudo.** Al guardarla se quitan `**`, `__`, las comillas invertidas y el `#` de los títulos. Un `*` o un `_` sueltos se dejan: suelen ser un producto o un nombre.

## D-48 · Lo que Claude pide se guarda aparte de lo último que dijo

*2026-11-22, bloque 4, parte 0. Fuente: <https://code.claude.com/docs/en/hooks>, consultada ese día.*

**El problema.** Si Claude pedía un permiso y el usuario pulsaba Esc, la tarjeta seguía en «waiting / Claude needs your permission» hasta el siguiente mensaje, y el aviso quedaba como vista previa incluso con la sesión terminada.

**Qué dice la documentación.** No hay ningún evento para eso:

- `Stop` «does not run if the stoppage occurred due to a user interrupt».
- `PermissionDenied` «only fires in auto mode: it doesn't run when you manually deny a permission dialog».
- `PostToolUseFailure` «doesn't fire for tool calls rejected before execution… or a permission denial».
- Ningún tipo de `Notification` avisa de que el permiso ya no está pendiente.

**Lo que se hizo.**

- Migración 3: columna `sessions.notice`. Lo que Claude pide (`Notification` de los tres tipos que bloquean) va ahí, **no** a la vista previa. La tarjeta muestra el aviso mientras existe y, si no, lo último que se dijo.
- El aviso se borra en cuanto la sesión deja de esperar, por cualquier vía: `PostToolUse`, `Stop`, un mensaje nuevo, `SessionEnd`, el cierre desde la app o la hibernación. La regla vive en los casos de uso `apply_state` y `move_state`.
- **`idle_prompt` mueve `waiting → idle`, si llega.** Se dejó porque no hace daño y solo toca una sesión que esté en `waiting`.

**Lo que midió la planificadora con el `claude` real (ronda de correcciones del bloque 4).** La mitigación anterior **no funciona** como única salida: tras rechazar un permiso con Esc, la sesión siguió en `waiting` con «Claude needs your permission» **más de 3 minutos, sin que llegara ningún `idle_prompt`**. Y con un permiso de verdad pendiente la sesión se mantuvo en `waiting` 100 s sin que un `idle_prompt` la bajara (la sospecha contraria de la auditoría era falsa).

**Qué se hace entonces (PLAN §2.4, ajuste del 22-nov).** No hay señal documentada, así que no se intenta adivinar que el permiso se rechazó. La consecuencia que importaba era que una sesión así no hibernaría nunca, y eso se resuelve en la regla de hibernación: **una sesión en `waiting` también se hiberna** cuando lleva más de `hibernate_after_hours` sin ningún evento (D-49).

**Limitación conocida, tal como queda.** Tras rechazar un permiso con Esc, la tarjeta sigue diciendo que Claude espera, con el aviso del permiso, hasta que pase algo en la sesión: un mensaje nuevo, una herramienta, el fin de la sesión o su hibernación.

## D-49 · Hibernación y válvula de memoria

*2026-11-22, bloque 4, §2.4.*

- **Las decisiones son funciones puras** de `core` (`session/domain/hibernation_policy.rs`), con la hora como parámetro: nadie espera 48 h para probarlas.
  - Hibernar: en reposo (`idle`) **o esperando al usuario (`waiting`)**, fuera de la vista, sin `keep_alive` y **más de** `hibernate_after_hours` sin actividad. Trabajando (`working`), nunca.
  - Válvula: solo sesiones `idle`, fuera de la vista y sin `keep_alive`; **nunca una `waiting`**. La que lleva más tiempo quieta, una por minuto como máximo. Con presión **crítica**, sin mínimo; con presión de **aviso** (`warning`), solo si lleva al menos 30 min quieta. En macOS el nivel crítico casi nunca llega (jetsam actúa antes) y esta Mac pasa el día en aviso.
- **Hibernar es:** escribir `hibernated` en la BD **primero** (para que lo que el programa avise al salir no lo deshaga), SIGHUP al grupo y SIGKILL a los 5 s si sigue vivo. El candado se libera cuando no queda nada del grupo.
- **Despertar:** una sesión hibernada cuya pestaña pasa a estar a la vista se relanza con `core::launch`, que reanuda con `--resume`. La tarjeta dice «resuming»/«reanudando» hasta que Claude avisa. Si se la mira mientras su programa todavía se está yendo (los 5 s de gracia), se pide igual y el host la abre sola cuando el candado queda libre.
- **Lo que el programa avise mientras se va no deshace la hibernación:** `Stop`, `UserPromptSubmit`, `Notification` y `SessionEnd` respetan el estado `hibernated`. Solo `SessionStart`, el arranque de la siguiente corrida, saca a una sesión de ahí.
- **Una sesión que termina sola** queda en `ended` con el botón «Resume»: no se relanza por mirarla.
- **Cada 30 s** el área de trabajo, que es quien sabe qué está a la vista, repasa las sesiones.
- **Nunca se pierde una conversación:** la app no borra transcripts, y relanzar pasa siempre por `plan_launch`, que usa `--resume` si el transcript existe.

**Desviación: la presión de memoria se consulta, no se escucha.** El plan pide `DISPATCH_SOURCE_TYPE_MEMORYPRESSURE`. Suscribirse a esa fuente desde Rust exige `unsafe` (FFI con libdispatch), y la regla `H-002` deja el `unsafe` en un solo sitio. Se lee el mismo nivel del kernel, `kern.memorystatus_vm_pressure_level` (1 normal, 2 aviso, 4 crítico), con `/usr/sbin/sysctl` cada 30 s, a través de `command_without_session_markers`. Cuesta unos 4 ms cada vez y, como la válvula actúa una vez por minuto como máximo, no se pierde nada frente al aviso inmediato. **Aceptada por la planificadora.** `sysctl` se lanza con un plazo de 2 s, para que un cuelgue no detenga el ciclo.

## D-50 · Arranque y restauración: lo visible se reanuda

*2026-11-22, bloque 4, §2.5. Sustituye lo que D-41 decía del arranque.*

- **Cerrar la app es hibernar** (principio 3 del plan): al salir, las sesiones de Claude que estaban en marcha quedan `hibernated`, escrito antes de avisar a los programas. Las que el usuario había cerrado siguen `ended`. **Con la misma gracia que una hibernación:** todos los programas reciben el SIGHUP a la vez y tienen 5 s para salir; a lo que siga vivo se le manda SIGKILL desde el propio cierre, porque los hilos que lo harían mueren con la app. Con el `claude` real el cierre tarda menos de 1 s.
- **Al arrancar, antes de nada,** el host hiberna toda sesión de Claude que la BD todavía tenga como `working`, `idle` o `waiting` y que **nadie tenga**: es lo que deja una caída, un `kill -9` o un reinicio del Mac. Lo decide **el candado, no el pid** escrito en su archivo: se lee el pid, se intenta tomar el candado y solo si se consigue y ese pid no está vivo se escribe `hibernated`, con el candado tomado. Una sesión abierta con `lithemux open` en otra terminal, o un `claude` huérfano de una app que murió, no se tocan.
- **Con la ventana arriba:** las sesiones de Claude hibernadas que están a la vista (la pestaña mostrada de cada panel) se reanudan solas; las demás siguen hibernadas hasta que se las mire. Las sesiones de shell que tienen pestaña se relanzan en su carpeta.
- Una sesión `ended` a la vista no se relanza: muestra el botón.

## D-51 · Ajustes, idioma, tema y menú

*2026-11-22, bloque 4, §2.6.*

- **Los ajustes son los mismos en la ventana y en `lithemux config`,** con la misma validación (`settings::checked_value`): `language`, `context_language`, `theme`, `font_family`, `font_size`, `scrollback`, `hibernate_after_hours`, `memory_valve` y `claude_path`. El test del §0.6 que dejaba `language` fuera de la CLI se cambió citando el §2.6.
- **Todo se aplica sin reiniciar.** La app relee los ajustes cada 3 s junto con el tablero, así que también recoge lo que se cambie con `lithemux config` desde una terminal. El idioma cambia los textos, la barra de menús y la ventana de Ajustes al momento.
- **`scrollback` vale para las terminales que se abran desde entonces;** una ya abierta conserva el suyo.
- **Una fuente que el Mac no tiene** no se usa: se dibuja con Menlo. La lista de fuentes del sistema es lenta de obtener, así que solo se consulta cuando cambia la fuente pedida (consultarla cada 3 s llevaba la CPU en reposo al 1,17 %).
- **Tema:** claro, oscuro o el del sistema; con «sistema» la app sigue a macOS cuando cambia. Cada tema tiene sus colores por defecto del terminal. Un test comprueba el contraste del texto sobre cada fondo en los dos temas.
- **Barra de título:** gpui no deja fijar la apariencia de la ventana, y la barra del sistema no seguía el tema. Las ventanas la ocultan (`appears_transparent`) y pintan una franja propia bajo los botones de macOS, que arrastra la ventana y la amplía con doble clic.
- **Menú nativo:** el de la app (Acerca de, Ajustes…, Salir), Archivo, Edición, Visualización, Ventana y Ayuda. Copiar y pegar son acciones, para que el menú y el teclado pidan lo mismo. «Ayuda» solo tiene «Abrir la carpeta de datos»: la app no tiene documentación en línea que abrir ni debe conectarse a nada.

## D-52 · «Madre» e «hijas» pasan a ser «sesión coordinadora» y «sesiones»

*2026-11-22, ronda de correcciones del bloque 4. Decisión de Jhon.*

| Antes | Ahora |
|---|---|
| madre / `mother` | sesión coordinadora / `coordinator` |
| hija / `child` | sesión de la categoría / `member` |
| hermanas / `sisters` | las demás sesiones / `the other sessions` |

- **Código:** `Kind::Coordinator` y `Kind::Member`, `coordinator_policy.rs`, `find_coordinator`, `SessionError::CoordinatorExists`.
- **BD, migración 4:** los valores de `sessions.kind` y el índice `one_coordinator_per_category`. Los valores viejos estaban en un `CHECK` de la tabla, así que la tabla se rehace dentro de la migración. Probada desde las versiones 1, 2 y 3, con datos, y desde el esquema de una base v3 hecha por la propia app.
- **CLI:** `--coordinator` en `new` y `set`. `--mother` deja de existir, sin alias: la app no se ha publicado.
- **Contexto que recibe Claude** (es/en): «sesión coordinadora», «Coordinadora de la categoría», «Las demás sesiones».
- **Interfaz:** etiqueta «coordinator»/«coordinadora»; «Make coordinator»/«Hacer coordinadora»; «Remove as coordinator»/«Quitar como coordinadora»; «already has a coordinator session».
- **Quedan con el término viejo, por ser historia:** los reportes de las fases 0, 1 y 2 y las decisiones anteriores a esta. En `git log`, los commits anteriores.
- **Regla `H-007`:** el vocabulario viejo no vuelve a `crates/*/src`, `locales/` ni al `README.md`. No prohíbe `child` a secas, como pedía el encargo, porque es también «proceso hijo» y el método `.child(…)` de gpui; atrapa las formas en que nombraba el tipo de sesión.

## D-53 · Notificaciones nativas con `osascript` (reemplazada por D-58)

*2026-11-22, bloque 3A, §3.1.* **Reemplazada el mismo día por D-58, por decisión de Jhon:** no hay notificaciones en pantalla, solo un sonido al terminar. La evidencia de abajo queda como historia: explica por qué no se integró un `.app` propio.

**Se probaron las dos vías del encargo, en este Mac (macOS 26.5):**

- **(a) Un `.app` mínimo sin firmar con `UNUserNotificationCenter`.** Se armaron tres bundles de prueba (`dev.lithemux.probe`, `probe2`, `probe3`). La autorización se negó siempre: «Notifications are not allowed for this application».
  - Desde `/tmp`, `authorizationStatus` quedaba en `0` (sin decidir) y macOS nunca mostraba el diálogo.
  - Desde el home, quedaba en `1` (negado).
  - Además, llamarlo desde Rust pide FFI de Objective-C, es decir `unsafe` fuera de `detached.rs` (H-002).
  - **Descartada.**
- **(b) `osascript` con `display notification`.** Funciona sin permisos nuevos y sin `unsafe`, así que **es la elegida**.
  - Se lanza con `command_without_session_markers` (H-001), con un tope de 3 s y en un hilo aparte, nunca en el de la interfaz.
  - El título, el subtítulo y el cuerpo viajan como argumentos (`on run argv`) y no dentro del texto del script, así que nada de lo que diga Claude puede cerrar una comilla y ejecutarse. Cada uno va en una sola línea y con un máximo de 240 caracteres.

**Lo que trae `osascript` y no se puede cambiar:**

- La notificación lleva el ícono de Script Editor y aparece en Ajustes del Sistema como «Script Editor».
- **Un clic no puede enfocar la sesión:** `display notification` no avisa a quien la lanzó. Según cómo se comporta `osascript`, el clic abre Script Editor. **No lo verifiqué con un clic real.**
- Para que el clic lleve a la sesión hace falta un bundle firmado con su propio `UNUserNotificationCenter`. Eso queda para cuando la app tenga firma (fase de empaquetado).

**Cuándo se notifica:**

- `Notification` con la sesión en `waiting`: «Claude needs you»/«Claude te necesita», con el aviso de Claude como cuerpo.
- `Stop`: «Claude finished»/«Claude terminó», con la vista previa de la tarjeta como cuerpo, o «The turn is over.» si no la hay.
- Nunca si la sesión está a la vista. «A la vista» quiere decir que es la pestaña visible de algún panel **y** que la ventana es la activa. Con la ventana en segundo plano, sí se avisa.
- Nunca si la categoría tiene las notificaciones apagadas.
- El subtítulo es «título de la sesión · categoría».
- El cuerpo sale solo de campos documentados de los hooks (`message` de `Notification` y `last_assistant_message` de `Stop`, D-48), nunca del transcript.

**Por categoría:**

- Se guarda en la columna `categories.notify` (migración 5, por defecto encendida).
- Se cambia desde el menú de la categoría («Turn off notifications»/«Desactivar notificaciones») o con `lithemux cat set <slug> --notify [true|false]`.
- **El encargo decía `lithemux category`; el subcomando real es `cat`** (fase 0), así que la opción se agregó ahí.

**Restos de las pruebas:** los bundles de la vía (a) dejaron entradas `dev.lithemux.probe`, `probe2` y `probe3` en Ajustes del Sistema → Notificaciones. Los bundles ya no existen; las entradas se quitan a mano si molestan.

## D-54 · Medidor de memoria: `sysinfo`, solo los árboles de las sesiones

*2026-11-22, bloque 3A, §3.3.*

- **`darwin-libproc` no entra:** pide `memchr ~2.3`, que choca con el `^2.7` de `vte`. Se usa `sysinfo`, que ya pasa `cargo deny`.
- **Cuánto cuesta y cuándo se hace:**
  - Un barrido completo de procesos para saber quién es hijo de quién cuesta ~5 ms con unos 630 procesos. Se hace cada 30 s, o antes si aparece una sesión nueva.
  - Cada 3 s, en el mismo ciclo que los puertos y en segundo plano, solo se consulta la memoria de los pids de esos árboles: ~0,02 ms por pid.
- **Se mide la memoria residente (RSS),** no el *footprint* de `accept-phase2`. Es lo que `sysinfo` da sin `unsafe`. Para un `claude` real los dos valores andan cerca.
- **El valor se redondea al megabyte antes de guardarlo,** que es la precisión con que se muestra. La memoria se mueve unos kilobytes en cada medición y, sin redondear, la ventana se repintaba cada 3 s sin que cambiara nada de lo que muestra.
- **Dónde se ve:**
  - en cada tarjeta, junto a los puertos («3 MB»);
  - el total, en la barra de estado nueva: «Memory: 8 MB in 3 sessions»/«Memoria: 8 MB en 3 sesiones».
- Una terminal (perfil shell) también cuenta: su árbol es la shell y lo que corra dentro.
- **Aceptada por la planificadora** en la ronda de correcciones: RSS, y un barrido completo cada 30 s en vez de solo los árboles.
- **Un pid reutilizado entre barridos.** Si un proceso de un árbol termina y macOS le da su pid a otro proceso cualquiera antes del barrido siguiente, ese otro se cuenta en la sesión hasta 30 s. Con la raíz el riesgo es menor: es el hijo del host, y el host deja de medirla en cuanto recibe su salida. El error es acotado (un proceso, a lo sumo 30 s) y se acepta.
- **Ronda de correcciones del 3A:**
  - un programa que ya terminó no se mide: ni «0 MB» en su tarjeta ni nada en el total;
  - redondear al megabyte no bastaba: la cifra saltaba de 95 a 175 MB en segundos, porque macOS comprime y descomprime páginas. Ahora se muestra el **máximo del último minuto** (`app_shell/shown_memory.rs`), que cambia solo con un pico nuevo o cuando el anterior cumple un minuto. Se descartó redondear a 10 MB: con saltos de 80 MB seguiría cambiando en casi cada medición;
  - el total es la suma de lo que muestran las tarjetas, y «1 sesión» va en singular.

## D-55 · Aviso de versión nueva de Claude Code

*2026-11-22, bloque 3A, §3.2.*

- **La versión instalada se pregunta como la preguntaría un lanzamiento:** el mismo `resolve_claude` y la misma shell de login, más `claude --version` con 5 s de tope. La pregunta se hace siempre en segundo plano.
- **Cuándo se pregunta:** 15 s después de abrir la app, para no competir con las sesiones visibles que se están reanudando, y después cada `version_check_hours`.
  - Es un ajuste nuevo, de 1 a 168 horas, 6 por defecto, en la ventana de Ajustes y en `lithemux config`.
  - La app mira cada 10 min si ya pasaron esas horas.
- **La comparación es numérica por posiciones:** `2.1.330` es más nueva que `2.1.99`. Lo que va después de `-` o `+` se ignora. Una versión que no se puede leer nunca cuenta como más nueva ni como más vieja.
- **El aviso:**
  - Sale si alguna sesión **viva** de Claude corre una versión más vieja que la instalada. La versión de cada sesión es su `claude_version`, que se graba al lanzarla (fase 1).
  - El texto es «A new Claude Code version is available: resume idle sessions»/«Hay una versión nueva de Claude Code: reanudar las sesiones idle».
  - Lleva el botón «Resume N idle»/«Reanudar N en reposo» solo si alguna de esas sesiones está en `idle`.
- **El botón reinicia solo las sesiones `idle`:** cada una se hiberna y se abre de nuevo con la misma conversación. Las que están trabajando o esperando respuesta no se tocan.
  - La reapertura sigue la regla de la fase 1: `--resume` si el transcript existe, y si no, `--session-id` con el mismo id.
- **Ronda de correcciones del 3A:**
  - **Las sesiones `keep_alive` quedan fuera.** Suelen ser servidores de desarrollo: ni el lote las reinicia ni el aviso las cuenta. La sesión que el usuario está mirando sí entra, porque pulsa el botón viéndola.
  - **Si al relanzar no se pudo leer la versión,** `claude_version` queda en NULL y no conserva la de la corrida anterior. Si no, el aviso seguía después de reanudar.
  - **Cuando solo quedan desactualizadas sesiones ocupadas,** la barra ya no ofrece reanudarlas. Dice «1 busy session is still on the previous Claude Code version», o «N busy sessions…», sin botón.
  - **La selección y el lote están en el host** (`session_host/claude_version.rs`), así se prueban sin interfaz. La app recalcula el aviso en el ciclo de refresco de 3 s, no al pintar.

## D-56 · Registro de la app y panic hook

*2026-11-22, bloque 3A, §3.6.*

- **El archivo:** `<home>/logs/app.log`.
  - Rota a `app.log.1` y `app.log.2` al pasar de 1 MB, así que nunca hay más de tres archivos.
  - Cada entrada es una línea: `AAAA-MM-DDTHH:MM:SSZ NIVEL mensaje`, en UTC. Los saltos de línea del mensaje se aplanan.
  - No se envía a ningún lado.
- **Qué se registra:**
  - un pánico, con su mensaje y el archivo:línea;
  - una sesión que no pudo arrancar (`ERROR`);
  - una sesión cuyo candado tiene otro (`WARN … is open elsewhere (pid N)`);
  - no poder abrir la base;
  - una migración o una base nueva (`INFO database migrated from schema v4 to v5`);
  - un error al hibernar.
  - **Nunca contenido de conversaciones:** se registran ids de sesión y errores, no textos de Claude ni del usuario.
- **El panic hook se instala lo primero al arrancar** y luego llama al hook anterior, así que el mensaje de siempre sigue saliendo por stderr.
- **Un pánico en el hilo principal:** el encargo pedía documentar si no se podía atrapar.
  - Se puede **registrar** siempre. El hook corre antes de que el proceso decida si desenrolla o aborta.
  - Un pánico dentro de una función `extern "C"` (las que macOS llama para dibujar o para los eventos) aborta el proceso, sin desenrollar, pero la línea llega igual al archivo. Hay un test con un proceso hijo para ese caso.
  - Lo que no se puede es **recuperarse** de él: la app se cierra.
- **Ronda de correcciones del 3A:**
  - **El hook es lo primero de `run()`,** antes de `HostConfig::from_environment()`. Lo comprueba una prueba que arranca el binario con un pánico inducido. El disparador (`LITHEMUX_PANIC_ON_START`) existe solo en compilaciones de depuración.
  - **Un solo escritor por archivo:** `AppLog::shared(ruta)` le da el mismo `AppLog` al hook y al host, para que dos rotaciones no se pisen.
  - **Del mensaje del pánico se registran solo los primeros 120 caracteres,** además del archivo, la línea y el hilo. Los pánicos de corte de `str` o de `unwrap` sobre un error pueden traer un trozo del texto que se estaba manejando.
  - **Riesgo residual:** esos 120 caracteres todavía pueden contener un fragmento de una conversación. El registro no sale de este Mac y rota a los 3 MB. Quitar el mensaje del todo dejaría los pánicos sin pista, y se prefirió el recorte.
  - **Una base existente cuya versión no se pudo leer** ya no se registra como «database created». Se distinguen tres casos: no había base, tenía la versión N, no se pudo leer.

## D-57 · Prueba de humo del ciclo y medición de la CPU

*2026-11-22, bloque 3A, §3.6 y cierre.*

- **La prueba de humo** (`crates/app/tests/integration/smoke_test.rs`) corre en el host real, con el `claude` falso, un PTY real, una base SQLite real y un reloj que se le pasa:
  1. crea la categoría y la sesión como lo hace la barra lateral;
  2. la abre (`--session-id`);
  3. escribe el transcript como lo haría Claude en su primer turno;
  4. la hiberna con 49 h de inactividad y nada a la vista, y comprueba que el programa terminó y el candado quedó libre;
  5. la reabre y comprueba `--resume <la misma conversación>`, el transcript intacto y que al cerrar el host todo queda hibernado.
- **Para la CPU, `accept-phase2` se corrió sobre el commit anterior y sobre este bloque, en la misma máquina,** porque el número de la fase 2 ya no sirve de comparación exacta. La ventana estándar del script empieza a los 12 s y por eso incluye la pregunta de versión de los 15 s. Se midió también una ventana desde los 40 s, que excluye esa pregunta. Los números están en el reporte del bloque.

## D-58 · Un sonido al terminar y el reporte a la coordinadora

*2026-11-22, ronda de correcciones del bloque 3A, §3.1. Decisión de Jhon; reemplaza a D-53.*

**El sonido:**

- **Cuándo suena:** cuando una sesión cuyo programa corre en la app termina un turno, es decir, un `Stop` que la deja en `idle`, y no está a la vista. «A la vista» es la pestaña visible con la ventana activa.
- **Cuándo no suena:**
  - `waiting`: el contador de la tarjeta se encarga;
  - un `Stop` que no cambió nada (la sesión ya estaba `idle`, o se hibernó a propósito);
  - una sesión abierta con `lithemux open` en otra terminal.
- **Cómo suena:** `afplay /System/Library/Sounds/Glass.aiff`, lanzado con `stdout_within`. Eso pasa por `command_without_session_markers`, corta a los 3 s y recoge al hijo. Va en un hilo aparte.
- **Como mucho un sonido cada 2 s,** aunque terminen varias sesiones a la vez.
- **Sin banners:** se quitaron `osascript`, «Claude needs you» y el cuerpo con el mensaje.
- **Para saber si un evento «terminó un turno»,** el hook manda en el socket el estado al que entró la sesión, solo si cambió (`entered`). Lo calcula leyendo el estado antes y después de aplicar la transición.
- **El interruptor por categoría** sigue en la columna `notify` (migración 5, sin renombrar):
  - en la interfaz se llama «Sound when done»/«Sonido al terminar»;
  - en la CLI es `lithemux cat set <slug> --sound [true|false]`; la opción `--notify` desaparece sin alias, porque la app no se ha publicado.

**El reporte a la coordinadora** usa la mensajería del propio Claude Code:

- **El nombre:** cada sesión de Claude se lanza con `-n <categoría>-<slug>` desde la fase 1. Es el nombre de `lithemux status` y la dirección para `SendMessage`.
  - **Renombrar una sesión no cambia esa dirección:** renombrar solo cambia el título que muestra la app. El slug no cambia nunca, así que la dirección dura lo que dura la sesión.
- **El contexto de una sesión con coordinadora** dice:
  - que al terminar una tarea de la coordinadora, o si se bloquea, le reporta con `SendMessage (to: "<dirección>")` qué hizo, qué quedó pendiente y dónde está el detalle, y se detiene;
  - que si el envío falla se lo dice al usuario en su respuesta.
  - La línea general «las sesiones se comunican con SendMessage» se quitó en este caso, porque el reporte ya la incluye. Hacía falta: con las frases nuevas, el peor caso de la prueba de tamaño pasaba de los 2.000 caracteres del §0.5 (2.063 en inglés y 2.078 en español). Ahora queda por debajo.
- **El contexto de la coordinadora** dice que encarga con `SendMessage` y `notify_when_idle: true`, y que así se entera cuando la sesión queda libre. Sus sesiones ya estaban listadas con sus direcciones.
- **Sin coordinadora, o en la propia coordinadora,** no aparece la parte del reporte.
- **Permisos:** el `--settings` que lithemux pasa al lanzar ahora lleva `"permissions": {"allow": ["SendMessage", "ListAgents"]}`. Según la documentación oficial, consultada hoy:
  - **los nombres:** las dos herramientas están documentadas con esos nombres (code.claude.com/docs/en/tools-reference, /cross-session-messaging);
  - **piden permiso:** la tabla de herramientas dice que ninguna de las dos lo pide;
  - **la forma de la regla:** las dos se nombran solas, sin especificador. Así aparecen en el ejemplo oficial con `deny` (/permissions, /cross-session-messaging);
  - **cómo se combina:** lo que llega por `--settings` se aplica sobre los archivos del usuario y combina sus listas en vez de reemplazarlas (/settings, /cli-reference).
  - La regla es una garantía por si algún ajuste del usuario los pidiera. Un `deny` del usuario o de la organización sigue ganando. **Falta confirmarlo con el claude real;** lo prueba la planificadora.
- **Lithemux no lee ni escribe los sockets de Claude Code** (`/tmp/cc-socks`). La guarda `crates/core/tests/claude_sockets_guard.rs` falla si `cc-socks`, en cualquiera de sus formas escritas, aparece en el código fuente.
- **Lo que no se hace:**
  - colas propias de mensajes;
  - escribir en la terminal de la coordinadora;
  - despertar a una coordinadora hibernada. Si está hibernada, el envío falla y la sesión se lo dice al usuario.


## D-59 · Importador de cmux

*2026-11-22, bloque 3B, §3.4.*

- **Módulo nuevo `core::modules::import`,** con las capas de siempre:
  - `domain`: `CmuxPanel`, la propuesta, la política `propose`, `NamesInUse` para los slugs y `choose` para lo que elige la CLI;
  - `application`: `propose_import` (no escribe) y `apply_import`;
  - `ports`: `CmuxSnapshot` (solo lectura) e `ImportWriter`;
  - `infrastructure`: `CmuxSessionFile`, `cmux_format` y `SqliteImportWriter`.
- **Lectura del archivo de cmux** (`~/Library/Application Support/cmux/session-com.cmuxterm.app.json`):
  - se lee entero de una vez; si no se puede interpretar, se reintenta una vez a los 250 ms, porque cmux lo reescribe a cada rato;
  - primero se lee solo `version`: si no es 1, se rechaza con «the sessions file of cmux is version N, and only version 1 is known»;
  - solo se declaran los campos que se usan. Las notificaciones (`body`, `title`, `subtitle`), que son texto de conversaciones, no se declaran: el parser las salta sin guardarlas.
- **Qué se toma de cada panel:**
  - el id de la conversación sale de `panels[].terminal.agent.sessionId`, con `agent.kind == "claude"`;
  - la carpeta sale, en este orden, de `agent.workingDirectory`, `terminal.workingDirectory`, `panel.directory` y `workspace.currentDirectory`. En el archivo real coinciden las cuatro;
  - el título y el pin salen del workspace.
- **Nombre:**
  - `customTitle`; si no hay, `processTitle`; si no hay, el nombre de la carpeta;
  - un título en blanco cuenta como ausente;
  - del `processTitle` se quitan los símbolos del principio, como el «✳ » que Claude pone delante de su título.
  - **El slug** sale del nombre y no choca con los slugs de su categoría, ni entre las importadas, ni en la dirección `<categoría>-<slug>` de otra sesión.
  - El nombre completo queda como título y también como rol.
- **Categoría:**
  - si la carpeta es el home del usuario, la sesión queda sin categoría y el usuario elige;
  - si cae dentro de la raíz de una categoría, va a esa. Cuando hay varias, gana la más profunda. La comparación es por componentes: `/work/alphabet` no está dentro de `/work/alpha`;
  - si no, va a una categoría nueva para esa carpeta, con el nombre de la carpeta. Comparten esa categoría todas las sesiones de la misma carpeta.
  - **Ajuste a la especificación:** la carpeta que cuenta es la de trabajo del agente, así que la categoría nueva puede llamarse como una subcarpeta del proyecto (por ejemplo `api`).
- **Qué se omite:**
  - los paneles cuyo id de conversación ya tiene una sesión de lithemux, así que reimportar no duplica;
  - un id repetido dentro del mismo archivo;
  - los paneles de Claude sin `sessionId` o con uno que no es un UUID;
  - los paneles sin Claude.
  - La propuesta cuenta cada caso.
- **Sin conversación guardada:** se comprueba con `TranscriptLocator`, la única lectura permitida de `~/.claude`. Esas sesiones salen marcadas como tales y desmarcadas.
- **Aplicar:**
  - antes de escribir se vuelve a leer la base: lo que se importó entretanto se salta;
  - se crean los tableros de las categorías nuevas;
  - las categorías y las sesiones se guardan en **una sola transacción**;
  - cada sesión queda `hibernated`, con su `claude_session_id`, como miembro y fijada si el workspace lo estaba. No arranca nada, y la primera apertura usa `--resume` porque el transcript existe.
- **CLI:** `lithemux import cmux` muestra la propuesta y no escribe nada. Las opciones:
  - `--apply` aplica;
  - `--into <categoría>`: adónde van las sesiones sin categoría;
  - `--skip 2,5`: deja fuera esas sesiones, por número;
  - `--include 3`: incluye una desmarcada, por ejemplo una sin conversación guardada;
  - `--from <archivo>`: lee otro archivo;
  - `--json`.
  - Los números son la posición en el archivo de cmux, contando desde 1, así que no cambian entre una corrida y la siguiente.
  - Si una sesión elegida queda sin categoría, la importación entera se rechaza y dice cuál.
- **App:** «File → Import from cmux…» abre una ventana con:
  - una casilla por sesión;
  - un selector de categoría por sesión, con las existentes, las nuevas de la propuesta y una nueva para su propia carpeta;
  - el botón «Import N sessions», que no se activa mientras una sesión marcada no tenga categoría.
  - Estado en `import_window/state.rs`, acciones en `actions.rs` y vista en `view.rs` y `rows_view.rs`.
- **Solo lectura sobre cmux:** la guarda `crates/core/tests/cmux_read_only_guard.rs` comprueba dos cosas:
  - el lugar del archivo de cmux solo aparece en `cmux_session_file.rs`;
  - ese archivo no nombra nada que cambie archivos (`write`, `create`, `OpenOptions`, `options`, `remove_*`, `rename`, `copy`, `*link`, `set_permissions`, `set_len`).
  - Una prueba de integración comprueba además que, tras proponer y aplicar, el archivo tiene los mismos bytes y la misma fecha, y que no apareció nada a su lado.
- **El archivo real no entra al repo:** las pruebas usan los archivos sintéticos de `crates/core/tests/fixtures/cmux/`.

- **Ronda de correcciones del 3B:**
  - **Slugs:**
    - `free_slug` recorta la base para que el número quepa (`…-2` nunca pasa de 48);
    - antes de guardar, todo slug importado se valida con `Slug::parse`;
    - `slug_from_name` quita las tildes latinas, tanto escritas con su letra (NFC) como detrás de ella (NFD): «Migración» da `migracion`, no `migraci-n`. Vale para toda la app; los slugs ya guardados no cambian nunca.
  - **Una categoría con raíz en el home, o más arriba, no cuenta como contenedora:** contendría todo. Así, `lithemux cat add trabajo --root ~` (como sugería la prueba manual) ya no se traga las carpetas de los proyectos. Esto explica el punto 10: `--into` ya aplicaba solo a las sesiones sin categoría, y era esa categoría del home la que cambiaba la propuesta.
  - **Una propuesta vieja no duplica categorías:** al aplicar, una `New { root_dir }` se resuelve primero contra las categorías que ya tienen esa raíz.
  - **Al aplicar** se relee lo que hay y se guarda todo dentro de una transacción `IMMEDIATE` (port `ImportStore`, antes `ImportWriter`). Las escrituras pasan por los repositorios de siempre, sobre la misma conexión.
  - **Los tableros se crean después del commit.** Si uno falla, la importación queda hecha: la CLI lo avisa por stderr y la app lo anota en `app.log`.
  - **Lectura del archivo:**
    - tope de 20 MB, medido con `metadata().len()` antes de leer;
    - sin `version`: «has no version»;
    - una `version` que no es entera: error de formato, sin reintento;
    - solo un JSON cortado o mal escrito se reintenta;
    - un `null` donde va una lista se lee como lista vacía.
  - **La ruta de cmux ya no sale del lector:** se quitó `CmuxSessionFile::path()`.
  - **La ventana de importación** lee y aplica fuera del hilo de la interfaz (`background_spawn`), cada vez con su propia conexión a la base. El botón queda gris mientras trabaja.
  - **La guarda de solo lectura lee el código como tokens,** sin comentarios. Así:
    - ve una ruta armada con `.join` en varias líneas, o `data_dir().join("cmux")`;
    - marca cualquier nombre que empiece por `write` o `set_`, además de `persist`, `Command`, `append` y `truncate`.
    - Las 8 variantes que mandó la planificadora se probaron contra la guarda anterior, y no vio ninguna.

## D-60 · «Abierta en otro lado» también por la línea de comandos de los procesos

*2026-11-22, bloque 3B, §3.4 (riesgo real) y pendiente de la Fase 2.*

- **El problema:** el lock de lithemux solo protege contra lanzamientos de lithemux. Un `claude --resume <uuid>` que lanzó cmux no tiene lock, y reanudarlo desde lithemux pondría dos `claude` sobre la misma conversación.
- **La comprobación al abrir:** `prepare_launch` primero toma el lock y después pregunta al port nuevo `ConversationProcesses` si un proceso vivo tiene esa conversación en su línea de comandos.
  - Si lo tiene, falla con `AlreadyOpen { pid }` y suelta el lock.
  - Vale para cualquier apertura: la CLI, la app y el despertar al mostrar una pestaña.
- **Qué cuenta como esa conversación:**
  - en la línea de comandos aparece `--resume <uuid>`, `-r <uuid>` o `--session-id <uuid>`, o la forma `--flag=<uuid>`;
  - no cuenta el uuid suelto, ni dentro de un `zsh -c "…"`;
  - un `--fork-session` también cuenta: es preferible avisar de más que perder mensajes.
- **La lectura de los procesos:**
  - `platform::process::command_lines` lee las líneas de comandos con `sysinfo`, que ya estaba en el proyecto, y solo guarda las que tienen alguna de esas opciones;
  - al abrir una sesión hace un barrido propio, de algunos milisegundos y fuera del hilo de la interfaz.
- **La tarjeta lo muestra sola, sin barridos extra:**
  - el `MemoryMeter` de la §3.3 ya listaba todos los procesos cada 30 s para mapear los árboles. Ahora, en ese mismo barrido, también guarda esas líneas de comandos;
  - a cada medida, cada 3 s, descarta las de procesos que terminaron;
  - el refresco que ya existía marca «abierta en otro lado (pid N)» cada sesión cuya conversación corre en otro proceso mientras la app no la tiene.
  - Así se resuelve el pendiente de la Fase 2: una sesión abierta con `lithemux open` en otra terminal aparece como abierta en otro lado sin que el usuario pulse Abrir.
  - **Límite:** tarda hasta 30 s en verse, lo que tarda el siguiente barrido. La comprobación al abrir no espera: es inmediata.
- **Lo que la app tiene abierto, o está abriendo o cerrando, nunca se marca:** en esos casos manda la fase del host (`app_shell/elsewhere.rs`).
- **Se descartó** leer variables de entorno o archivos de cmux, o identificar el ejecutable: la línea de comandos es lo que cmux y lithemux escriben de forma documentada, con los flags de `claude --help`.

- **Ronda de correcciones del 3B:**
  - **Solo cuenta la línea de comandos de `claude`:** el programa (`argv[0]`) se llama `claude`, o es un intérprete (`node`, `bun`, `deno`, `sh`, `bash`, `zsh`, `dash`) que corre un script llamado `claude`. Así se descarta, por ejemplo, el `-r` de `grep -r <uuid>`. En la máquina de Jhon, los 24 `claude` de cmux tienen `claude` como `argv[0]`.
  - **Un flag sin valor no toma el siguiente flag como id:** `--resume --fork-session X` no nombra ninguna conversación.
  - **«Abierta en otro lado» ya no se queda pegado:**
    - si el host la marcó así al intentar abrirla, la tarjeta lo mantiene mientras ese pid viva o el barrido siga viendo la conversación;
    - cuando ninguna de las dos cosas se cumple, vuelve al estado de la base;
    - la vida del pid se comprueba en el momento, para no esperar 30 s al barrido.
  - **El texto ya no dice dónde:** «open elsewhere (pid N)» / «abierta en otro lado (pid N)». Puede ser cmux, una terminal u otra cosa.
  - **El medidor ya no lee la memoria de los procesos vigilados:** cada 3 s solo comprueba que sigan vivos (`is_alive`). La memoria de las sesiones propias sigue igual.
  - **Las pruebas** lanzan el `claude` falso con un enlace llamado `claude` (`CLAUDE_PROGRAM`), como lo lanza cmux.
- **Límites conocidos, que esta comprobación no ve:**
  - `claude --continue` (o `-c`): retoma la última conversación de la carpeta sin decir cuál;
  - `claude --resume <nombre>`: el valor es un nombre, no el id;
  - `/clear` o `/resume` dentro de la sesión: cambia de conversación mientras la línea de comandos sigue nombrando la de antes;
  - un `claude` lanzado con otro nombre de programa.
  - En esos casos el lock de lithemux sigue protegiendo lo que abre lithemux, pero no lo que abrió otro.

## D-61 · Paleta y teclado

*2026-11-22, bloque 3B, §3.5.*

- **cmd+p abre la paleta:**
  - busca entre todas las sesiones por nombre, slug, categoría (nombre o slug) y rol, sin distinguir mayúsculas ni tildes;
  - ↑/↓ mueven la selección y dan la vuelta en los extremos;
  - Enter, o un clic, salta a la sesión igual que un clic en su tarjeta: la muestra y la despierta si hibernaba;
  - Esc, o un clic afuera, la cierra y devuelve el foco a la terminal.
  - Muestra como mucho 50 resultados, con la categoría y el estado de cada uno.
- **El orden** lo decide una función pura (`palette/ranking.rs`):
  - **exacta:** un campo igual a lo buscado;
  - **prefijo:** un campo que empieza por lo buscado, o que tiene una palabra que empieza por eso. Lo de la palabra se agregó para que «api» encuentre «Revisar la api» antes que «Capitán»;
  - **aproximada:** las letras de la búsqueda aparecen en orden, sin contar los espacios, también a lo largo de «categoría + nombre». Así, «sel rev» encuentra «Revisión» de Selektal;
  - el desempate es por actividad reciente, y después por título.
  - El texto se pliega una sola vez al abrir la paleta: la primera versión, que lo plegaba en cada tecla, tardaba 24 ms por búsqueda con 1.000 sesiones en debug.
- **Atajos nuevos** (`app_shell/session_keys.rs`). Son letras o flechas, que no dependen de la distribución del teclado (D-38):
  - `cmd+p`: la paleta;
  - `cmd+alt+↓` / `cmd+alt+↑`: la sesión siguiente o anterior en el orden de la barra lateral. Una categoría plegada se salta, y al llegar a un extremo da la vuelta;
  - `cmd+shift+m`: el menú de la sesión a la vista. Se abre arriba en la barra lateral, porque la tarjeta puede no estar a la vista.
  - Los cuatro están también en el menú View.
- **El menú contextual toma el foco al abrirse,** ya sea con clic derecho o con el teclado:
  - Esc lo cierra y devuelve el foco a lo que está a la vista;
  - ↑/↓ recorren las entradas y Enter ejecuta la marcada.
  - Así se resuelve el pendiente de la Fase 2: antes, Esc llegaba a la terminal.
- **Ronda de correcciones del 3B:**
  - **La paleta** se desplaza para que la fila seleccionada quede siempre a la vista (`ScrollHandle`). Pliega las tildes con la misma función de `core` que hace los slugs, así que también quita las escritas detrás de su letra (NFD).
  - **La barra lateral** se desplaza hasta la sesión que gana el foco, venga del teclado, de la paleta o de un clic. Para eso cada tarjeta pasó a ser hija directa de la lista; antes, cada categoría era una columna anidada.
  - **El criterio de la prueba de rendimiento:** 100 sesiones, como dice el plan, en menos de un cuadro (16 ms), en debug y con las demás pruebas corriendo a la vez. Medido: alrededor de 1 ms (9 ms con 1.000 sesiones). El margen es holgado a propósito: la prueba falla ante un cambio de orden de magnitud, no porque la máquina esté ocupada.

## D-62 · Una conversación, una sesión (migración 6)

*2026-11-22, ronda de correcciones del bloque 3B.*

- **La migración 6** crea el índice único parcial `one_session_per_conversation` sobre `sessions(claude_session_id) WHERE claude_session_id IS NOT NULL`. Dos sesiones sobre la misma conversación pierden mensajes, y dos importaciones a la vez podían agregarla dos veces.
- **Una base que ya tiene sesiones compartiendo conversación** no se migra. El error las nombra (`<conversación>: <cat>/<sesión>, …`) y pide dejar una sola de cada grupo; la base queda en la versión 5, intacta.
- **Las bases revisadas,** solo leyendo: la de Jhon (versión 5, 3 sesiones) y `home-b3` de la planificadora (versión 5, 5 sesiones). Ninguna tiene conversaciones compartidas.
- **El repositorio** traduce el rechazo del índice a `SessionError::ConversationTaken`. El de memoria cumple el mismo contrato (`one_session_per_conversation_contract`).
- **Las shells,** sin conversación, no tienen límite.

## D-63 · Un `claude_path` que no sirve detiene el lanzamiento

*2026-11-22, inicio del bloque 3C (arrastrado del 3B). Reemplaza la última frase de la decisión del paso 1 de D-05.*

- **Antes:** si `claude_path` no era ejecutable, el lanzador anotaba una advertencia y seguía con el `claude` del PATH. En la app esa advertencia no se veía: se lanzaba un binario que el usuario no eligió.
- **Ahora:** si `claude_path` está definido, es el único candidato. Si no es una ruta absoluta (la misma validación de `config set` y de Ajustes, `checked_value`) o no es ejecutable, `resolve_claude` falla con `LaunchError::ClaudePathUnusable(<valor tal como está guardado>)` y no consulta ningún shell.
  - Un valor guardado con comillas JSON (`"/ruta/claude"`) no es la ruta que cita: los ajustes se guardan sin comillas.
- **Dónde se ve:**
  - en la tarjeta y en el panel, el texto `error.claude_path_unusable`, en los dos idiomas;
  - en `app.log`, la línea «could not start <sesión>: the claude_path setting is …»;
  - en `doctor`, la línea `FAIL claude`.
- **Tests vistos fallar antes del arreglo:**
  - `a_claude_path_that_is_not_executable_is_an_error_and_no_other_claude_is_looked_for`;
  - `a_claude_path_stored_with_quotes_is_an_error_not_a_fallback`;
  - `doctor_reports_an_unusable_claude_path_and_chooses_nothing`;
  - `session_host_claude_path_test`, en dos variantes. Usa el shell falso que sí encuentra un `claude` en su PATH, y antes del arreglo la sesión quedaba `Running` con ese otro binario.
- **Regla H-011** del lint de hallazgos.
- **Ronda de correcciones del 3C: el motivo.**
  - El error lleva el motivo: `ClaudePathUnusable { value, problem }`, donde `problem` es uno de:
    - `Quoted`: tiene comillas;
    - `NotAbsolute`: no empieza en `/`;
    - `Missing`: no hay nada en esa ruta;
    - `Directory`: es una carpeta;
    - `NotExecutable`: el archivo no se puede ejecutar.
  - Lo decide `claude_path_problem` (dominio de `launch`, puro). Lo que hay en disco llega por `ShellProbe::path_kind`.
  - Antes, `"/bin/sh"` con comillas se describía como «no es un ejecutable», aunque `/bin/sh` sí lo es.
  - Cada motivo tiene su texto, en los dos idiomas. Dice qué arreglar y que una ruta vacía usa el `claude` del PATH.
  - **Ajustes** muestra el valor tal como está guardado, aunque no sirva, con el mismo texto debajo, en el color de aviso. Antes, `Preferences::from_stored` lo trataba como vacío y el campo aparecía en blanco. `claude_path` es el único ajuste que se muestra así: los demás siguen cayendo a su valor por defecto.


## D-64 · Spike del navegador: `wry`, un crate aparte y una excepción de `unsafe`

*2026-11-22, bloque 3C (§3.7). Excepción de `unsafe` aprobada por la planificadora solo para el spike.*

- **Acceso a la ventana.** gpui (rev d01b134) implementa `raw_window_handle::HasWindowHandle` para `Window`. Devuelve un `AppKitWindowHandle` con el NSView de gpui, que es subvista del contentView de la ventana. Es la vía documentada; no hizo falta nada privado de gpui.
- **`wry` =0.57.2** (Tauri, MIT/Apache-2.0) crea el `WKWebView` como subvista de ese NSView (`build_as_child`).
  - Trae lo necesario sin `unsafe` en nuestro código: `set_bounds`, `set_visible`, `focus`, `focus_parent`, un script de inicio y un manejador de mensajes.
  - Se fijó la 0.57.2 (23-oct-2026) porque la 0.57.3 tenía 12 días, menos de las dos semanas pedidas.
  - Sus dependencias en macOS son `cookie`/`time`, `dirs`, `dpi`, `http` (solo tipos), `url` y la familia `objc2`; ningún cliente HTTP ni TLS.
  - Cargo.lock suma 47 paquetes, la mayoría de Windows y Android, que no se compilan en macOS. Ninguna versión existente cambió.
  - Compila con las Command Line Tools: no hace falta Xcode completo.
- **El único `unsafe`.** `wry` no deja apagar el aviso de sitios fraudulentos (Safe Browsing) ni elegir el almacén de datos, pero acepta una `WKWebViewConfiguration` propia. En `objc2-web-kit` 0.3.2 todos sus métodos son `unsafe fn`. Por eso:
  - el crate aparte `crates/webview-spike` tiene `unsafe_code = "deny"`;
  - un único archivo, `src/configuration.rs` (unas 15 líneas sin lógica, con su comentario `// SAFETY:`), lo permite;
  - H-002 se amplió con esa ruta exacta;
  - el test de lints exige al crate la misma tabla del workspace, con `unsafe_code` como única diferencia;
  - `app`, `cli` y `hook` siguen en `forbid`.
- **Fuera del release.** El feature `webview-spike` de la app está apagado por defecto. El crate es miembro del workspace, así que Clippy y los tests lo revisan, pero solo entra en el binario con `--features webview-spike`.
  - Comprobado con `otool -L`: el `lithemux-app` de release normal no enlaza WebKit; el del spike sí.
- **Forma en la app** (`crates/app/src/browser_spike/`):
  - la pestaña del navegador es una pseudo-pestaña por panel, que no se guarda en la disposición;
  - un `canvas` de gpui mide en cada cuadro el área de contenido del panel y coloca la página allí, en píxeles lógicos;
  - la página se oculta cuando su pestaña no está elegida o algo de gpui se dibuja encima: la paleta, el menú contextual o el arrastre de una pestaña;
  - el panel deja de mostrar la página cuando pasa a mostrar otra sesión (barra lateral, pestañas, `cmd+1…9`, mover, terminal nueva), y `cmd+w` cierra la página si es la pestaña elegida.
- **Teclado.** AppKit tiene su propio foco (*first responder*), aparte del de gpui. Por eso:
  - mientras algo tapa la página, el foco nativo vuelve a la vista de gpui, y al destaparse regresa a la página si la tenía. Sin esto, con la página enfocada no se podía escribir en la paleta;
  - mientras una página está elegida, gpui deja su foco en el área de trabajo y no en una terminal, para que los atajos de la terminal no se queden con las teclas;
  - un clic en la página avisa a la app por el manejador de mensajes de WebKit, sin red, y su panel pasa a ser el enfocado.
- **Si es GO,** mantener el `unsafe` en la versión final lo decide Jhon al planificar la pestaña completa. **Si es NO-GO,** se borran el crate, el módulo, el feature, las dependencias y la ampliación de H-002.

## D-65 · Lo que guarda la página, en memoria

*2026-11-22, bloque 3C (§3.7).*

- **Decisión:** el spike usa `WKWebsiteDataStore.nonPersistentDataStore`. Cookies, sesiones, `localStorage` y caché viven en la memoria de los procesos de WebKit y desaparecen al cerrar la pestaña o la app.
- **Por qué:**
  - **Nada fuera de lo nuestro.** El almacén persistente de WebKit para un binario sin bundle se guarda en `~/Library/WebKit/<identificador>` y en `~/Library/Caches`, rutas que lithemux no elige ni puede llevar a su `LITHEMUX_HOME`. Uno con identificador propio (`dataStoreForIdentifier`, macOS 14+) también vive allí.
  - **Lo que se abre es efímero:** servidores locales de desarrollo, documentación, el puerto que detecta la §2.2. Perder la sesión al cerrar es aceptable.
  - **Cero rastro:** el reporte de cero red de la app se completa con que no queda nada del usuario en disco.
- **Comprobado** tras las corridas del spike (con `about:blank` y con localhost, con y sin el aviso de sitios fraudulentos): no hay nada de la app en `~/Library/WebKit`, `~/Library/Caches`, `~/Library/HTTPStorages` ni `~/Library/Containers`.
- **Costo:** quien inicie sesión en una página la pierde al cerrar la pestaña. Si la pestaña completa necesita recordar sesiones, se replantea al planificarla. La opción candidata es `dataStoreForIdentifier`, con la advertencia de la ruta.

## D-66 · Veredicto del spike del navegador: sin NO-GO, GO pendiente de tres pruebas

*2026-11-22, cierre del bloque 3C (§3.7). Lo medido está en `docs/fases/F3-reporte.md`, Bloque 3C.*

- **Cumplen:**
  - 2: oculta y vuelve sin recargar;
  - 3: con la salida de ocultar la página mientras algo de gpui va encima;
  - 5: cero red, con el aviso de sitios fraudulentos apagado;
  - 6: el costo está medido y se explica por qué WebKit no entra en el medidor;
  - 7: `cargo-deny` y Command Line Tools;
  - 8, en su parte de CPU en reposo.
- **Pendientes, sin ningún fallo visto:**
  - el cambio de escala del criterio 1: no hay una segunda pantalla;
  - el criterio 4 y la latencia del criterio 8, que pasaron a la planificadora y a Jhon tras el incidente de las 20:36, con los pasos del Bloque 3C de `F3-prueba-manual.md`.
- **Mientras tanto:** el código queda tras el feature `webview-spike`, apagado por defecto y fuera del release; la pestaña completa no se implementa.
- **Si los tres pasan, es GO:** la pestaña completa se planifica como bloque aparte. Al planificarla, Jhon decide:
  - si se mantiene el `unsafe` de `configuration.rs`, que es lo que apaga el aviso de sitios fraudulentos; sin él, ese servicio del sistema habla con Apple al navegar;
  - si los procesos de WebKit deben terminar al cerrar la última página; hoy siguen vivos hasta que sale la app.
- **Si alguno falla sin arreglo dentro de los 2 días del spike, es NO-GO:** se borra lo que lista D-64 y la §3.7 se queda con abrir el navegador por defecto.

**Límites para el bloque de la pestaña completa** (ronda de correcciones del 3C, de la auditoría; no se arreglan en el spike):
- **Cerrar la última pestaña de sesión** de un panel de una división se lleva el panel, y su página con él, sin aviso: la página no cuenta en `pane.tabs`.
- **Los tooltips de gpui** que caen sobre la página quedan debajo de ella.
- **`set_bounds` de `wry` redondea el tamaño** a puntos enteros: hasta 0,5 pt de desfase con el área del panel.
- **`webview-spike` es miembro del workspace**, así que `cargo build --release` compila `wry` aunque no lo enlace.
- **`pane_browser.rs` mezcla** la vista, las acciones y los temporizadores de medición. Además, varios campos y métodos de `Workspace` pasaron a `pub(crate)` para el spike.

## D-67 · Los ids de panel no se repiten y las páginas siguen a la disposición en cada cuadro

*2026-11-22, ronda de correcciones del 3C. De la auditoría: «página fantasma».*

- **El bug:** borrar la única sesión de un panel de una división (`lithemux rm`, o desde la tarjeta) quita el panel por `follow_the_sessions` → `Layout::keep_sessions`. Ese camino no pasaba por el seguimiento de las páginas, así que el WKWebView seguía visible con su último marco, encima del otro panel, y se quedaba con sus clics.
  - Además, `Layout::next_id` daba `max + 1`: el panel siguiente recibía el id del que se fue y heredaba su página.
- **Arreglo, en dos partes:**
  - **`Layout` recuerda el último id que dio** (`last_id`, con `serde(default)`), y `next_id` nunca da uno menor ni igual.
    - Una disposición guardada antes de esto se abre igual: arranca desde los ids que tiene.
  - **Las páginas siguen a la disposición en un solo lugar**, `Browsers::follow_the_layout(&Layout)`. La llaman:
    - `follow_the_sessions`;
    - el `render` de `Workspace`, en cada cuadro.

    Así, ninguna forma de cambiar la disposición deja una página atrás. Una página solo recibe `show` cuando cambia lo que debe mostrar, para no llamar a AppKit en cada cuadro.
- **Pruebas desde la especificación** («una página nunca queda visible fuera de un panel vivo»): `browser_spike/test/browsers_test.rs`, con una página falsa que recuerda si se ve y si existe, y `workspace/domain/test/pane_ids_test.rs`.
- **Sin regla H-012.** El bug es una omisión: un camino que no llamaba al seguimiento. El lint de hallazgos encuentra patrones que están, no llamadas que faltan, y una regla por nombres de método sería fácil de esquivar sin querer. Lo cubren la estructura (el seguimiento en cada cuadro), los ids que no se repiten y las pruebas.

## D-68 · Un proceso de «open elsewhere» que se vio terminar queda terminado

*2026-11-22, ronda de correcciones del 3C. De la auditoría: «pid reutilizado».*

- **El bug:** la tarjeta y el panel decidían si seguía vivo el proceso que tenía la sesión abierta en otro lado con `is_alive(pid)`, en cada dibujo. Horas después de que ese proceso terminara, macOS puede dar su pid a otro, y la tarjeta volvía a decir «open elsewhere (pid N)».
- **Arreglo:** en cada refresco (3 s), `Live::see_the_holders_go` anota por sesión los procesos que vio terminar (`ended_holders`, en `app_shell/elsewhere.rs`, puro). Uno anotado no vuelve, aunque su pid reaparezca. Un proceso nuevo para la misma sesión, con otro pid, empieza de cero.
- **Por qué así y no con la hora de inicio del proceso:** sirve igual, no necesita leer más del kernel y responde en el mismo tiempo de antes (unos 3 s).
- **Límite:** si el proceso termina y su pid se reutiliza dentro de los mismos 3 s, no se distingue. Es muy improbable.


## D-69 · Filtro de la barra lateral: la coordinadora decide por su categoría

*2026-12-02, bloque 3D, §3.8. Las dudas 1 a 5 se resolvieron con la planificadora antes de escribir la vista.*

- **Dónde vive cada parte:**
  - **La regla es del dominio,** en `core`: `session/domain/sidebar_filter_policy.rs`. Es pura y recibe, por sesión, su categoría, si es coordinadora, si está activa, su título y su slug. Devuelve para cada una si se ve, si va atenuada o si se oculta, y cuenta cuántas muestra cada opción.
  - **El tipo `SidebarFilter`** (all / active / inactive) está en `settings/domain`, con la clave `sidebar_filter`. La acepta también `lithemux config`. No tiene fila en la ventana de Ajustes, porque se elige en la barra.
  - **La app solo traduce** el estado de la tarjeta a «activa» (`Status::is_active`) y arma el árbol filtrado (`sidebar/filter.rs`, sin gpui).
- **Qué es «activa»:** que su programa esté vivo, aquí o en otro lado:
  - abriéndose, reanudándose, cerrándose, trabajando, idle, esperando permiso, un shell corriendo o «open elsewhere»;
  - también una sesión que corre en otra terminal. La app no tiene su fase, pero la base dice working, idle o waiting.
  - **Inactiva** es todo lo demás: hibernada, cerrada, sin iniciar, shell detenido o fallida.
- **La coordinadora manda:** en una categoría con coordinadora, todas sus sesiones cuentan con el estado de ella. Sin coordinadora, cada sesión cuenta con el suyo. Las fijadas siguen la misma regla, aunque se vean arriba.
- **Los números** cuentan lo que mostraría cada opción, con la regla de la coordinadora aplicada y sin el texto. Cada sesión cae en un solo grupo, así que Activas + Inactivas = Todas. Lo comprueba un test.
- **El texto:**
  - busca como subcadena en el título de la tarjeta y en el slug, con el plegado de la paleta (`fold_latin` y minúsculas);
  - el nombre de la categoría no cuenta;
  - la coordinadora de una sesión que coincide se muestra atenuada (opacidad 0,5) como cabecera;
  - una categoría plegada con coincidencias se despliega mientras haya texto, sin tocar el plegado guardado.
- **Categorías vacías:** con un filtro o un texto, una categoría sin nada que mostrar se oculta. Con «Todas» y sin texto, la barra es la de siempre, con sus categorías vacías.
- **Teclado:**
  - cmd+f lleva el teclado a la búsqueda; está también en «Visualización → Buscar en la barra lateral»;
  - Esc vacía la búsqueda y devuelve el teclado a lo que está a la vista;
  - cmd+alt+↑/↓ recorre lo que la barra muestra, con o sin texto, y se salta la coordinadora atenuada. La planificadora corrigió la §3.8, que decía «mientras tenga texto».
- **La búsqueda no se guarda;** el filtro por estado sí.
- **Rendimiento:** la regla es lineal, con un mapa de la coordinadora de cada categoría, porque la barra se redibuja a menudo. Pliega el texto en cada dibujo; con 100 sesiones es despreciable.
- **Ronda de correcciones del 3D** (auditoría independiente):
  - **Todas las reglas, en el dominio.** `sidebar_view` recibe también las categorías, con su plegado guardado. Devuelve, además de cada sesión, si cada categoría se ve y si va plegada. Ahí viven:
    - «con Todas y sin texto todo queda igual»;
    - «una categoría que se queda vacía se oculta», sin contar las fijadas, que se ven arriba;
    - «la plegada se despliega mientras hay texto»;
    - si hay búsqueda (`is_searching`, el `trim`).

    La app solo arma el árbol con lo que devuelve.
  - **El plegado guardado no se toca mientras hay texto.** Elegí que el clic en el nombre de la categoría no haga nada mientras se busca, y que su menú no ofrezca plegar.
    - Plegar solo la vista temporal habría necesitado otro estado en la barra para algo que dura lo que dura la búsqueda.
    - La regla está en `fold_command`, que usan el clic y el menú.
  - **Los espacios repetidos** cuentan como uno, en lo escrito y en el título comparado.
  - **Enter en la búsqueda** abre la primera sesión que se ve, sin contar la coordinadora atenuada, y devuelve el teclado al área de trabajo. Si no hay ninguna, no hace nada.
  - **Los atajos del área de trabajo** (cmd+t, cmd+w, cmd+d, cmd+1…9, cambiar de panel y de pestaña) funcionan con la búsqueda enfocada:
    - el campo lleva el contexto de teclado del área de trabajo;
    - cada acción se le entrega al área de trabajo como si tuviera el teclado (`FocusHandle::dispatch_action`);
    - el teclado se queda en la búsqueda, salvo que la acción lo mueva.
  - **cmd+f cierra primero** la paleta o el menú contextual que estuviera abierto. Con el spike, además, le quita el teclado a la página, como al abrir la paleta.
  - **cmd+alt+↑/↓ parte de la última posición conocida.** Si la sesión en foco ya no se ve (con «Inactivas», al ir a una sesión esta arranca y sale de la barra), el paso busca la más cercana que se vea a partir de donde estaba en el orden completo, y no desde un extremo.
  - **Desplazamiento:** una sesión en foco que un filtro ocultó se olvida como «ya mostrada», así que al volver a verse la barra se desplaza hasta ella (`sidebar/reveal.rs`).
- **Límites que quedan** (de la auditoría; no se arreglan):
  - **Una coordinadora fijada** que encabeza una coincidencia sale atenuada en «Fijadas», lejos de la sesión que coincide. Un test fija ese comportamiento.
  - **La «İ»** (I con punto, del turco) no se pliega a «i»: `fold_latin` no la trata y al pasarla a minúsculas queda «i» con un punto combinante. Ocurre igual en la barra y en la paleta.

## D-70 · «Visualización → Tema»

*2026-12-02, bloque 3D, §3.8.*

- **Un submenú con Sistema, Claro y Oscuro,** marcado el que está en uso, arriba del menú Visualización. Las tres entradas son acciones (`app_shell/theme_menu.rs`) que guardan el valor con `Live::set_setting`, el mismo camino de la ventana de Ajustes y de `lithemux config set theme`.
- **El menú se rehace** cuando cambia el idioma o el tema elegido, y no en cada refresco. Así la marca sigue al tema aunque se cambie desde Ajustes o desde una terminal.
- **Qué guarda cada parte** (corregido en la ronda del 3D; antes decía que el menú y la fila usaban lo mismo):
  - **El menú:** `chosen_by` es el único lugar que dice qué tema elige cada acción. De ahí salen la marca y el valor que se guarda (`stored_by`, con `ThemeChoice::as_str`). Las tres acciones comparten un solo manejador.
  - **La fila de Ajustes:** ofrece los valores de su constante `THEMES`. `as_str` solo da el valor en uso que la fila marca (`value_of`).
  - No comparten código. Lo que ata los dos es un test que compara la constante con lo que guarda el menú real.
- **Comprobación de punta a punta:**
  - **Con tests, desde el menú real** (ronda del 3D; los de antes no recorrían el camino):
    - lo que guarda cada entrada coincide con `THEMES` de Ajustes, en el mismo orden;
    - cada entrada, por el nombre que ve el usuario («Light», «Dark», «System»), guarda en una base real lo que la app lee y pinta con la paleta que ese nombre dice, con macOS claro y oscuro (`tests/integration/theme_choice_test.rs`);
    - el submenú marca el elegido y se dice en los dos idiomas.
    - **Los vi fallar** cambiando a propósito `UseLightTheme` por `UseDarkTheme` en el submenú: fallaron tres. Después volví el cambio.
  - **A mano:** que gpui lo repinte todo sin reiniciar se prueba con la app (`F3-prueba-manual.md`, bloque 3D, paso 4). La ejecutora no abrió la app.
  - **Por qué no un test con gpui:** el proyecto no tiene el arnés de pruebas de gpui (`TestAppContext`), que exige activar su feature `test-support`.
    - Ese feature cambia el árbol de dependencias: suma `proptest`, `postage` y otras, y enciende `x11` y `wayland`. Habría que revisarlo con `cargo-deny` y con la guarda de fuente única.
    - No lo intenté en este bloque; queda propuesto como trabajo aparte.
- **El selector de Ajustes existía,** en la tercera fila, desde D-51. Lo que faltaba era encontrarlo, y para eso es el menú.

## D-71 · Dictado: botón de micrófono que abre el dictado de macOS

*2026-12-02, bloque 3F, opción A del plan. Rama `feat/dictado`.*

- **Qué hace.**
  - Cada panel tiene un botón de micrófono en su barra de pestañas, junto a «+». Desde el 3F-b es un ícono SVG; antes era un emoji.
  - También están «Edición → Dictar» y el atajo **cmd+alt+M**.
  - El botón pone el foco en su panel; el menú y el atajo usan el panel que ya tenía el foco. El teclado pasa a la terminal que se ve ahí y la app le pide a macOS que empiece a dictar.
  - **Un solo camino** (ronda de correcciones):
    - el botón, el menú y el atajo envían la misma acción, `Dictate { pane }`;
    - el botón la despacha con su panel; el menú y el atajo, sin panel;
    - la ventana principal la atiende: cierra la paleta y llama a `Workspace::dictate`;
    - dónde cae el texto lo decide una sola función pura, `dictation_target`.
- **El atajo: cmd+alt+M.**
  - No lo usa la app. Va con letra, la misma tecla en cualquier distribución (D-38).
  - No tiene contexto de teclado: funciona igual con el teclado en la búsqueda de la barra lateral o en la paleta, que se cierra primero.
  - **Corregido:** Apple documenta ⌥⌘M como «minimizar todas las ventanas de la app». lithemux no tiene esa entrada, y como los menús son de gpui, macOS no la añade, así que el atajo queda libre aquí. Quien lo espere por costumbre minimizará en otras apps y aquí dictará. La planificadora puede cambiarlo.
  - Un test impide que choque con cualquier atajo de la app: área de trabajo, sesiones, barra de menús, copiar y pegar.
  - El texto del botón ya no lleva el atajo escrito; el menú lo muestra a su lado.
- **Cuándo no se dicta,** con avisos distintos:
  - un panel sin pestañas: «Abre una sesión en este panel para dictar en ella»;
  - una sesión cuyo programa no corre aquí (arrancando, terminada, fallida, abierta en otro lado): «Esta sesión no está corriendo»;
  - el botón de un panel que ya no existe: nada, ni aviso ni cambio de foco.
- ~~**Con el spike,** si el panel mostraba una página, vuelve a la terminal antes de dictar.~~ **Desde la unión con el navegador del 3H** (7-dic-2026), ver «Con el navegador» más abajo.
- **La barra de botones del panel no se recorta** (hallazgo de la planificadora en el `.app`). Con dos pestañas solo se veía «+». Ahora los botones nunca ceden su sitio: las pestañas se estrechan y después se desplazan. Esto reemplaza el punto de D-47 «en un panel estrecho mandan las pestañas». El micrófono va justo después del «+».
- **El `unsafe`, en `crates/macos-dictation`.**
  - Es un crate nuevo con `unsafe_code = "deny"` y un solo `#[allow(unsafe_code)]`, en la función `start_dictation` de `src/start.rs`, como el spike del navegador (D-64).
  - H-002 se amplió con esa ruta exacta, y la guarda de los lints del manifiesto revisa ahora también este crate.
  - **No hay dependencias nuevas:** `objc2` 0.6.5 y `objc2-app-kit` 0.3.2 ya llegaban con `gpui_macos`. `Cargo.lock` solo suma el crate propio.
  - **Jhon decide si acepta este `unsafe`.** Sin él, se borran el crate, el botón, el menú y la ampliación de H-002, y queda la tecla de dictado del sistema.
- **Cómo se llama al dictado.**
  - El plan decía `[NSApp startDictation:nil]`. `startDictation:` no figura en la API pública de `NSApplication`: es la acción de la entrada «Iniciar dictado…» que macOS añade a los menús Edición.
  - Por eso se envía como lo hace esa entrada: `sendAction:to:from:` sin destino, por la cadena de respuesta. Sube desde la vista con el teclado hasta la aplicación.
  - Ese envío dice si alguien atendió la acción. Si nadie la atiende, no hay excepción de «método desconocido», y el panel muestra «macOS no inició el dictado. Actívalo en Ajustes del Sistema → Teclado → Dictado».
  - Se llama dos cuadros después de mover el foco, para que la terminal ya esté dibujada como cliente de texto cuando el sistema la busque.
  - **Fuera de todo préstamo de gpui** (auditoría, importante).
    - Al principio se llamaba dentro de `on_next_frame`, con el `App` de gpui prestado. AppKit puede llamar de vuelta a la vista en ese momento (`selectedRange`, `firstRect`), y gpui respondería sin datos.
    - Con el dictado apagado, la alerta de macOS abre su propio bucle de eventos, y un evento dentro de él podía reventar con «RefCell already borrowed».
    - Ahora va en una tarea aparte (`spawn_in`), que corre desde el bucle principal sin préstamos, como hace gpui con llamadas parecidas en su código de macOS.
- **Nunca se envía Enter.**
  - Nada del dictado escribe en el programa: el texto entra por el cliente de texto de la terminal (`ime.rs`), como lo tecleado.
  - Dictar «nueva línea» da un salto de línea dentro del texto, y en un shell o en Claude Code eso enviaría lo escrito. Por eso `Composition::commit` cambia todo salto de línea que llegue como texto (`\n`, `\r`, U+2028…) por un espacio. Es uno por uno, para que los desplazamientos UTF-16 del sistema sigan valiendo.
  - **El tabulador también** se vuelve espacio. En un shell completa lo escrito, y en Claude Code tiene su propio efecto. Es una tecla con efecto, no texto, y ningún IME la entrega.
  - Solo la tecla Return, que no pasa por ahí, envía. Ningún IME ni el menú de acentos entrega saltos de línea, y pegar va por `paste.rs`.
- **El texto provisional no llega al programa.** Verificado en `ime.rs`:
  - `replace_and_mark_text_in_range` (`setMarkedText`) solo guarda el texto en composición y no envía nada;
  - lo único que escribe en el pty es `replace_text_in_range` (`insertText`), con el texto definitivo;
  - ~~`unmark_text` descarta lo provisional sin enviarlo.~~ **Corregido en el 3F-b:** `unmarkText` de AppKit significa aceptar el texto marcado tal como está, y ahora lo escribe.
  - ~~**Al perder el foco,** la terminal descarta lo que estaba componiendo.~~ **Corregido en el 3F-b:** lo confirma. Ese descarte borraba lo dicho al pulsar el botón (H-013).
  - **Límite que queda.** Hay una sola vista nativa por ventana, que es el único cliente de texto que ve macOS. Si el foco cambia por programa a media frase, el `insertText` final de esa frase cae en lo que tenga el foco después. Pasa al seguir una sesión (`follow_the_sessions` → `focus_what_is_shown`) o al cerrar la sesión desde la CLI. lithemux no puede pedirle a macOS que cancele un dictado en curso. El paso nuevo de la guía lo mide. **Desde el 3F-b,** la terminal que pierde el foco confirma lo dicho, pide al sistema que suelte su composición y, si la app había pedido el dictado, lo termina con `stopDictation:`.
  - Lo cubre un test que marca un texto creciente y comprueba que solo el definitivo produce bytes.
- **Privacidad.** lithemux no abre conexiones: el dictado es de macOS. En Apple Silicon el español se reconoce en el equipo, y con «Mejorar Siri y Dictado» apagado Apple no guarda nada. La guarda de dependencias sigue sin clientes HTTP.
- **Posible entrada doble.** macOS puede añadir por su cuenta «Iniciar dictado…» al menú Edición, porque reconoce las acciones de copiar y pegar. Si aparece junto a «Dictar», hacen lo mismo. Jhon lo mira en la prueba a mano.
- **Detener con el mismo botón** (3F-b, 2026-12-07; Jhon probó a959493).
  - **El bug.** Al pulsar el botón para detener el dictado se borraba lo dicho. El registro (`LITHEMUX_IME_LOG`) mostró 51 caracteres marcados, luego `focus false` (el clic) y `focus true`, y nunca llegó `replace_text_in_range`. El clic le quitaba el foco a la terminal, y `on_blur` descartaba lo marcado. Cuando Jhon terminó con la tecla del sistema, macOS sí mandó el texto definitivo.
  - **Perder el foco confirma**, como hace `NSTextView`:
    - lo marcado se escribe en el pty de esa terminal con `Composition::confirm`, con las reglas de `commit`: sin saltos de línea y nunca Return;
    - después, en una tarea aparte y fuera de todo préstamo de gpui, la app le pide al sistema que suelte su composición con `discardMarkedText` del `NSTextInputContext` actual. Esa API es segura en `objc2-app-kit` y no amplía el `unsafe`; solo suma la característica `NSTextInputContext` al crate, que ya estaba en `Cargo.lock`;
    - si la app había pedido el dictado, también lo termina (ver abajo), para que no siga escribiendo en el panel que recibe el foco;
    - **el eco** (auditoría, 3b): lo confirmado al perder el foco se guarda con su instante, en un lugar que ve la terminal que recibe el foco (`echo_guard.rs`). Si en 1 s o menos el sistema da ese mismo texto como definitivo a una terminal que no estaba componiendo nada, se descarta una vez.
  - **Un dictado empezado con la tecla de macOS no se detiene al cambiar de panel** (auditoría, 6). La app no lo pidió y no le manda `stopDictation:`: confirma lo marcado, suelta la composición, y el dictado del sistema puede seguir escribiendo en el panel nuevo.
  - **`unmark_text` confirma** por la misma razón, y cuenta como fin del dictado.
  - **Si el sistema repite el texto** sobre el rango que tenía marcado (auditoría, 1):
    - con el mismo texto no se manda nada;
    - con otro texto, se borra lo confirmado con DEL y se escribe el nuevo;
    - para eso, `confirm` agrega lo marcado a lo ya escrito en vez de reemplazarlo, así el rango del sistema, que empieza después de lo tecleado antes, sigue coincidiendo;
    - sin rango, en la misma terminal, saldría dos veces. Lo evita el orden del botón (abajo), y al perder el foco lo evita el eco.
  - **Una tecla muerta pendiente** (`´`) también se confirma al hacer clic en otro lado: se escribe `´`, como en una vista de texto de macOS.
- **El botón alterna** (3F-b).
  - **Dictado en curso** en un panel: la app lo pidió y no vio su fin. El texto marcado solo no cuenta (auditoría, 4): una tecla muerta, un IME o la tecla de dictado de macOS también marcan texto, y ahí el botón inicia un dictado en vez de «detenerlo».
  - **Si hay un dictado en curso en ese panel, el clic lo detiene,** sin cambiar el foco y en este orden (auditoría, 3a):
    1. termina el dictado enviando `stopDictation:` por la cadena de respuesta, la acción que `NSApplication` responde junto a `startDictation:`. Se comprobó con `NSApplication.instancesRespond(to:)`;
    2. le pide al sistema que suelte su composición (`discardMarkedText`);
    3. lo que el sistema dé como definitivo llega por su camino normal, una sola vez;
    4. 150 ms después, la terminal confirma lo que siga marcado. Si el sistema lo repite sobre el mismo rango, no se manda nada;
    5. no vuelve a llamar a `startDictation:`.
  - **Un doble clic rápido** (auditoría, 10): cada inicio lleva un token. El `startDictation:` diferido comprueba que siga vigente, así que una parada que llega antes lo cancela.
  - Si no hay dictado en curso, lo inicia como antes. Lo mismo hacen «Edición → Dictar» y cmd+alt+M sobre el panel con foco.
  - Lo decide una política pura, `dictation_step`, sobre la de destino (`dictation_target`). Un dictado en otro panel no cuenta: ese panel pierde el foco y con él su dictado.
  - **El clic ya no quita el foco.** El botón hace `prevent_default` en el mouse down, así la terminal conserva el teclado hasta que la acción decide si detener. Sin esto, la pérdida de foco terminaría el dictado antes, y el clic lo volvería a iniciar.
  - **`stopDictation:`** sale de la misma función con `unsafe` que `startDictation:` (`send_to_the_responder_chain` en `start.rs`). Sigue habiendo un solo `#[allow(unsafe_code)]` y en el mismo archivo. Igual que `startDictation:`, no está en los encabezados públicos.
- **Cuándo se da por terminado el dictado.** macOS no tiene una API pública que avise. Señales elegidas, en orden de confianza:
  1. el botón, el menú o el atajo lo detienen;
  2. la terminal pierde el foco: cambio de panel, clic en otro lado o cambio de pestaña;
  3. el sistema confirma lo que componía, con `insertText` o `unmarkText` sobre texto marcado. Es lo que hace al terminar con la tecla de dictado;
  4. Esc llega a la terminal, o algo borra la composición;
  5. la pestaña se cierra, o la terminal cambia o desaparece: se confirma lo dicho y se envía `stopDictation:`;
  6. el programa de la sesión termina: el botón deja de verse presionado;
  7. **silencio:** 30 s sin texto marcado nuevo (`listening.rs`). macOS deja de escuchar tras un silencio sin avisar a nadie, y la planificadora pidió preferir un falso «terminó» a un botón presionado para siempre.
- **Límites: cuándo el estado puede desfasarse.**
  - **Dictado continuo.** Si macOS confirma una frase y sigue escuchando, la app ya lo dio por terminado. El botón se suelta mientras el micrófono del sistema sigue abierto, y un clic inicia otro dictado.
  - **Lo que borra la composición** (Esc, una tecla que va al programa, pegar, ⌫ sobre una selección) avisa al botón y, si había texto marcado, le pide al sistema que lo suelte, en diferido y fuera de los préstamos de gpui (auditoría, 5).
  - **Silencio más corto.** Si macOS para antes de 30 s sin haber oído nada, el botón queda presionado hasta que se cumplan. Un clic en ese rato «detiene» algo que ya no corría; no hace daño, solo cuesta un clic más.
  - **Silencio más largo.** Si macOS escucha más de 30 s sin marcar nada, el botón se suelta antes de tiempo, y un clic iniciaría otro dictado.
  - **Esc** que el sistema consume no llega a la terminal. Cuenta igual si el sistema confirma o deja de marcar.
  - **`discardMarkedText` y `stopDictation:`** se probaron solo para ver que existen y compilan. Que el texto aparezca una sola vez y que el micrófono del sistema se cierre lo verifica Jhon con la voz.
- **Se ve presionado, no solo resaltado.**
  - Mientras dicta, el botón tiene fondo de acento, ícono en `on_accent` y un borde de 1 px del color de la ventana, como un botón alternado. Se ve igual con o sin el puntero encima.
  - Al pasar el puntero, en cambio, solo toma `surface_active`.
  - Los colores salen de `Palette::pressed()`. Un test exige 4,5:1 del ícono sobre ese fondo en las siete paletas (H-012) y que el fondo sea distinto del de `hover`.
  - Se descartó el ícono en acento sobre `surface_active`, porque no llega a 4,5:1 en `graphite` (2,6), `sand` (3,3), `mist` (3,5) ni `paper` (4,1).
  - Solo se ve presionado el botón del panel cuya sesión en pantalla está dictando.
  - La etiqueta dice «Stop dictation» / «Detener dictado».
  - La terminal emite `DictationChanged` cada vez que cambia su estado, y el área de trabajo se repinta solo entonces.
- **Con el navegador del 3H** (unión de `feat/dictado` en `main`, 7-dic-2026).
  - **Una página al frente no se dicta.** `dictation_target` da `PageOnShow`, y el panel dice «Este panel muestra una página: muestra una sesión para dictar en ella». No se escribe en la página ni en la terminal oculta detrás. El botón igual le da el foco a su panel.
  - **Darle el teclado a una página** termina el dictado de las terminales como si perdieran el foco: lo dicho se confirma en su terminal, nunca en la página (`let_the_terminals_go`).
  - **Por el teclado** (cmd+N, NextTab, NextPane, la pestaña de la página, abrir una página): la página toma el teclado solo **después** de que el sistema soltó el dictado (auditoría de la unión, 1). `give_a_page_the_keyboard` retiene el teclado (`Browsers::hold_the_keyboard`), y en una tarea fuera de los préstamos de gpui manda `discardMarkedText` y `stopDictation:`, con la vista de gpui todavía como primer respondedor. Recién entonces lo libera, y el WKWebView pasa a ser el cliente de texto. Todos esos caminos pasan por `focus_what_is_shown`.
  - **Límite: un clic en la página.** WebKit toma el teclado en el mismo clic, antes de que la app se entere. Lo dicho ya se confirmó en la terminal, pero si macOS aún tuviera el texto final y lo entregara a WebKit, la app no lo ve. Jhon lo comprueba en el paso 14.
  - Los tooltips de los botones con ícono son los que no se tapan junto a una página (`tooltip::over_pages`).
- **El ícono es SVG.**
  - Es un micrófono propio de trazo simple, `crates/app/assets/icons/microphone.svg`, de 16 px, sin licencia de terceros.
  - Se pinta con `text_color`, así que sigue al tema.
  - Va embebido en el binario con `include_bytes!` en un `AssetSource` (`app_shell/assets.rs`) registrado al crear la aplicación. No se lee nada del disco en tiempo de ejecución.

## D-72 · Variantes de color por modo

*2026-12-02, bloque 3G. El número D-71 es del dictado, en la rama `feat/dictado`.*

- **Qué se guarda.**
  - `theme` sigue siendo el modo.
  - `dark_colors` (`graphite`, `midnight`, `forest`, `ember`) y `light_colors` (`paper`, `sand`, `mist`) eligen la paleta de cada modo.
  - Por defecto, `graphite` y `paper`: las paletas de hoy, con sus mismos valores, que fija un test.
  - Un valor desconocido en la base cae a la paleta por defecto sin error, como los demás ajustes.
- **Dónde vive cada cosa.**
  - **`core`, en `settings/domain`:**
    - los tipos (`colors.rs`: `DarkColors`, `LightColors` y `Appearance`, que es el modo con su paleta);
    - la política pura que los resuelve (`appearance_policy.rs`). Con «sistema», macOS decide el modo y se usa la paleta elegida para ese modo.
  - **La app:**
    - pone en uso una `Appearance` (`theme::use_appearance`, un `AtomicU8` en lugar del antiguo `AtomicBool`);
    - toma de ella la paleta de la interfaz y los colores de la terminal (`theme::scheme_of`). Los datos van en `theme/dark_schemes.rs` y `theme/light_schemes.rs`.
- **La terminal.**
  - Cada paleta trae fondo, texto, cursor, selección y sus 16 ANSI (`TerminalColors`). El fondo es el mismo que el de la ventana.
  - **`theme` es dueño de todos los colores** (ronda de correcciones): los juegos de ANSI viven en `theme/ansi.rs`, y `terminal_view/palette.rs` solo lee los de la paleta en uso.
  - Hay tres juegos:
    - `DARK_ANSI`, el de hoy, para las cuatro oscuras;
    - `LIGHT_ANSI`, el de hoy, para `paper`;
    - `CLEAR_LIGHT_ANSI` para `sand` y `mist`: el amarillo (3 y 11) pasa a `#7f6200` y el cian (6 y 14) a `#237479`.
  - Los tests piden 3:1 a los seis colores y sus versiones brillantes sobre cada fondo, y 4,5:1 en las claras nuevas. `paper` y `graphite` no cambian: el amarillo de `paper` sigue en 4,2.
  - **Selección.** La de `sand` pasó a `#e6c79a` y la de `mist` a `#b3cdee`, porque con 1,32:1 y 1,40:1 sobre su fondo apenas se veían. Un test exige 1,5:1, y la de `paper` está en 1,58.
- **Colores.**
  - Los fondos y acentos son los del plan.
  - `sand` lleva el acento un poco más oscuro (`#a65a17` en lugar de `#b5651d`), porque el blanco sobre `#b5651d` da 4,3:1.
  - **Los colores de estado se distinguen** (auditoría). Los puntos de las tarjetas usan `attention`, `working`, `accent` y `danger`, y un test exige entre cada par una diferencia CIEDE2000 de 15 o más. La fórmula está comprobada con los pares de referencia de Sharma, Wu y Dalal. Para llegar a esa diferencia se movieron tres colores, y los acentos del plan se quedaron:
    - en `forest`, `working` pasa a `#9ccc65`, porque contra el acento daba 5,0;
    - en `ember`, `danger` pasa a `#ff6b7a`, que contra el acento daba 12,4;
    - en `sand`, `attention` pasa a `#665000`, que contra el acento daba 14,7.
  - En las oscuras de acento claro (`midnight`, `forest`, `ember`), el texto sobre el acento es oscuro.
  - Todas las paletas pasan los tests de contraste de la §2.6, ahora sobre la lista completa:
    - cada color de texto sobre cada fondo llega a 4,5:1, y el texto sobre la ventana a 7:1;
    - el texto sobre el acento y la insignia llega a 4,5:1;
    - en la terminal, el texto sobre el fondo llega a 7:1, y sobre la selección y el cursor a 4,5:1.
  - Esos tests recorren `DarkColors::ALL` y `LightColors::ALL` con `scheme_of`, cuyo `match` es exhaustivo: una paleta nueva no puede saltárselos.
- **Dónde se elige:**
  - **«Visualización → Tema»:** los tres modos, un separador y los submenús «Colores oscuros» y «Colores claros» (`app_shell/colors_menu.rs`). Cada entrada guarda con `Live::set_setting`, como Ajustes. El menú se rehace cuando cambia el idioma, el modo o una de las paletas.
    - **Una sola acción** (ronda de correcciones): `UseColors(Appearance)`, con un solo manejador. Las entradas salen de `theme::every_appearance`, así que una paleta nueva tiene su entrada y su manejador sin tocar ninguna lista.
  - **Ajustes:** una fila por modo, debajo del tema. Las opciones salen de la misma lista, y las etiquetas, de un `match` exhaustivo.
  - **El mensaje de error** de `lithemux config` para una paleta que no existe se arma desde `ALL`.
  - **La línea de órdenes:** `lithemux config set dark_colors midnight`.
  - Un test de integración comprueba, contra una base real, que el menú y Ajustes ofrecen lo mismo y que cada entrada pinta con la paleta que nombra.
- **En vivo y al arrancar.**
  - El cambio se aplica como el del modo: `Live::reload` → `follow_the_settings` → `use_appearance`, y todo se repinta, también las terminales, que leen sus colores al dibujar.
  - Al arrancar, `Live::new` lee los ajustes y pone la paleta en uso antes de abrir la ventana (`run.rs`), así que el primer cuadro ya sale con ella.
  - Que la ventana nativa no se vea blanca un instante antes de ese cuadro no se puede probar sin abrir la app: va en la guía.
- **Hover sobre el acento** (auditoría, importante). El botón «Abrir»/«Reanudar» pasaba al fondo de acento con el texto en `text`: 2:1 en las paletas de acento claro. Ahora usa `on_accent`. No había otro caso; el divisor del split se tiñe y no tiene texto. Regla nueva: H-012.
- **Tests que cambiaron.** Los dos tests de modo de `theme_test` (`is_light_for`) pasaron a la política de `core`, que cubre los tres modos por los dos estados de macOS y por cada paleta. `is_light_for` y `use_light` ya no existen.

## D-73 · `.app` instalable y pid reciclado al arrancar

*2026-12-02, bloque 3E; corregida en la ronda de la auditoría.*

- **`scripts/bundle.sh`** (bash, con `set -euo pipefail`) arma `lithemux.app`:
  - **los binarios:** compila con `cargo build --release --locked` `lithemux-app`, `lithemux-cli` y `lithemux-hook`, sin `webview-spike`, y deja los tres juntos en `Contents/MacOS`. El hook se busca junto al binario que corre;
  - **de dónde salen:** de la carpeta que dice `cargo metadata` (`target_directory`), así que respeta `CARGO_TARGET_DIR` y `build.target-dir`. Antes se tomaban de `target/release` y podían ser viejos;
  - **el icono:** `AppIcon.icns`, generado con `sips` e `iconutil` desde `assets/icon/AppIcon-1024.png`, con los diez tamaños de un iconset;
  - **el `Info.plist`:** el mismo que la planificadora armó a mano, con la versión de `Cargo.toml`. Antes de firmar pasa `plutil -lint`;
  - **`CFBundleVersion` es el hash corto de `HEAD`.** Nombra ese commit aunque haya cambios sin commitear o en stage: no dice que el `.app` sea exactamente ese commit;
  - **la firma ad hoc:** primero los tres binarios y después el bundle, comprobada con `codesign --verify --strict`.
  - Se arma en una carpeta aparte y solo al final reemplaza al anterior de la misma carpeta. Por defecto queda en `target/bundle/`; `--out` lo deja en otra.
- **`--install`:**
  - **Antes de tocar nada:**
    - si la app de esa ruta está abierta (`pgrep -f …/Contents/MacOS/lithemux-app`), se detiene con «quit lithemux before installing». Los hooks de las sesiones vivas apuntan a `Contents/MacOS/lithemux-hook` del bundle, y reemplazarlo debajo de ellas las dejaría sin él;
    - si en `/Applications` hay un bundle con ese nombre que no es de lithemux (su `CFBundleIdentifier` no empieza por `dev.lithemux`), se detiene sin tocarlo. APFS no distingue mayúsculas: `--name Lithemux` es `lithemux.app`, y `--name Safari` sería Safari.
  - **Se arma en una carpeta temporal**, que se borra al terminar, para que Launch Services no encuentre dos copias con el mismo identificador. Por eso `--out` y `--install` no van juntos (`--out /Applications` borraba lo recién armado).
  - **El reemplazo:**
    - copia con `ditto` a `/Applications/.<nombre>.app.new.<pid>` y comprueba la firma de la copia;
    - aparta la vieja, pone la nueva en su sitio y borra la vieja.
    - Si la comprobación o el cambio de sitio fallan, la vieja queda donde estaba.
    - **No es atómico:** entre apartar la vieja y poner la nueva hay un instante sin app en esa ruta. Por eso la app debe estar cerrada.
  - registra con `lsregister -f`;
  - enlaza `~/.local/bin/lithemux` a la CLI del bundle, porque el contexto de la coordinadora usa `lithemux status`. Solo si el nombre es «lithemux», sin distinguir mayúsculas.
- **Versiones de revisión:** `--name "lithemux Dictado" --id dev.lithemux.app.dictation`.
  - Cambian el nombre del `.app`, `CFBundleDisplayName` y `CFBundleIdentifier`; `CFBundleName` sigue siendo `lithemux`.
  - Con un nombre propio, `--install` **no toca** el enlace de la CLI: la de la ruta es siempre la de la app de verdad.
  - El identificador debe empezar por `dev.lithemux.`. El nombre no puede empezar por un punto ni tener `/`, y se escapa para el XML.
- **Cómo se probó.**
  - Se armaron las dos variantes en una carpeta temporal, y las dos pasaron `plutil -lint` y `codesign -v --strict`. El `Info.plist` de la de revisión lleva su nombre e identificador.
  - `--name Safari --out` sobre una carpeta con un `Safari.app` falso (`com.apple.Safari`) se detuvo sin tocarlo.
  - Con `CARGO_TARGET_DIR`, `cargo metadata` da esa carpeta.
  - `-h` sale con 0, y una opción desconocida con 2.
  - **`--install` no se corrió:** la app instalada es la que usa Jhon. Por eso el reemplazo en `/Applications` y la parada con la app abierta no están probados.
- **Pid reciclado** (el hallazgo del reinicio simulado).
  - **Antes:** `settle_what_was_left_running` daba por ajena una sesión cuyo lock guardaba un pid vivo, aunque el sistema se lo hubiera dado a otro proceso (el Dock en la prueba). La sesión quedaba en `idle` sin proceso.
  - **Ahora:** solo es ajena si ese pid es un `claude` de su conversación. Lo dice `runs_conversation`, en `core` (`launch/domain/conversation_in_use.rs`, junto a `conversation_in`), sobre las líneas de comando que lee `read_command_lines_with(&CONVERSATION_FLAGS)`, el mismo lector que «abierta en otro lado».
  - **No se reusa `conversations_held`** (`app_shell/elsewhere.rs`): arma un mapa de conversación a un solo pid, y si dos procesos nombran la misma, como un shell y su subshell, se queda con uno. Aquí hay que preguntar por un pid concreto.
  - **El orden:**
    - primero se lee el pid del lock, porque tomarlo escribe el nuestro encima;
    - después se toma el lock, y si no se puede la sesión es de otro;
    - solo si había un pid vivo se leen las líneas de comando, una vez por arranque, porque listar los procesos cuesta unos milisegundos.
  - **Ante la duda, como antes:** si las líneas de comando no se pueden leer, la sesión se deja como está en lugar de hibernarla.
  - El caso de uso de `core` (`hibernate_what_was_left_running`) ahora le pasa la sesión entera a quien decide, para que sepa su conversación.
  - **Límites:**
    - un `claude` que cambió de conversación por dentro (`/clear`, `/resume`; D-60) sigue nombrando la vieja en su línea de comando. Si quedó huérfano, la sesión se hiberna aunque ese proceso siga vivo;
    - con un `claude_path` cuyo programa no se llama `claude` (un envoltorio con otro nombre), su línea de comando no se reconoce como de `claude`, y un huérfano real tampoco: la sesión se hiberna.

## D-74 · El `unsafe` de `configuration.rs` se queda — pendiente de confirmar por Jhon

*2026-12-03, bloque 3H. Recomendación de la planificadora, implementada como valor por defecto.*

- **Qué:** `crates/webview/src/configuration.rs` sigue siendo la única excepción de `unsafe` del crate (H-002), y apaga el aviso de sitios fraudulentos (Safe Browsing) de WebKit.
- **Por qué:** con ese aviso encendido, WebKit consulta a Apple al navegar, y eso rompe el principio de cero red propia.
- **Además, en el mismo bloque** (auditoría del 3H, 1): `setJavaScriptCanOpenWindowsAutomatically(false)`. En macOS el valor por defecto es sí, y una página podía abrir pestañas sin un clic del usuario. No hace falta un `unsafe` nuevo, pero el bloque ya no es solo del aviso: si Jhon quita el `unsafe`, esta protección queda solo en el filtro de la app.
- **Cambiarlo es barato:**
  - para encender el aviso basta con que la configuración lo pida, porque `FraudWarning` ya es un parámetro de `Page::open` (hoy sale de `LITHEMUX_BROWSER_FRAUD_WARNING=on`, solo para medir);
  - quitar el `unsafe` del todo es borrar ese archivo y dejar que `wry` use su configuración por defecto, que guarda en disco y tiene el aviso encendido.

## D-75 · Lo que guarda la página sigue en memoria — pendiente de confirmar por Jhon

*2026-12-03, bloque 3H. Recomendación de la planificadora, implementada como valor por defecto.*

- **Qué:** como en D-65, cada página usa `WKWebsiteDataStore.nonPersistentDataStore`. Cookies, sesiones y caché se pierden al cerrar la página o la app. En la disposición solo se guarda la URL de cada pestaña.
- **Cambiarlo es barato:**
  - la elección vive en una sola línea de `configuration.rs`;
  - la alternativa es `dataStoreForIdentifier` (macOS 14+), que guarda en `~/Library/WebKit`, fuera del `LITHEMUX_HOME`. Con ella, el criterio 3 de la §3H («sin rastro en disco») dejaría de cumplirse.

## D-76 · Los procesos de WebKit al cerrar la última página — pendiente de confirmar por Jhon

*2026-12-03, bloque 3H.*

- **Medido** con el release, un `LITHEMUX_HOME` temporal, `about:blank` y sin enviar entrada:
  - **con una página** hay tres procesos: WebContent (unos 29 MB), Networking (13 MB) y GPU (27 MB);
  - **al cerrarla** terminan solos WebContent y Networking. El de GPU (unos 20 MB) sigue hasta que sale la app;
  - **sin páginas abiertas** no hay ninguno (criterio 5).
- **El plan suponía «unos cientos de MB» vivos hasta salir.** No es así: con el almacén en memoria por página (D-75), soltar la última página ya termina lo grueso.
- **El proceso GPU:** WebKit no tiene una API pública para terminarlo. Haría falta API privada, o más `unsafe`, y no lo hice. Queda así hasta que Jhon decida.
- **Cambiarlo** sería añadir esa terminación en `Browsers::follow` cuando no queda ninguna página.

## D-77 · La forma de la pestaña de navegador

*2026-12-03, bloque 3H.*

- **Una pestaña más del panel:**
  - vive en `pane.tabs` con un id `page-<n>`, que nunca tiene forma de UUID de sesión, y su URL en la disposición guardada (`pages`, JSON, sin migración);
  - se mueve, se reordena y se cierra con las mismas operaciones que una de sesión;
  - las partes que tratan con sesiones (`active_session`, `visible_sessions`, `close_pane`) dejan fuera las páginas.
- **Carga diferida.** `Browsers::follow` crea la página la primera vez que su pestaña se muestra. Al arrancar, las pestañas guardadas vuelven con su URL sin levantar WebKit hasta que una se ve. Al moverla, la página es la misma y no se recarga.
- **Eventos de la página.** Llegan por un solo canal: clic, título, carga con su dirección (que se guarda), ventana nueva, descarga, navegación rechazada y atajos. Todos vienen de los delegados de WebKit y de su manejador de mensajes, sin red.
- **Adónde puede ir una página.** Solo a `http`, `https` y `about:blank` (`address_policy::may_open`), por un enlace, por sí misma o desde la barra.
  - Cualquier otro esquema se **rechaza con un aviso**; no se abre con el sistema. Abrir `file:` o un esquema de app desde una página sería un riesgo, y el plan dejaba elegir entre las dos salidas.
  - `target=_blank` y `window.open` abren una pestaña nueva en el mismo panel.
  - Las descargas se le pasan al navegador del sistema con `open_in_the_browser`, que solo acepta `http` y `https`.
- **La dirección** (`address_of`) completa `localhost:3000`, `:3000` y `127.0.0.1:8080` a `http://`. Un nombre con punto es un host, y un texto sin esquema ni punto va a `http://localhost/…`. No hay buscador.
- **El teclado mientras la página lo tiene:**
  - AppKit le da las teclas a la página, no a gpui. Por eso `cmd+shift+B` y el zoom (`cmd+=`, `cmd+-`, `cmd+0`) también están en los menús: AppKit atiende un atajo de menú antes que la página;
  - `cmd+1…9`, que no tienen menú, los reenvía a la app un script de inicio de la página, por el manejador de mensajes. Así `cmd+N` desde la página va a la pestaña N, incluida la de sesión que estaba debajo (pendiente del spike).
- **El zoom** es por página, por los niveles de `zoom_policy`, y no se guarda.
- **Tooltips.** Los de la barra de pestañas, los botones del panel y la barra de la página se cuentan mientras están en pantalla (`tooltip::over_pages`), y las páginas se ocultan mientras haya uno, como con la paleta. Los de la barra lateral no ocultan nada, porque casi nunca caen sobre una página.
- **Medio punto.** `set_bounds` redondea a puntos enteros, así que la página se coloca cubriendo su área hasta el punto siguiente (`place_policy::in_whole_points`). Puede montarse medio punto sobre el borde del panel, pero no deja ver una línea de la ventana.
- **El puerto de una tarjeta.** El clic lo abre en una pestaña del panel de esa sesión, o del enfocado si la sesión no tiene pestaña; `cmd+clic` lo abre en el navegador del sistema.

### D-77, ronda de seguridad (auditoría del 3H)

La auditoría comprobó con páginas de sonda que cualquier página podía abrir pestañas sin un clic, quedarse con el teclado y abrir descargas en el navegador del sistema. Cualquier script de una página, aunque esté oculta o en un `iframe`, puede publicar lo mismo que el script de la app. Por eso **cada pedido se compara con lo que la app ve** (`browser/requests.rs`):

- **Clic:**
  - cuenta solo si la página está a la vista, nada la tapa y el puntero está dentro del último sitio donde se colocó (`Kept.place`), porque una página no puede mover el puntero;
  - además, `webview` solo lo informa si en ese momento hay un botón del ratón pulsado (`NSEvent::pressedMouseButtons`, API segura). Sin eso, una página bajo el puntero quieto podía mandar «click» cada 200 ms y quitarle el teclado a una terminal mientras Jhon escribía;
  - **el costo:** un clic tan rápido que el mensaje llegue después de soltar el botón no se cuenta, y el panel no pasa a ser el enfocado.
- **Teclas reenviadas (`cmd+1…9`):** solo de la página a la vista que tiene el teclado.
- **Pestañas nuevas:**
  - WebKit ya no deja abrir ventanas sin un gesto (D-74);
  - la app, además, solo las abre desde la página a la vista, como mucho una por segundo.
- **Descargas:**
  - ya no se abren solas. Se ofrecen en un aviso con «Abrir en tu navegador» e «Ignorar», y solo se abren con ese clic;
  - el aviso solo sale desde la página a la vista que tiene el teclado, como mucho uno cada 2 s.
- **Lo que puede cargar un marco** (`may_load`) es más amplio que lo que abre la barra (`may_open`): además de `http`, `https` y `about:blank`, `about:srcdoc`, `blob:` y `data:`. Se quedan en la caja de arena de la página y nunca llegan al sistema. El aviso de una navegación rechazada solo sale de la página a la vista.
- **El script de la app** corre en todos los marcos, escucha en `window` con captura y habla con el manejador de WebKit directamente, porque `window.ipc` solo existe en el marco principal. Así, un clic dentro de un `iframe` también enfoca el panel de la página, y `cmd+w` no cierra la pestaña de otro panel.
- **Tras un clic en la página,** gpui deja el foco en el área de trabajo, así que el campo de dirección suelta las teclas.
- **Edición:** Deshacer, Rehacer, Cortar y Seleccionar todo entran al menú como acciones estándar de AppKit (`os_action`), con sus atajos, y la página las recibe. La terminal y los campos no hacen nada con ellas, como antes.
- **Tooltips.**
  - Antes un contador ocultaba todas las páginas, y podía quedar pegado si gpui no soltaba la vista.
  - Ahora `TooltipWatch` da un tooltip por visible solo si su vista vive y se dibujó en el cuadro anterior; uno que deja de dibujarse deja de contar al cuadro siguiente.
  - Solo se oculta la página con la que se cruza el área estimada del tooltip, bajo el puntero, y el teclado no se mueve.
- **Otros:**
  - Detener apaga el estado de carga;
  - ↗ se apaga si la dirección no es `http(s)`;
  - `devbox:3000`, `[::1]:3000` y `LOCALHOST` son hosts;
  - el clic en un puerto reutiliza la pestaña del mismo panel con esa dirección;
  - una página que no se pudo crear espera 2 s antes de otro intento, en lugar de reintentar en cada cuadro.
- **Lo que no se pudo:** avisar cuando una carga falla. `wry` 0.57 no informa los fallos de navegación (solo inicio y fin), y hacerlo exigiría un delegado propio de WebKit, es decir más `unsafe`. Detener la carga apaga el indicador.
- **Ganchos de medición en el release.** `LITHEMUX_BROWSER_OPEN`, `LITHEMUX_BROWSER_URL`, `LITHEMUX_BROWSER_CLOSE_AFTER`, `LITHEMUX_BROWSER_QUIT_AFTER` y `LITHEMUX_BROWSER_FRAUD_WARNING` siguen en el binario, para medir procesos y red sin enviar entrada.
  - Solo los lee quien lanza la app con esas variables: `open` y el Dock no pasan variables, así que no los activa una página ni otro usuario;
  - `FRAUD_WARNING=on` es el único que enciende algo que habla con Apple, y solo para medirlo.

**Segunda ronda (reauditoría del 3H, APTO):**
- **Teclas reenviadas:** `webview` solo las informa si la tecla ⌘ está pulsada en ese momento (`NSEvent::modifierFlags_class`, API segura), como hace con el clic y el botón del ratón. La decisión es pura (`message::heard`) y tiene prueba. Sin esto, la página con el teclado podía mandar `key:cmd-N` sin que se pulsara nada y pasar a una pestaña de sesión, y lo escrito caía en esa terminal.
- **La guarda de procesos** (`tests/guards/process_spawning.rs`) marcaba `NSEventModifierFlags::Command`, la tecla ⌘ de AppKit, como si nombrara el constructor de procesos. Ahora deja pasar solo esa ruta exacta. Un `Command` suelto, importado o con alias se sigue marcando, y lo prueban dos ejemplos nuevos: uno bueno, con la bandera, y uno malo, con la bandera junto a un `std::process::Command`.
- **Descarga ofrecida:** la primera oferta se queda hasta que se abre o se ignora. Una página no puede cambiar su dirección justo antes del clic.
- **Pendientes de la prueba manual:**
  - si `window.mouse_position()` está vieja, o si `pressedMouseButtons` es global, un clic en la página de un panel no enfocado seguido de `cmd+w` debe cerrar la pestaña de ESE panel;
  - `tooltip_area` cuando gpui voltea el tooltip junto al borde derecho (botón ↗);
  - el ✕ que queda pegado si una carga falla (`wry` no informa los fallos).

## D-78 · La rueda nunca es teclas, y ⌫ borra la selección del prompt

*2026-12-07, encargo 3F-c, rama `feat/dictado`. Los números D-74 a D-77 están en `feat/navegador`.*

- **La rueda y el touchpad nunca se convierten en teclas** (H-014).
  - **El bug.** En Claude Code, el touchpad mostraba el historial de prompts («History 11/13»). `on_scroll` mandaba flechas arriba y abajo en la pantalla alterna con el modo 1007 (alternate scroll). Jhon quiere el historial solo con las flechas del teclado.
  - **Ahora lo decide una política pura** (`terminal_view/wheel.rs`), en este orden:
    1. si el programa pidió reporte de ratón (1000, 1002 o 1003), la rueda le llega como evento de ratón: botones 64 y 65 en la celda del puntero, como en xterm y Ghostty. Se usa la forma SGR (1006) o la clásica, y la clásica con coordenadas UTF-8 (1005). La clásica no puede nombrar columnas ni filas más allá de 223: ahí dice 223, como hace xterm (corregido en la auditoría del 3F-e: antes no se mandaba nada, y xterm no omite el reporte);
    2. en la pantalla alterna sin reporte de ratón, no hace nada;
    3. en la pantalla normal, desplaza el historial de la terminal, como antes.
  - Se ignora el modo 1007.
  - **El reporte gana también en la pantalla normal.** Un programa que pidió el ratón fuera de la pantalla alterna recibe la rueda, como en xterm.
  - **Solo se reporta la rueda** (reemplazado por D-83, 9-dic-2026: los clics también se reportan). Clics y arrastres siguen siendo selección local aunque el programa haya pedido el ratón: copiar con el ratón importa más que los clics dentro de Claude Code. Si un programa los necesitara, es otra decisión.
  - **Sin modificadores en el reporte.** Shift, Alt y Ctrl no se suman al botón.
  - **Solo en las terminales.** Con una página al frente, WebKit atiende su propia rueda y su teclado: `wheel.rs` y el ⌫ sobre la selección están en `TerminalView`, que no recibe esos eventos. cmd+a, cmd+x y cmd+z de la página son acciones de edición que una terminal no atiende, y no pasan por el borrado de la selección, que solo mira ⌫ sin modificadores.
  - **Un movimiento manda como máximo 64 reportes,** para que un gesto rápido del touchpad no inunde al programa.
  - **La celda del puntero siempre está en la grilla** (auditoría, 7). Con el puntero en el margen o más allá del borde, se toma la celda más cercana (`cell_of.rs`), y el reporte nunca nombra una columna o fila que el programa no tiene.
- **Registro de modos.** Con `LITHEMUX_MODE_LOG=1`, la terminal escribe en stderr cada cambio de la pantalla alterna, de los modos de ratón (1000, 1002, 1003, 1005, 1006, 1007) y de la visibilidad del cursor (25), con nombre y número. Solo nombra modos, nunca lo que escribe el programa. Sirve para saber qué pide Claude Code sin correrlo en pruebas.
- **⌫ con el prompt seleccionado lo borra completo**, como en cmux (`terminal_view/erase_selection.rs`).
  - **Cuándo:** solo con ⌫ sin modificadores y con una selección no vacía que termina en el cursor. Cuenta como tal si termina en la celda del cursor, en el carácter anterior o más allá sobre celdas en blanco: arrastrar un poco de más es lo normal.
  - **Qué manda:** solo DEL, tantos como caracteres tenga la selección, con un tope de 4096. Después limpia la selección. Nunca flechas ni otras teclas.
  - **Cómo cuenta,** pensado para Claude Code, que dibuja su caja con filas «duras»:
    - en la primera fila, los caracteres desde el inicio de la selección hasta el último escrito, sin la sangría si la selección empieza dentro de ella (auditoría, 2). Un triple clic o un arrastre desde el borde sobre «  botón por favor» manda 15 DEL, no 17;
    - en las siguientes, sin la sangría inicial;
    - en la última, hasta el cursor;
    - más uno por cada salto de fila, porque el espacio donde se partió la línea desaparece;
    - por carácter de Unicode, no por byte ni por celda: una letra acentuada o una ancha es un DEL.
  - **Una fila que la terminal partió sola** (la marca WRAPLINE, como en zsh) está llena y sigue tal cual (auditoría, 8):
    - se cuenta completa, hasta la última columna, así que un espacio tecleado al final es un carácter;
    - ese salto no cuenta;
    - los blancos al inicio de la fila siguiente son espacios tecleados, no sangría.
  - **Con el cursor oculto** (DECTCEM apagado), ⌫ hace lo de siempre (auditoría, 9): su lugar no dice dónde escribe el usuario. **Pendiente:** si Claude Code oculta el cursor de la terminal y dibuja el suyo, el borrado de la selección no se aplicará allí. El registro de modos dice ahora si el programa lo oculta («cursor shown (25)»), y Jhon lo comprueba en el paso 12.
  - **Si la selección no termina en el cursor** (texto de la salida de arriba, o una parte del medio), ⌫ hace lo de siempre y la selección se limpia.
  - **Una selección de más de 256 filas** no se toma como un prompt: ⌫ hace lo de siempre.
  - **Límites:**
    - **contar de más solo pasa si la selección empieza en el prompt o antes.** Se cuentan «❯ » y las filas de salida seleccionadas. Un DEL de más al principio del prompt no hace nada, ni en Claude Code ni en zsh;
    - **desde la mitad del texto, el conteo es exacto si ningún corte de fila partió una palabra.** Si Claude Code partió una palabra sin espacio, sobra un DEL por cada corte y se borra un carácter de antes de la selección;
    - una fila vacía dentro del prompt cuenta como un salto de línea;
    - los caracteres combinantes (una tilde aparte de su letra) no se cuentan.
  - Lo cubren tests de la política y otros sobre un emulador real con el prompt de la captura de Jhon.

## D-79 · Cerrar un panel desde su barra

*2026-12-07, encargo 3F-d, rama `feat/dictado`.*

- **El botón.**
  - Va al final de la barra de cada panel, después de ◎, separado por un divisor fino.
  - Su ícono es un SVG propio, del mismo estilo que el micrófono: un panel con una cruz dentro. Así no se confunde con la cruz de una pestaña.
  - **Solo aparece cuando hay más de un panel** (`close_policy::can_close_panes`).
  - Su tooltip dice «Cerrar panel (⇧⌘W)» / «Close pane (⇧⌘W)».
  - Es `flex_none`, como los demás botones: no se corta en un panel angosto (regla «Never cut»).
- **Hace lo mismo que «Cerrar panel» y cmd+shift+W:** llama a `Workspace::close_pane`.
  - **Discrepancia con el encargo,** que decía «no mata procesos». Hoy `close_pane` cierra cada sesión del panel con `Live::close` → `SessionHost::close`, que termina su programa, igual que cerrar sus pestañas una a una.
  - Las sesiones siguen en la barra lateral, sin borrarse. No se pide confirmación, como hoy.
  - Se mantuvo ese comportamiento, que es un solo camino con el atajo y el menú. Si la planificadora quiere que el botón deje los programas corriendo, es un cambio de `close_pane` para los tres caminos.
- **El foco pasa a un panel vecino.**
  - Al cerrarse el panel con foco, el foco va al panel anterior en orden de lectura, o al siguiente si era el primero. Antes iba siempre al primero.
  - Es un cambio de `Layout` en `core` y vale también al cerrar la última pestaña de un panel.
- **cmd+w en un panel sin pestañas** («Open a session from the sidebar, or start a terminal.») cierra ese panel, salvo que sea el único (`close_policy::close_tab_step`).
- **Con las pestañas de página del 3H** (unión en `main`, 7-dic-2026):
  - **cmd+w cierra la pestaña al frente,** sea de sesión o de página (`close_tab_step` usa `active_tab`). Un panel con solo páginas no está vacío, así que cmd+w no lo cierra entero;
  - **cerrar un panel cierra también sus páginas:** `Layout::close_pane` las saca de `pages` y devuelve solo las sesiones, y el navegador suelta sus vistas al seguir el diseño;
  - el foco al panel vecino sigue valiendo;
  - **la barra queda** + micrófono ◫ ⊟ ◎ | cerrar panel, sin recortes en un panel angosto.

## D-80 · Avisos de `serde_json` sin versión corregida (dos, y un tercero en el 3F-e)

*2026-12-07, ronda de la auditoría del 3F-b/c/d, rama `feat/dictado`.*

- **Qué falla.** `cargo deny check advisories` marca `serde_json` 1.0.154 por dos avisos nuevos, sin versión corregida:
  - RUSTSEC-2026-0649: deserializar un `RawValue` desde un `Map` se salta la validación del JSON;
  - RUSTSEC-2026-0650: parsear un `Value` de entrada no confiable puede desbordar la pila.
- **De dónde viene.** Lo traen gpui, `http_client` y `schemars`; la característica `raw_value` la activa gpui. `Cargo.lock` no cambió en estos encargos.
- **Qué JSON parsea la app**, revisado en el código:
  - **el stdin del hook** (`hook_event/domain/hook_input.rs`): lo escribe Claude Code, un proceso local del mismo usuario;
  - **el socket de eventos** (`session_host/event_socket.rs`): un socket Unix con permisos 0600, que lee como máximo 1024 bytes por mensaje. Con eso no hay anidamiento capaz de desbordar la pila. Solo lo escribe `lithemux-hook`;
  - **el diseño guardado** (`workspace/domain/stored_layout.rs`): la base propia de la app;
  - **el archivo de sesión de cmux** (`import/infrastructure/cmux_session_file.rs`): un archivo local del usuario, leído solo cuando él importa;
  - **los textos de la interfaz** son TOML, no JSON. `platform/process/capture.rs` no parsea JSON;
  - **ningún código propio usa `RawValue`.**
- **Nada viene de la red ni de páginas web.** En el navegador (3H), la IPC de las páginas (`crates/webview/src/message.rs`) son textos simples (`click`, `key:cmd-N`) que se comparan sin `serde_json`. `wry` 0.57.2 no depende de `serde_json`.
- **Decisión.** Los dos avisos van a `ignore` de `deny.toml`, con la razón y «review by 2027-03-07», como los de D-15.
- **Hay que revisarlo antes** si la app empieza a parsear JSON de la red o de una página, o si sale una versión corregida de `serde_json`.
- **Un tercer aviso, RUSTSEC-2026-0659** (9-dic-2026, encargo 3F-e). Deserializar directo desde texto JSON un mapa con clave `bool` (`HashMap<bool, …>`) produce comportamiento indefinido si una clave empieza con un carácter no ASCII. Tampoco tiene versión corregida, y gpui fija `serde_json`.
  - **No nos alcanza:** ni la app ni `core` tienen mapas con clave `bool`. Lo comprobé con `grep -rnE '(Hash|BTree|Index)?Map<\s*bool' crates`, sin resultados. Además, todo el JSON que se parsea es local, como arriba.
  - **Decisión:** va a `ignore` de `deny.toml`, con la razón y «review by 2027-03-07», como los otros dos.
  - **Hay que revisarlo antes** si aparece un mapa con clave `bool` que se deserialice desde JSON.

## D-81 · Mover una sesión a otra categoría

*2026-12-07, bloque 3I, rama `feat/mover-sesiones` (PLAN §3I).*

- **Un solo caso de uso** (`session::move_session`) para los tres caminos: arrastre, menú de la tarjeta y `lithemux mv`.
  - Lee y escribe dentro de una transacción `IMMEDIATE` (`SqliteSessionTransaction`, con la forma de la del importador). Escribe la categoría, el slug, el tipo, el orden y el `cwd` en un solo `UPDATE` (`relocate`). Todo lo demás queda como estaba: id, conversación, título, rol, modelo, `keep_alive`, la fijación y su orden, preview, no leídos y avisos.
  - **Mover a la misma categoría** devuelve `None` y no escribe nada. La CLI lo dice y sale con 0.
- **El `cwd` efectivo no cambia nunca.** Una sesión con conversación y `cwd` vacío trabajaba en la raíz de su categoría. Al moverla se le fija esa raíz de origen como `cwd` propio, en la misma transacción. Una terminal (`profile = shell`) no tiene conversación que perder: con `cwd` vacío sigue a su categoría nueva.
- **La coordinadora llega como miembro**, haya o no coordinadora en el destino. Es la regla más simple que nunca choca con `one_coordinator_per_category`, y el origen queda sin coordinadora sin que nadie lo decida a ciegas. La barra y la CLI lo avisan.
- **Un nombre ocupado lleva sufijo** `-2`, `-3`… (`free_slug`, el mismo del importador y de las terminales). Cuenta como ocupado:
  - el slug de otra sesión del destino;
  - el nombre de mensajería `<categoría>-<slug>` de cualquier otra sesión (la política `name_owner` de siempre).

  Un choque de nombres de mensajería lleva sufijo en vez de fallar, porque el usuario no eligió ese nombre: lo trae de la otra categoría.
- **El orden:** la sesión va al final de su lista nueva (`next_sort`). En el origen no se compacta nada: las listas se ordenan por `sort` y los huecos no cambian el orden. El próximo reordenamiento numera desde 1.
- **Una sesión viva** sigue con su proceso, su panel y su lock, que va por id. Su `-n` y su contexto son los del arranque hasta que se reanude.
  - El hook (`LITHEMUX_SESSION_ID`) y el aviso a la coordinadora de la §3.1 identifican la sesión por id. El sonido mira la categoría al momento del evento, así que ya sigue a la nueva.
  - **Límite documentado:** el contexto que el hook entrega en `SessionStart` se arma desde la BD. Si una sesión movida hace `/clear` o `/compact` sin haberse reanudado, recibe el contexto de la categoría nueva, con su nombre nuevo, mientras su `-n` sigue siendo el viejo. Las otras sesiones que la llamen por el nombre nuevo no la encuentran hasta que se reanude. Arreglarlo exige guardar el nombre con que se lanzó (una migración), y no es sencillo: queda así. La barra avisa al mover una sesión activa.
- **En la barra lateral** (`drop_policy`, pura):
  - una tarjeta soltada sobre el encabezado de otra categoría, sobre una tarjeta de su lista o sobre «Sin sesiones» se mueve allí;
  - soltada en su propia categoría, sobre el encabezado no hace nada, y sobre una tarjeta reordena como siempre;
  - la lista de «Fijadas» no es una categoría: soltar sobre ella solo reordena las fijadas entre sí. Una fijada se mueve igual que las demás y sigue fijada en su lugar;
  - solo se resalta un destino válido.
- **El menú** «Mover a categoría ›» abre, donde estaba el menú, la lista de las otras categorías en el orden de la barra. Sin otra categoría, la barra lo dice.
- **Fuera:** la entrada en la paleta cmd+p era opcional y no se hizo. El tablero (`board.md`) de las dos categorías no se toca.

- **Auditoría del 3I** (7-dic-2026):
  - **El aviso del sufijo dice la causa** (`Moved::rename`, `RenameCause`). Hay dos textos:
    - «CATEGORÍA ya tenía una sesión con su nombre»;
    - «su nombre respondería a `<cat>-<slug>`, que ya es de otra sesión».
  - **A una terminal no se le dice «se aplica al reanudar»:** no tiene nombre ni contexto propios. Una terminal sin conversación y con `cwd` vacío sigue la raíz de su categoría nueva, y la planificadora lo aceptó.

## D-82 · La carpeta de cada conversación importada

*2026-12-07, bloque 3I, añadido por la planificadora a partir de una copia de solo lectura de la base de Jhon (PLAN §3I.8). Regla H-015.*

- **El bug.**
  - El importador de cmux tomaba la carpeta de la terminal (`agent.workingDirectory`, `workingDirectory` o `currentDirectory`), que no siempre es la carpeta donde empezó la conversación.
  - Además dejaba `cwd` vacío cuando esa carpeta era la raíz de la categoría, y la sesión heredaba la raíz.
  - En los datos de Jhon quedó una categoría «memory» con raíz dentro de la carpeta de memoria de Claude Code, y tres sesiones sin carpeta propia. Una de ellas tiene su conversación en el proyecto del HOME.
- **Qué cambia:**
  1. **El importador guarda siempre `cwd`.** Busca la conversación con `TranscriptLocator::exists_for` en, por orden, la carpeta de cmux, la raíz de la categoría que la recibe y el HOME. Si no la encuentra en ninguna:
     - guarda la carpeta de cmux;
     - deja en la tarjeta el aviso de que no se encontró la conversación (desde la auditoría, una clave que la barra traduce);
     - la nombra en la salida de la CLI y en la ventana de importación.
  2. **La carpeta de Claude Code** (`CLAUDE_CONFIG_DIR` o `~/.claude`) nunca se propone como raíz. Una sesión que trabajaba ahí va con las del HOME, a elección del usuario, con su carpeta intacta.
  3. **`locate_root` rechaza esa carpeta como raíz** con `CategoryError::ClaudeFolder`, en `lithemux cat add` y en el diálogo de la barra. Hoy la raíz no se edita después de crear la categoría: no hay `cat set --root` que revisar.
  4. **`lithemux doctor`** revisa cada sesión cuya conversación existe y avisa si no está en su carpeta efectiva. Las sesiones sin conversación todavía no cuentan.
     - **`--fix`** busca entre la carpeta que cmux tenga para esa conversación (si el archivo de cmux está), la raíz de la categoría y el HOME, y guarda la primera que tenga el transcript. Si no encuentra ninguna, no toca nada.
     - **`lithemux set <cat>/<sesión> --cwd <dir>`** acepta la carpeta solo si la conversación está guardada para ella; una sesión sin conversación toma cualquiera.
  5. **Mover congela la carpeta** (D-81).
- **Cómo se sabe la carpeta de una conversación.**
  - El principio 4 documenta `~/.claude/projects/<cwd codificado>/<uuid>.jsonl`, pero no cómo se codifica la ruta. Se usa la codificación observada: cada carácter que no es letra ni dígito ASCII pasa a `-`. Así, `/Users/x/.claude/projects/-Users-x/memory` es `-Users-x--claude-projects--Users-x-memory`, que coincide con el nombre que dio la planificadora.
  - Vive solo en `transcript_locator.rs`, la única lectura permitida, y solo comprueba que el archivo exista.
  - Si Claude Code cambia la codificación (por ejemplo, con rutas muy largas), la respuesta es «no encontrado». Eso se convierte en un aviso, nunca en un cambio a ciegas.
- **Una diferencia con los hechos verificados.**
  - El PLAN dice que `--resume <uuid>` encuentra el transcript aunque cambie el cwd, siempre que haya uno solo con ese id. La planificadora dice que desde otra carpeta no lo encontraría.
  - No lo comprobé: las pruebas nunca usan el `claude` real.
  - El arreglo vale igual en los dos casos, porque reanudar desde la carpeta de la conversación es correcto pase lo que pase.
- **La regla H-015** marca, en `modules/import/`, un `cwd:` escrito como `None` o como algo condicional. No ve un `cwd` vacío armado en otra variable; para eso está `import_folder_test.rs`.
- **Los datos de Jhon no se tocaron:** la planificadora los arregla con la CLI, con `doctor --fix` y `set --cwd`.
- **Auditoría del 3I** (7-dic-2026):
  - **La importación nunca usa la carpeta de Claude Code, por ningún camino.** `check_destination` está en `core` y la llaman `apply_import` (por cada sesión), la CLI con `--into` y la propuesta.
    - Rechaza una categoría existente con raíz ahí y una raíz nueva ahí, con `ImportError::ClaudeFolder`.
    - La propuesta trae `claude_rooted`, las categorías con raíz ahí, y `folder_is_claude` por sesión. La ventana no ofrece ni unas ni otra.
  - **El aviso de la tarjeta es una clave,** `CONVERSATION_NOT_FOUND` (`lithemux:conversation-not-found`), y no un texto en inglés. La barra lo dice con `sidebar.conversation_not_found` en el idioma del usuario.
    - `set_cwd` lo borra, así que `set --cwd` y `doctor --fix` lo limpian.
    - Un aviso guardado por la versión anterior de este bloque no existe fuera de esta rama, que nunca llegó a `main`.
  - **`doctor` también reporta las sesiones hibernadas cuya conversación no está en ninguna carpeta conocida.** Una sesión hibernada tiene algo que reanudar, y las importadas llegan hibernadas. Una que nunca arrancó sigue fuera: no tener transcript es lo normal para ella.
  - **`set` valida antes de escribir.**
    - `check_session_folder` comprueba la carpeta sin escribir nada.
    - Los cambios van juntos en una `SqliteSessionTransaction`.
    - Un `--cwd` rechazado, o una coordinadora que choca, deja todo como estaba.
  - **Las rutas se normalizan en `transcript_locator.rs`** antes de codificar la carpeta del proyecto y antes de comparar con la carpeta de Claude Code:
    - `.` y `..` se resuelven;
    - la parte existente de la ruta se canonicaliza (realpath, siguiendo symlinks), porque es la carpeta que ve un `claude` arrancado ahí;
    - la comparación con la carpeta de Claude Code no distingue mayúsculas, porque macOS no las distingue. En un volumen que sí las distinga, `.Claude` contaría como `.claude`, un falso positivo aceptable.
  - **Límite:** los caracteres fuera del BMP (por ejemplo, un emoji en el nombre de una carpeta) se codifican aquí como un `-` por carácter. Claude Code, que corre en JavaScript, probablemente pone uno por unidad UTF-16, es decir dos. Una carpeta así no se encontraría, y eso solo produce un aviso.


## D-83 · Los clics van al programa que pidió el ratón; clic que mueve el cursor y pegar imágenes

*2026-12-09, encargo 3F-e, rama `feat/clic-mueve-cursor` desde `main` 9154788. Reemplaza el punto «Solo se reporta la rueda» de D-78.*

- **Por qué cambia D-78.**
  - Jhon quiere hacer clic en los shells y agentes que Claude Code muestra, como en cmux, y clic en el prompt para corregir una palabra («si oprimo en una parte del texto, me lleve a ella»).
  - Claude Code en pantalla completa dibuja en la pantalla alterna, pide el ratón y lo atiende él mismo. La documentación oficial lo describe en «Use the mouse» (<https://code.claude.com/docs/en/fullscreen.md>): clic en el prompt para ubicar el cursor; clic en filas de agentes y tareas, sugerencias, menús y resultados colapsados; y su propia selección con doble y triple clic, que copia al soltar.
  - El registro de modos de Jhon mostró 1049, 1003 y 1006. En cmux funciona porque Ghostty reporta los clics; lithemux se los quedaba para la selección local, y por eso no se podía hacer clic en los agentes.
- **El botón izquierdo se reporta** si el programa pidió 1000, 1002 o 1003 (`terminal_view/pointer_policy.rs`):
  - presionar es el botón 0; soltar es SGR con «m», o el botón 3 en la forma clásica;
  - con 1002 o 1003, el arrastre con el botón presionado es 32 + botón; con 1003, el movimiento sin botón es 35;
  - solo se reporta cuando cambia la celda, y la celda siempre cae en la grilla (`cell_of.rs`);
  - la forma es la que pidió el programa: SGR (1006), la clásica o la clásica con UTF-8 (1005). La clásica no puede nombrar columnas ni filas más allá de 223: ahí dice 223, como xterm, para la presión, el arrastre, el soltar y la rueda. Así un arrastre o un soltar pasada esa columna nunca se pierde y el botón no queda «pegado» en el programa (auditoría, 3). La codificación es una sola para la rueda y los clics (`mouse_report.rs`);
  - los modificadores no se suman al botón;
  - un clic reportado no hace selección local y limpia la que hubiera;
  - el clic que da foco al panel o a la ventana también se reporta: gpui lo entrega con `first_mouse` y la vista no lo descarta. Según la planificadora, Claude Code lo espera desde 2.1.337 (no lo comprobé);
  - si el botón se suelta fuera de la vista, el programa recibe igual su soltar (`on_mouse_up_out`), en la celda más cercana;
  - **cada presión se empareja con su soltar en una máquina de estados pura** (`pointer_state.rs`, auditoría, 2 y 4). `pointer.rs` solo la llama:
    - el soltar de una presión reportada solo se escribe si el programa sigue pidiendo el ratón. fzf o un menú que se cierra al presionar apagan el ratón, y su soltar no debe caer en zsh como texto (`ESC[<0;…m`);
    - una presión local olvida una presión reportada vieja, cuyo soltar nunca llegó: no se come el soltar de una selección con Shift;
  - un reporte de movimiento no repinta la vista, porque nada de lo que se ve cambió (auditoría, 6);
  - **notas, sin cambio:** el movimiento con el botón derecho presionado se reporta como 35 (movimiento sin botón), porque solo se sigue el izquierdo; y un arrastre que entra desde otro elemento con el botón ya presionado se reporta como movimiento sin botón, porque el programa no recibió esa presión.
- **Shift fuerza la selección local de siempre,** también con doble y triple clic, como en xterm y Ghostty. Ahí ⌫ sobre la selección sigue como en D-78. En pantalla completa el borrado lo decide Claude Code.
- **Los botones derecho y del medio** siguen como antes.
- **cmd+c sin selección local no toca el portapapeles.** `copy` solo escribe si hay texto seleccionado en la terminal, así que lo que Claude Code acaba de copiar con `pbcopy` no se pisa.
- **El entorno no apaga el ratón de Claude Code.** Nada en el repo pone `CLAUDE_CODE_DISABLE_MOUSE` ni `CLAUDE_CODE_DISABLE_MOUSE_CLICKS`. Si el shell de Jhon las exportara, `child_env` las heredaría como cualquier otra variable.
- **El clic que mueve el cursor queda de respaldo** (`click_to_move.rs`, `click_rows.rs`).
  - Solo se aplica si el programa no pidió ratón y la terminal está en la pantalla normal: zsh o Claude Code clásico. En la pantalla alterna sin ratón (`less`, `vim` con `mouse=`) no manda nada, porque ahí ← hace otra cosa.
  - **Cuándo:** clic izquierdo simple, sin modificadores, que se suelta sin arrastre; con el cursor visible, la vista sin desplazar en el historial y sin texto marcado del dictado ni de un IME. El doble y el triple clic siguen seleccionando.
    - **Las flechas esperan a un segundo clic** (auditoría, 1). El primer clic de un doble clic llega con `click_count` 1; si mandara sus flechas al soltarse, el cursor se movería antes de la selección y ⌫ sobre ella (D-78) borraría un solo carácter. Por eso las flechas salen 500 ms después del soltar, y otra presión antes las cancela. gpui no expone el intervalo de doble clic del sistema, así que el tiempo es fijo.
    - **El clic que da foco a un panel que no lo tenía no mueve el cursor** (auditoría, 8): solo da el foco. Los clics reportados al programa sí se mandan aunque den foco.
  - **El bloque del prompt** (auditoría, 5; reemplaza la versión anterior, que tomaba como prompt la salida pegada al prompt de zsh):
    - si hacia arriba, antes de una fila vacía y dentro de 256 filas, hay un borde de caja (una fila hecha solo de caracteres U+2500–U+257F), el bloque es la caja: desde la fila siguiente al borde hasta el otro borde o una fila vacía. Es Claude Code clásico;
    - si no, el bloque es la fila del cursor más las que la terminal unió a ella con WRAPLINE, hacia arriba y hacia abajo. Es zsh, donde la salida de `ls` queda pegada al prompt sin una fila vacía;
    - un clic fuera del bloque no hace nada.
  - **Una sugerencia gris no es texto** (auditoría, 7). fish y zsh-autosuggestions dibujan con DIM lo que sugieren a la derecha del cursor, y → la acepta. A la derecha del cursor, en su fila y en las siguientes, el texto termina en la primera celda DIM, así que un clic sobre la sugerencia no manda nada.
  - **Un cursor en espera de salto de línea** (`input_needs_wrap`, tras escribir en la última columna) está después de la última letra, no sobre ella: su posición cuenta uno más (auditoría, 9). Vale para el clic y para ⌫ sobre la selección de D-78, que antes no borraba una selección que llegaba hasta el final de una fila llena.
  - **Cuánto:** cuenta los caracteres entre el clic y el cursor con las reglas de D-78, que ahora viven en un solo lugar (`prompt_rows.rs`) para ⌫ y para el clic: la sangría no cuenta, cada salto duro cuenta uno, una fila con WRAPLINE va completa y su salto no cuenta, y se cuenta por carácter (una letra ancha o acentuada es uno; los combinantes no cuentan).
  - Un clic en la sangría o en «❯ » cuenta como la primera letra de la fila; a la derecha del texto, como el final del texto de esa fila; más allá del final, como el final. Cualquier mitad de una letra ancha es esa letra. La fila del cursor llega al menos hasta el cursor, aunque haya espacios tecleados al final.
  - **Qué manda:** N ← o N →, como las manda el teclado (`keys.rs`): CSI D/C, o SS3 si el programa pidió las teclas de cursor de aplicación (DECCKM). Tope de 4096; con N = 0 no manda nada. **Nunca ↑ ni ↓**: abrirían el historial de prompts (H-014). La regla **H-016** lo vigila en `terminal_view/click_*.rs`.
  - **Límites,** los mismos de D-78: si Claude Code partió una palabra sin espacio, el cursor queda corrido una posición por cada corte; una fila vacía dentro del prompt corta el bloque; con el cursor oculto no se mueve.
- **Pegar imágenes con cmd+v** (`clipboard_paste.rs`, `clipboard_read.rs`). La documentación oficial dice que en macOS la imagen se pega con ctrl+v: Claude Code lee el portapapeles él mismo.
  - con texto en el portapapeles, se pega el texto como siempre, aunque también haya imagen: copiar un archivo en Finder trae su ruta como texto;
  - con una imagen y sin texto, se manda 0x16 (ctrl+v), sin bracketed paste, **solo en sesiones con perfil claude** (auditoría, 10). En una sesión de shell no se manda nada: en zsh, 0x16 es quoted-insert;
  - vacío, no se manda nada;
  - ctrl+v desde el teclado ya llegaba como 0x16 por `keys.rs`; lo confirma un test.
  - **Lo que entrega gpui en macOS,** leído en su código (`gpui_macos/src/pasteboard.rs`, revisión d01b134): primero las rutas de archivos con su texto, después el texto, y solo si no hay texto prueba las imágenes en orden (PNG, JPEG, WebP, GIF, SVG, BMP, TIFF…). PNG y TIFF salen como `ClipboardEntry::Image`, y gpui tiene un test que lo comprueba para PNG. La captura de cmd+ctrl+shift+4 deja PNG y TIFF en el portapapeles, pero eso no lo comprobé corriendo nada: no toqué el portapapeles de Jhon. Lo prueba Jhon en el manual.
- **Fuera de este encargo:** cmd+clic para abrir URLs (pendiente) y soltar archivos sobre la terminal.
- **Solo terminales.** Una página del navegador al frente no pasa por `TerminalView`.
- Lo cubren tests de las políticas (clics por modo, arrastre, movimiento, formas SGR, clásica y UTF-8, el límite de 223, Shift, el respaldo por pantalla, el portapapeles y el clic que mueve el cursor), otros sobre un emulador real (los modos que pidió Claude Code y la caja de Claude Code con un prompt de dos filas) y el test de ctrl+v. Ninguno corre el `claude` real ni toca el portapapeles. La vista de gpui no tiene tests propios: sus decisiones están en las políticas, y los clics en la app los prueba Jhon. Los arreglos de la auditoría llevan cada uno un test que falló antes del arreglo: la máquina de estados de presionar y soltar (`pointer_state_test.rs`, incluido clic → triple clic → ⌫ sobre un emulador), el límite de 223, el bloque con la salida de `ls` pegada a zsh, la sugerencia DIM, el cursor en espera de salto de línea y cmd+v en una sesión de shell.
