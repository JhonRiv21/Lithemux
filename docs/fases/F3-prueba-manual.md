# Fase 3 · Pruebas manuales

Lo que necesita ojos, teclado y un Claude Code real. Se irá ampliando con cada bloque.

## Bloque 3A

**Antes de empezar:** compila con `cargo build --release` y abre la app con tu home de siempre. La primera vez migrará la base a la versión 5. Revisa que `~/Library/Application Support/lithemux/logs/app.log` (o tu `LITHEMUX_HOME/logs/app.log`) diga `INFO database migrated from schema v4 to v5`.

- [ ] PASA  - [ ] FALLA

### 1. Sonido cuando Claude termina y no lo estás mirando

1. Abre una sesión de Claude, pídele algo que tarde unos segundos («cuenta hasta 30 despacio») y **cambia a otra aplicación** antes de que termine.
2. Al terminar debe sonar **Glass**, el sonido del sistema. No aparece ningún banner.
3. Repite con la app al frente y esa sesión en su pestaña visible: **no** debe sonar.
4. Repite con la app al frente pero la sesión en una pestaña de atrás: **sí** debe sonar.
5. Haz terminar dos sesiones casi a la vez, fuera de la vista: suena **una** vez.
6. Cuando Claude pide un permiso (`waiting`), **no** suena; la tarjeta muestra el contador.
7. Una sesión abierta con `lithemux open <cat>/<sesión>` en otra terminal **no** hace sonar la app.

- [ ] PASA  - [ ] FALLA

### 2. Silencio por categoría

1. Clic derecho en el nombre de una categoría → «Turn off sound when done».
2. Repite el paso 1 con una sesión de esa categoría: **no** debe sonar.
3. El menú de la categoría ofrece ahora «Turn on sound when done».
4. Desde una terminal, `lithemux cat list` muestra `(sound when done off)` en esa categoría. `lithemux cat set <slug> --sound` lo vuelve a encender, y el menú lo refleja en unos segundos.

- [ ] PASA  - [ ] FALLA

### 3. La coordinadora encarga una tarea y recibe el reporte

Necesita una categoría con una sesión coordinadora y al menos otra sesión, las dos de Claude y **abiertas en la app** (lanzadas de nuevo después de compilar esta versión, para que tengan el contexto nuevo).

1. En la sesión que no es coordinadora, pregúntale: «¿a quién reportas y cómo?». Debe nombrar la dirección de su coordinadora (`<categoría>-<slug>`) y decir que lo hace con SendMessage.
2. En la coordinadora, pídele que le encargue a esa sesión una tarea corta («pídele a `<categoría>-<sesión>` que liste los archivos de su carpeta y te reporte»).
   - La coordinadora debe usar SendMessage con `notify_when_idle: true`.
   - **Ninguna de las dos sesiones debe quedar esperando un permiso por SendMessage o ListAgents.** Si alguna pide permiso, anota cuál y en qué modo de permisos estaba.
3. La sesión hace la tarea y le reporta a la coordinadora: qué hizo, qué quedó pendiente y dónde está el detalle. Después se detiene.
4. La coordinadora recibe el reporte (y el aviso de que la sesión quedó libre).
5. Hiberna la coordinadora y pídele a la otra sesión que le reporte algo: el envío falla y la sesión **te lo dice** en su respuesta. Nadie despierta a la coordinadora.

- [ ] PASA  - [ ] FALLA

### 4. Sin coordinadora

1. En una categoría sin sesión coordinadora, pregúntale a una sesión «¿a quién reportas?». No debe hablar de reportarle a una coordinadora.

- [ ] PASA  - [ ] FALLA

### 5. Memoria

1. Cada sesión viva muestra su memoria en la tarjeta («312 MB»). Las hibernadas, y las que acaban de terminar, no muestran nada.
2. La barra de abajo dice «Memory: … in N sessions», con N igual a las sesiones vivas, y «in 1 session» cuando hay una sola. El total es la suma de las tarjetas.
3. La cifra de una tarjeta es el **máximo del último minuto**: no baja enseguida después de un pico, y no debe saltar de un lado a otro cada pocos segundos.
4. Compara a ojo con Monitor de Actividad: la cifra de la tarjeta es la suma del `claude` de esa sesión y sus procesos hijos (memoria residente). No tiene que coincidir con la columna «Memoria» de Monitor de Actividad, que es otra medida, pero debe ser del mismo orden.

- [ ] PASA  - [ ] FALLA

### 6. Aviso de versión nueva de Claude Code

Solo se puede probar cuando salga una versión nueva de Claude Code. También se puede simular:

1. Con la app abierta desde hace más de 20 s (ya preguntó su versión al `claude` instalado) y una sesión viva y en reposo (`idle`), envejece la versión de esa sesión desde una terminal:

   ```sh
   sqlite3 "<tu home>/lithemux.db" "update sessions set claude_version='0.0.1' where slug='<sesión>'"
   ```

2. En unos segundos, la barra de abajo debe mostrar «A new Claude Code version is available: resume idle sessions» y el botón «Resume 1 idle session».
3. Pulsa el botón: la sesión se reinicia con la **misma conversación** (pregúntale algo de antes) y el aviso desaparece.
4. Una sesión que esté trabajando cuando pulses el botón **no** se toca. Si es la única que queda en la versión vieja, la barra dice «1 busy session is still on the previous Claude Code version», sin botón.
5. Una sesión con «Keep alive» **no** se toca, ni cuenta en el aviso.
6. En Ajustes, «Check the Claude version every (hours)» acepta de 1 a 168.

- [ ] PASA  - [ ] FALLA

### 7. El registro

1. `cat "<tu home>/logs/app.log"`: solo líneas con fecha UTC, nivel y mensaje. **Ningún** texto de tus conversaciones.
2. Si la app se cierra por un pánico, la última línea es `ERROR panic in thread … at <archivo>:<línea>: …`, con el mensaje cortado a 120 caracteres.
3. Abre la misma sesión desde una terminal con `lithemux open <cat>/<sesión>` y después en la app. La app dice que está abierta en otro lado, y el registro tiene una línea `WARN … is open elsewhere (pid N): not started here`.

- [ ] PASA  - [ ] FALLA

### 8. CPU en reposo

```sh
cd ~/Personal/lithemux
scripts/accept-phase2
```

La CPU en reposo debe quedar por debajo del 1 %. En mis corridas, al cerrar la ronda de correcciones, dio 0,37–0,40 % en la ventana estándar y 0,30–0,38 % desde los 40 s (ver el reporte).

- [ ] PASA  - [ ] FALLA

## Bloque 3B

**Antes de empezar:** compila con `cargo build --release`. Para el importador, usa un home de lithemux temporal, para no tocar el tuyo:

```sh
export LITHEMUX_HOME=$(mktemp -d)/lithemux
```

### 1. Importar desde cmux, por la CLI

1. `lithemux import cmux`: muestra la propuesta y dice «Nothing was written». Cada sesión tiene:
   - un número;
   - «yes» o «no»;
   - su nombre;
   - su categoría, o «(no category: use --into)»;
   - su carpeta;
   - y, si corresponde, «pinned» o «no saved conversation».
2. Comprueba que **nada cambió**: `lithemux status` sigue vacío, y el archivo de cmux conserva su fecha:

   ```sh
   stat -f %m ~/Library/Application\ Support/cmux/session-com.cmuxterm.app.json
   ```

   Ojo: cmux lo reescribe solo, así que compara con cmux cerrado.
3. Crea una categoría para las del home y aplica:

   ```sh
   lithemux cat add trabajo --name Trabajo --root ~
   lithemux import cmux --apply --into trabajo
   ```

   Debe decir cuántas sesiones y categorías importó.

   `--into` vale **solo** para las sesiones que quedaron sin categoría (las del home). Las demás conservan la que les propuso: una carpeta de un proyecto recibe su propia categoría nueva, aunque `trabajo` tenga su raíz en el home. Las categorías con raíz en el home, o más arriba, no cuentan como contenedoras.
4. `lithemux status`: las sesiones aparecen `hibernated`, con su nombre de cmux. Las que estaban fijadas en cmux salen fijadas en la app.
   - Un nombre con tildes da un slug sin ellas: «Migración» da `migracion` (antes daba `migraci-n`).
   - Ningún slug pasa de 48 caracteres, aunque el nombre sea larguísimo, y todas se pueden abrir.
5. `lithemux import cmux` otra vez: «0 Claude sessions to import (N already in lithemux…)». Reimportar no duplica nada.
6. Con **cmux cerrado**, `lithemux open <cat>/<sesión>` de una importada: Claude retoma la conversación de cmux. Pregúntale algo de antes.

- [ ] PASA  - [ ] FALLA

### 2. Importar desde cmux, en la app

Con otro `LITHEMUX_HOME` temporal y la app abierta sobre él:

1. «File → Import from cmux…» abre la ventana. Arriba dice cuántas sesiones quedan fuera y por qué.
2. Las sesiones sin conversación guardada salen desmarcadas. Las del home dicen «Choose a category».
3. Marca una del home sin elegirle categoría: el botón «Import N sessions» queda gris y abajo dice «Choose a category for each marked session».
4. Clic en «Choose a category»: aparecen las categorías existentes, las nuevas propuestas («New: …») y una nueva para su propia carpeta. Elige una y el botón se activa.
5. Import: abajo dice cuántas importó, la lista queda vacía y la barra lateral muestra las sesiones hibernadas.

- [ ] PASA  - [ ] FALLA

### 3. Una sesión que sigue viva en cmux

1. Con cmux abierto y una de sus sesiones de Claude corriendo, importa esa sesión (paso 1 o 2).
2. Espera hasta 30 s sin tocar nada: la tarjeta de esa sesión pasa sola a «open elsewhere (pid N)» («abierta en otro lado» en español). N es el `claude` de cmux; compruébalo con `ps -p N -o command`.
3. Clic en la tarjeta: **no** arranca un segundo `claude`, y sigue diciendo que está abierta en otro lado.
4. `lithemux open <cat>/<sesión>` en una terminal: «the session is already open (pid N)».
5. Cierra esa sesión en cmux. En unos segundos la tarjeta vuelve sola a «hibernated», aunque le hayas hecho clic en el paso 3. Ahora un clic la abre y retoma la conversación.
6. `grep -r <uuid de esa sesión> ~/algún-directorio` corriendo un rato en una terminal **no** la marca como abierta en otro lado: solo cuenta un programa llamado `claude`.

- [ ] PASA  - [ ] FALLA

### 4. Una sesión abierta en otra terminal

1. `lithemux open <cat>/<sesión>` en una terminal, con la app abierta.
2. Sin pulsar nada en la app, en menos de 30 s la tarjeta dice «open elsewhere (pid N)». Antes decía «en reposo».
3. Cierra esa terminal: en unos segundos la tarjeta deja de decirlo.

- [ ] PASA  - [ ] FALLA

### 5. Paleta y atajos (con tu teclado Latin American)

| Atajo | Qué hace |
|---|---|
| `cmd+p` | Abre la paleta: escribe parte del nombre, del slug, de la categoría o del rol; ↑/↓ eligen, Enter salta, Esc cierra |
| `cmd+alt+↓` | Sesión siguiente, en el orden de la barra lateral (salta las categorías plegadas) |
| `cmd+alt+↑` | Sesión anterior |
| `cmd+shift+m` | Menú de la sesión a la vista (se abre arriba en la barra lateral); ↑/↓ y Enter lo usan, Esc lo cierra |
| Esc, con un menú contextual abierto | Lo cierra y el foco vuelve a la terminal; la terminal **no** recibe el Esc |

Los mismos atajos están en el menú View.

1. Prueba cada atajo de la tabla.
2. En la paleta, «revision» encuentra «Revisión»: no importan mayúsculas ni tildes. Una búsqueda exacta sale antes que una que solo empieza igual, y esa antes que una aproximada.
3. Enter sobre una sesión hibernada la despierta y la muestra.
4. Clic derecho en una tarjeta y Esc: el menú se cierra, y Claude no recibe un Esc (no interrumpe lo que hacía).
5. **Con 100 sesiones** (o las que tengas), la paleta abre y filtra sin retraso visible al escribir. Las pruebas miden 100 sesiones en debug en alrededor de 1 ms por búsqueda; el límite es un cuadro (16 ms).
6. **Con más sesiones de las que caben** (las 22 importadas, por ejemplo):
   - `cmd+alt+↓` repetido: la barra lateral se desplaza para que la sesión elegida quede siempre a la vista;
   - en la paleta, ↓ más allá de unas 15 filas: la lista se desplaza con la selección.
7. Mientras importa, la ventana «Import from cmux» no se congela: el botón queda gris hasta que termina.

- [ ] PASA  - [ ] FALLA

### 6. CPU en reposo

```sh
cd ~/Personal/lithemux
scripts/accept-phase2
```

Debe quedar por debajo del 1 %. En mis corridas del 3B dio 0,45–0,47 %. Guardar las líneas de comandos le suma alrededor de una décima de punto (ver el reporte).

- [ ] PASA  - [ ] FALLA

## Bloque 3C

### 1. El panel sigue a la tarjeta (arrastrado del 3B)

1. Abre en cmux, o en otra terminal con `lithemux open <cat>/<sesión>`, una sesión que lithemux también tenga.
2. En la app, ábrela en el panel. La tarjeta y el panel dicen «open elsewhere (pid N)».
3. Cierra ese `claude` externo. En unos 3 s, **la tarjeta y el panel** vuelven juntos a «hibernated» con el botón Open, sin pulsar nada.

- [ ] PASA  - [ ] FALLA

### 2. Un `claude_path` que no sirve (arrastrado del 3B)

```sh
lithemux config set claude_path /no/existe/claude
lithemux doctor            # «FAIL claude  the claude_path setting is "/no/existe/claude", …»
```

1. En la app, abre una sesión de Claude:
   - la tarjeta y el panel dicen «there is nothing at the claude path in Settings (/no/existe/claude); fix it, or leave it empty to use the claude of your PATH»;
   - Ajustes muestra `/no/existe/claude` en el campo, con ese mismo texto debajo, en el color de aviso;
   - no arranca ningún `claude`: `pgrep -fl claude` no muestra uno nuevo.
2. `tail ~/Library/Application\ Support/lithemux/logs/app.log` tiene la línea «could not start … the claude_path setting is …».
3. Repite con una carpeta (`lithemux config set claude_path /tmp`): el texto dice que es una carpeta, no un programa.
4. `lithemux config unset claude_path` y vuelve a abrirla: arranca con el `claude` del PATH.

- [ ] PASA  - [ ] FALLA

### 3. Spike del navegador: teclado (criterio 4), a cargo de la planificadora y Jhon

Build con el spike (no es la de release normal):

```sh
cd ~/Personal/lithemux
cargo build --release -p lithemux-app --features webview-spike
cd /tmp && python3 -m http.server 8765 --bind 127.0.0.1 &   # una página local cualquiera
LITHEMUX_SPIKE_URL=http://127.0.0.1:8765/ ~/Personal/lithemux/target/release/lithemux-app
```

La pestaña se abre con el botón ◎ de la barra del panel, que con el spike está activo. Sin `LITHEMUX_SPIKE_URL` abre `about:blank`.

Esa build reemplaza el `target/release/lithemux-app` normal. Al terminar, `cargo build --release -p lithemux-app` lo deja otra vez sin el spike (`otool -L target/release/lithemux-app | grep WebKit` no debe mostrar nada).

1. Con una terminal abierta, pulsa ◎. Aparece la pestaña «Browser» y la página ocupa el panel.
2. Clic en un campo de la página y escribe: el texto va a la página, no a la terminal.
3. Con el foco en la página:
   - `cmd+p`: se abre la paleta y la página se oculta mientras está abierta. Escribe: va a la paleta. Esc: la página vuelve y el teclado vuelve al campo.
   - `cmd+alt+↓`: pasa a la sesión siguiente y la pestaña del navegador deja de estar elegida.
   - De vuelta en la pestaña «Browser», `cmd+w` cierra la pestaña del navegador, no la terminal.
   - `cmd+1` / `cmd+shift+→`: cambian de pestaña de sesión.
4. Clic en la pestaña de la terminal, o en una terminal de otro panel: el teclado vuelve a la terminal.
5. Con dos paneles, cada uno con su página: un clic dentro de la página del otro panel hace que ese panel sea el enfocado (el borde azul cambia de panel).
6. **A verificar, sin probar todavía:** `cmd+c`, `cmd+v` y `cmd+a` dentro de un campo de la página. Según el código de `wry` 0.57, su vista hija devuelve «no» a los atajos con cmd para que lleguen al menú. Si el menú Edit de la app no los reenvía a la página, copiar y pegar dentro de ella no funcionará. Anotar qué pasa.

- [ ] PASA  - [ ] FALLA

### 4. Spike del navegador: latencia de tecleo (criterio 8), a cargo de la planificadora y Jhon

La Fase 2 no midió la latencia de tecleo, así que no hay una cifra de antes. El método propuesto mide de la tecla al programa:
- un programa envía 200 letras con `CGEvent` y anota la hora de cada una;
- dentro de la terminal de lithemux, `r.py` anota la hora en que le llega cada byte;
- los dos usan el reloj `CLOCK_UPTIME_RAW`.

No incluye el dibujo en pantalla.

Las herramientas están en el scratchpad de la ejecutora:
- `keylat`: solo envía si el pid dado es la app al frente, lo comprueba antes de cada tecla, solo usa letras sin q/h/m/w y vacía los modificadores;
- `latency.py` y `c3/work/r.py`.

El scratchpad se borra al reiniciar el Mac. Si ya no están, se piden de nuevo a la ejecutora antes de la prueba.

Se corren tres veces:
1. **Release sin el spike** (`cargo build --release`), una terminal a la vista.
2. **Release con el spike, sin abrir ninguna página.**
3. **Release con el spike y una página abierta** en otro panel (`cmd+d`, ◎ en el panel nuevo), con el foco de vuelta en la terminal.

En cada una:
1. En la terminal de lithemux: `cd` a la carpeta de `r.py` y `python3 r.py 200 a.txt`. Queda esperando, sin eco.
2. **Sin tocar el teclado ni el ratón**, desde otra terminal (cmux) y con lithemux al frente:

   ```sh
   S=/private/tmp/claude-502/-Users-jhonrivero/e03700c2-ffcb-4df3-a4d9-c7a89b646eac/scratchpad
   sleep 5; $S/keylat 200 50 /tmp/sent.txt <pid de lithemux-app>
   ```

   En esos 5 s, haz clic en la terminal de lithemux. Si lithemux no está al frente, `keylat` no envía nada.
3. Cuando `r.py` diga «done 200»: `python3 $S/latency.py /tmp/sent.txt <carpeta de r.py>/a.txt`, que da la mediana, el p95 y el máximo en ms.

**Pasa** si la mediana y el p95 de 2 y 3 están dentro de ±1 ms de los de 1.

- [ ] PASA  - [ ] FALLA

### 5. Spike del navegador: ninguna página fuera de un panel (ronda de correcciones), a cargo de la planificadora y Jhon

Con la build del spike del paso 3:

1. Divide (`cmd+d`). En el panel nuevo, abre una sesión de prueba que sea la única de ese panel, y pulsa ◎.
2. Desde otra terminal, borra esa sesión: `lithemux rm <cat>/<sesión>`.
   - El panel desaparece y **su página con él**: no queda ninguna página encima del otro panel.
   - Un clic en el panel que queda llega a su terminal.
3. Divide otra vez: el panel nuevo está vacío, sin la página de antes.

- [ ] PASA  - [ ] FALLA


## Bloque 3D

Filtro de la barra lateral y tema a mano (§3.8). Los pasos son de la planificadora y Jhon: la ejecutora no abrió la app ni envió teclas.

**Antes de empezar:**

1. Compila sin el spike: `cargo build --release`.
2. Abre la app con tu home de siempre.
3. Prepara dos categorías de prueba. Las sesiones de shell no gastan Claude; la coordinadora sí es de Claude.

```sh
L=~/Personal/lithemux/target/release/lithemux
$L cat add filtro-a --name "Filtro A" --root ~/Personal/lithemux
$L new filtro-a/jefa --role "Coordina la prueba" --coordinator
$L new filtro-a/revision-pagos --role "Prueba" --profile shell
$L new filtro-a/notas --role "Prueba" --profile shell
$L cat add filtro-b --name "Filtro B" --root ~/Personal/lithemux
$L new filtro-b/consola --role "Prueba" --profile shell
$L new filtro-b/apagada --role "Prueba" --profile shell
```

4. En la app, renombra «revision-pagos» a **«Revisión de PAGOS»** (clic derecho → Renombrar), para probar las tildes.

**Al terminar:** `$L cat rm filtro-a --yes; $L cat rm filtro-b --yes` y `$L config set sidebar_filter all`.

### 1. Filtro por estado

Arriba de la barra lateral hay tres opciones, «Todas · Activas · Inactivas», cada una con su número, y debajo el campo de búsqueda.

1. Con ninguna sesión de prueba abierta, abre solo **notas** y **consola** (clic en cada tarjeta).
2. Elige **Activas**:
   - **Filtro A no aparece**, aunque «notas» esté corriendo, porque su coordinadora «jefa» no está activa;
   - Filtro B muestra solo «consola»; «apagada» no aparece.
3. Elige **Inactivas**:
   - Filtro A aparece **entera**, con «notas» incluida;
   - Filtro B muestra solo «apagada».
4. Abre **jefa** (arranca Claude) y vuelve a **Activas**:
   - Filtro A aparece **entera**, con «Revisión de PAGOS» aunque no corra;
   - en **Inactivas**, Filtro A ya no está.
5. Mira los tres números:
   - Activas + Inactivas = Todas;
   - cada número coincide con las tarjetas que se ven al elegir esa opción (la coordinadora cuenta como una tarjeta).
6. Una categoría sin sesiones, o sin ninguna que pase el filtro, no aparece con «Activas» ni con «Inactivas». Con «Todas» sí, como antes.
7. **Se guarda:**
   - con **Activas** elegida, cierra la app (cmd+q) y ábrela: sigue en **Activas**;
   - en una terminal, `$L config get sidebar_filter` dice `active`;
   - `$L config set sidebar_filter all`: en unos 3 s la barra vuelve a **Todas**.

- [ ] PASA  - [ ] FALLA

### 2. «Abierta en otro lado» cuenta como activa

1. En la app, cierra **jefa** (clic derecho → Cerrar), con el filtro en **Activas**. Filtro A desaparece.
2. En otra terminal: `$L open filtro-a/jefa`.
3. En unos 10 s:
   - la tarjeta de jefa dice «open elsewhere»;
   - **Filtro A vuelve a aparecer entera** en Activas.
4. Sal de ese Claude externo (`/exit`). En unos 10 s, Filtro A sale de Activas.

- [ ] PASA  - [ ] FALLA

### 3. Filtro de texto

Con el filtro en **Todas**:

1. Pulsa **cmd+f**: el cursor queda en el campo de búsqueda de la barra.
2. Escribe `REVISION`:
   - queda solo «Revisión de PAGOS»;
   - encima, **jefa atenuada** como cabecera, aunque no coincida;
   - Filtro B desaparece.
3. Borra y escribe `pagos`: lo mismo. Borra y escribe `revision-p`: también, porque busca en el slug.
4. Escribe `filtro`: **ninguna** sesión, porque el nombre de la categoría no cuenta. La barra dice «Ninguna sesión coincide.».
5. **Se combina con el estado:** escribe `o` con **Activas** (jefa abierta). Solo aparecen las activas que tengan una «o», y cambia al pasar a **Inactivas**.
6. **Esc** vacía el campo y devuelve el teclado a la terminal: lo que escribas después va a la terminal, no al campo.
7. **Categoría plegada:**
   - pliega Filtro A (clic en su nombre) y escribe `notas`: Filtro A se **despliega** mientras haya texto;
   - pulsa Esc: Filtro A vuelve a estar **plegada**.
8. **Teclado:**
   - escribe `revision` y pulsa **cmd+alt+↓** varias veces: solo va a «Revisión de PAGOS» y **se salta a jefa**, la atenuada;
   - vacía el campo, elige **Activas** y repite: recorre solo las tarjetas visibles, sin entrar en sesiones ocultas.
9. **Visualización → Buscar en la barra lateral** hace lo mismo que cmd+f.

- [ ] PASA  - [ ] FALLA

### 4. Tema a mano

1. En el menú **Visualización → Tema** hay **Sistema, Claro y Oscuro**, con una marca en el que está en uso: «Sistema» si nunca lo cambiaste.
2. Abre Ajustes (cmd+,) y déjalos abiertos. El tema es la **tercera fila**: «Tema» con Sistema / Claro / Oscuro.
3. Elige **Visualización → Tema → Claro**:
   - **toda la app cambia al momento**, sin reiniciar: barra lateral, terminales, franja del título y barra de estado;
   - la ventana de Ajustes cambia también, y marca **Claro**;
   - al abrir otra vez el menú, la marca está en **Claro**.
4. En Ajustes, elige **Oscuro**: la app cambia al momento y la marca del menú pasa a **Oscuro**.
5. Elige **Sistema** y cambia la apariencia de macOS (Ajustes del Sistema → Apariencia): la app la sigue.
6. En una terminal, `$L config set theme light`: en unos 3 s la app cambia y el menú marca **Claro**.

- [ ] PASA  - [ ] FALLA

### 5. Idioma

1. En Ajustes cambia el idioma a English:
   - «All · Active · Inactive»;
   - el campo dice «Find a session (⌘F)»;
   - el menú dice **View → Theme** (System, Light, Dark) y **Find in Sidebar**.
2. Vuelve a Español: todo vuelve a «Todas · Activas · Inactivas», «Buscar una sesión (⌘F)» y **Visualización → Tema**.

- [ ] PASA  - [ ] FALLA

### 6. Ronda de correcciones del 3D

Con las categorías de prueba del principio.

1. **El plegado no cambia mientras se busca:**
   - con Filtro A desplegada, escribe `notas` en la búsqueda y haz clic en el nombre «FILTRO A»: no pasa nada;
   - el menú de la categoría (clic derecho) no ofrece «Contraer» mientras hay texto;
   - pulsa Esc: Filtro A sigue **desplegada**.
2. **Enter en la búsqueda:**
   - escribe `consola` y pulsa Enter: se abre «consola» y el teclado vuelve a su terminal;
   - escribe `zzz` y pulsa Enter: no pasa nada.
3. **Atajos con la búsqueda enfocada:** pulsa cmd+f y, sin salir del campo, prueba cmd+t, cmd+d, cmd+w y cmd+1. Cada uno hace lo de siempre en el área de trabajo.
4. **cmd+f con algo abierto:**
   - abre la paleta (cmd+p) y pulsa cmd+f: la paleta se cierra y el cursor queda en la búsqueda;
   - repite con el menú de una tarjeta abierto (clic derecho): el menú se cierra.
5. **Recorrer con «Inactivas»:**
   - elige Inactivas, ve a una sesión de shell detenida con cmd+alt+↓ (arranca y sale de la barra), y pulsa cmd+alt+↓ otra vez;
   - debe ir a la **siguiente** que se ve después de donde estaba, no saltar al principio ni al final.
6. **Desplazamiento:**
   - con muchas sesiones, para que la barra tenga desplazamiento, enfoca una de abajo;
   - elige un filtro que la oculte, sube la barra hasta arriba y vuelve a **Todas**: la barra baja hasta la sesión en foco.
7. **Espacios:** escribe `revisión   de` (con varios espacios): encuentra «Revisión de PAGOS».
8. **Con el spike** (build del paso 3 del Bloque 3C): con una página abierta y enfocada, pulsa cmd+f. Lo que escribas va a la búsqueda de la barra, no a la página.

- [ ] PASA  - [ ] FALLA

## Bloque 3F

Dictado dentro de la sesión (§3F, opción A; D-71). Rama `feat/dictado`, en el worktree `~/Personal/lithemux-dictado`. Los pasos son de Jhon y la planificadora: la ejecutora no abrió la app, no dictó y no envió teclas.

**Antes de empezar:**

1. Activa Ajustes del Sistema → Teclado → Dictado. Ahí mismo, mira si está apagado «Mejorar Siri y Dictado».
2. Arma la app desde el worktree. La planificadora arma el `.app`.
3. Para los pasos 1 y 4, abre la app con la traza del método de entrada, que guarda qué eventos llegan y sus largos, nunca el texto:

```sh
open --env LITHEMUX_IME_LOG=1 --stderr ~/Desktop/dictado-ime.log -a "lithemux Dictado"
```

4. Abre dos paneles (cmd+d): en uno una sesión de shell y en el otro una sesión de Claude Code.

### 1. Lo dictado llega con tildes, ñ y puntuación

- Pon el foco en el shell y pulsa el micrófono de su barra de pestañas.
- Dicta «el niño comió piña, ¿verdad?».
- Debe aparecer tal cual en la línea del shell, **sin ejecutarse**.
- Guarda `~/Desktop/dictado-ime.log`. Ahí se ve si el texto llegó como `replace_and_mark_text_in_range` y después `replace_text_in_range`.

### 2. El botón lleva el texto a su panel

- Deja el foco en el panel de la izquierda y pulsa el micrófono del panel de la derecha. El texto cae a la derecha.
- Pulsa cmd+f (búsqueda de la barra lateral) y luego el micrófono de un panel: el texto cae en ese panel, no en la búsqueda.
- Abre la paleta (cmd+p) y pulsa cmd+alt+M: la paleta se cierra y el texto cae en el panel que tenía el foco.
- Repite con «Edición → Dictar».
- **La barra no se corta:** con tres pestañas en un panel angosto, se ven los cinco botones (+, micrófono, ◫, ⊟, ◎). Las pestañas se estrechan y se desplazan.

### 3. Nunca se envía Enter

- En el shell, dicta «echo hola nueva línea echo chao».
- No se ejecuta nada. Los saltos de línea quedan como espacios y solo Return envía.

### 4. Con Claude Code, el texto provisional no llega

- En el panel de Claude Code, pulsa el micrófono y dicta despacio una frase larga.
- Mientras hablas, el texto se ve subrayado en la superposición de composición. Claude no recibe nada hasta que el dictado termina, y entonces la frase llega entera, una vez.
- Si al terminar la frase **no** llega, anótalo: es el caso de `unmarkText` de D-71.
- Guarda la traza: si la frase no llegó, debe verse un `unmark_text` sin `replace_text_in_range` después.

### 5. Cambiar de panel mientras se dicta

- Pulsa el micrófono del shell y, a media frase, cambia de panel con cmd+alt+→.
- **Desde el 3F-b,** lo dicho hasta ahí se queda escrito en el shell, sin ejecutarse, y el dictado termina: el micrófono del shell deja de verse presionado.
- Anota si algo de la frase cae también en el panel nuevo. No debería: la app le pide al sistema que suelte su composición y que deje de escuchar.

### 6. Con el dictado apagado en macOS

- Apaga Ajustes del Sistema → Teclado → Dictado y pulsa el micrófono.
- Anota qué pasa:
  - macOS ofrece activarlo, en una alerta suya;
  - o aparece «macOS no inició el dictado…».
- Si sale la alerta, respóndela de las dos formas: la app sigue respondiendo y no se cierra.

### 7. Sin red

- Mientras dictas, mira `nettop -p $(pgrep -f lithemux-app)`: lithemux no abre conexiones. Las de macOS no salen a nombre de la app.

### 8. Rendimiento

- La latencia de tecleo y la CPU en reposo no cambian. Se miden como en la Fase 2.

### 9. Casos de borde

- El micrófono de un panel vacío muestra «Abre una sesión en este panel para dictar en ella» y no abre el dictado.
- El micrófono de una sesión detenida o abierta en otro lado muestra «Esta sesión no está corriendo».
- Mira el menú Edición: si macOS añadió su propio «Iniciar dictado…» además de «Dictar», anótalo. «Dictar» muestra ⌥⌘M a su lado.
- En español y en inglés (Ajustes → Idioma), el botón dice «Dictar» / «Dictate» al pasar el puntero.

- [ ] PASA  - [ ] FALLA

### 10. Detener con el mismo botón (3F-b)

Abre la app con la traza, como en el paso 3 de la preparación.

- **El caso del bug.** En el panel de Claude Code, pulsa el micrófono y dicta una frase larga. Sin esperar, pulsa **el mismo** micrófono:
  - la frase queda escrita en Claude Code, **una sola vez** y sin enviarse;
  - el micrófono deja de verse presionado y el del sistema se cierra;
  - en la traza, después de lo marcado no debe verse `focus false`.
- **Presionado, no resaltado.** Mientras escucha, el botón tiene fondo de acento y un borde fino, también con el puntero lejos. Al pasar el puntero por el de otro panel, ese solo se aclara. Míralo en una paleta oscura y en una clara.
- **Solo un panel.** Con dos paneles, dicta en uno: el micrófono del otro no se ve presionado.
- **La etiqueta.** Mientras escucha, al pasar el puntero dice «Detener dictado»; si no, «Dictar».
- **Menú y atajo.** Empieza con cmd+alt+M y detén con cmd+alt+M; luego empieza con el botón y detén con «Edición → Dictar». En los dos casos el texto queda una vez.
- **Se suelta solo.** El botón deja de verse presionado en cada caso:
  - pulsas Esc;
  - haces clic en el otro panel;
  - terminas con la tecla de dictado de macOS;
  - empiezas a dictar, no dices nada y esperas: anota a los cuántos segundos se cierra el micrófono del sistema y a los cuántos se suelta el botón (la app espera 30 s);
  - cierras la pestaña mientras escucha (cmd+w): anota si el micrófono del sistema se cierra y si la frase cae en otro panel.
- **Tecla muerta.** Escribe `´` y, sin la vocal, haz clic en el otro panel: en el primero queda `´` escrito, como en una vista de texto de macOS. Mientras la `´` espera la vocal, el micrófono **no** se ve presionado.
- **Después de teclear.** Escribe «a», dicta «hola» y detén con el botón: queda «ahola», sin repetir «hola».
- **Doble clic rápido** en el micrófono: no queda un dictado abierto ni el botón presionado.
- **Cambio de panel con la tecla de macOS.** Empieza a dictar con la tecla de dictado del sistema (no con el botón) y cambia de panel: lo dicho queda en el primero. Anota si el dictado sigue escribiendo en el panel nuevo: es un límite conocido (D-71).
- **El ícono.** Es un micrófono dibujado, no un emoji. Sigue el color del tema al cambiar de paleta.

- [ ] PASA  - [ ] FALLA

### 11. La rueda y el touchpad (3F-c)

- Abre la app con el registro de modos, además de la traza:

```sh
open --env LITHEMUX_MODE_LOG=1 --stderr ~/Desktop/modos.log -a "lithemux Dictado"
```

- En Claude Code, desplaza con el touchpad arriba y abajo varias veces: **nunca** aparece «History n/m» ni cambia el prompt.
- Anota qué hace la vista de Claude Code:
  - si se desplaza, es que pidió el ratón y recibe la rueda;
  - si no pasa nada, no lo pidió.
- Guarda `~/Desktop/modos.log`: dice qué modos pidió Claude Code. Mándaselo a la planificadora.
- En un shell con salida larga (`seq 500`), el touchpad desplaza el historial como antes.
- Con `less` o `vim` abiertos, el touchpad no mueve el cursor del programa con flechas.
- Las flechas del teclado siguen mostrando el historial de prompts en Claude Code.

- [ ] PASA  - [ ] FALLA

### 12. ⌫ borra la selección del prompt (3F-c)

- En Claude Code, escribe un prompt que ocupe dos filas.
- Selecciónalo con el ratón desde su primera letra hasta el final y pulsa ⌫: se borra entero y la selección desaparece.
- Repite seleccionando desde «❯ »: también se borra entero, sin tocar nada de arriba.
- Selecciona solo la última palabra hasta el final y pulsa ⌫: se borra solo esa palabra.
- Con tildes y ñ («canción ñandú»): se borra exacto.
- Selecciona texto de la salida de arriba y pulsa ⌫: se borra un solo carácter del prompt, como siempre, y la selección desaparece.
- En zsh, con una línea larga que la terminal partió, selecciona desde la mitad hasta el final y pulsa ⌫: se borra justo lo seleccionado.
- Con triple clic sobre una fila de continuación («  botón por favor») y ⌫: se borra solo esa fila, sin letras de la de arriba.
- **Si en Claude Code ⌫ borra un solo carácter con el prompt seleccionado,** mira en `~/Desktop/modos.log` si aparece «-cursor shown (25)»: Claude Code oculta el cursor de la terminal, y con el cursor oculto el borrado de la selección no se aplica (D-78). Anótalo para la planificadora.
- **Límite conocido:** si Claude Code partió una palabra en dos filas y seleccionas desde la mitad del texto, puede borrarse una letra de más antes de la selección. Anota si lo ves.

- [ ] PASA  - [ ] FALLA

### 13. Cerrar un panel (3F-d)

- Con un solo panel, no hay botón de cerrar panel al final de la barra.
- Divide a la derecha y hacia abajo (cmd+d, cmd+shift+d). Cada panel muestra al final de su barra, tras un divisor, un ícono de panel con una cruz. No se confunde con la cruz de una pestaña.
- Al pasar el puntero dice «Cerrar panel (⇧⌘W)».
- Púlsalo en un panel vacío: el panel se cierra y el foco pasa a un panel vecino.
- Púlsalo en un panel con una sesión: el panel se cierra y la sesión sigue en la barra lateral. Hoy su programa termina, como con cmd+shift+W (D-79).
- En un panel vacío, pulsa cmd+w: se cierra el panel. En el único panel, vacío, cmd+w no hace nada.
- Con un panel angosto y varias pestañas, el botón sigue visible.

- [ ] PASA  - [ ] FALLA

### 14. Dictado, cierre y rueda con el navegador (unión con el 3H)

- **Una página al frente.** En un panel con una página al frente, pulsa el micrófono: aparece «Este panel muestra una página: muestra una sesión para dictar en ella». No se abre el dictado y no se escribe nada en la página.
- **Clic en una página mientras dictas.** Empieza a dictar en una terminal y, a media frase, haz clic en una página de otro panel:
  - lo dicho queda en la terminal;
  - el micrófono deja de verse presionado;
  - **nada** aparece en la página. Si algo cae en la página, anótalo (límite de D-71).
- **Teclado hacia una página mientras dictas.** Empieza a dictar en una terminal y, a media frase, ve a una página con el teclado: cmd+N hacia la pestaña de la página, cmd+shift+→ o cmd+alt+→ hacia un panel con una página al frente.
  - Lo dicho queda en la terminal y el micrófono deja de verse presionado.
  - **Nada** aparece en la página, y después sí puedes escribir en ella.
- **cmd+w con páginas.** En un panel que solo tiene páginas, cmd+w cierra la página al frente, no el panel entero.
- **Cerrar un panel con páginas.** Con el botón de cerrar panel, sus páginas se cierran y no queda ningún proceso de WebKit de más (como en el paso del 3H).
- **La barra.** Se ve + micrófono ◫ ⊟ ◎, un divisor y cerrar panel. Con una página al frente, los tooltips de los botones se ven completos, también junto al borde derecho.
- **Rueda y teclado en una página.** El touchpad desplaza la página como en Safari. En la página, cmd+a selecciona su texto, y ⌫ borra en sus campos como siempre.
- **Menú Edición.** Están Deshacer, Rehacer, Cortar, Copiar, Pegar, Seleccionar todo, un separador y Dictar con ⌥⌘M.

- [ ] PASA  - [ ] FALLA

## Bloque 3G

Variantes de color (§3G; D-72). Los pasos son de Jhon y la planificadora: la ejecutora no abrió la app.

**Antes de empezar:** compila sin el spike (`cargo build --release`) y abre la app con dos terminales a la vista, una con `ls --color` o `git log --oneline --graph --color` para ver los colores ANSI.

**Al terminar:** `$L config set theme system`, `$L config unset dark_colors`, `$L config unset light_colors`, con `L=~/Personal/lithemux/target/release/lithemux`.

### 1. Desde el menú, en vivo

- «Visualización → Tema» muestra Sistema, Claro y Oscuro, un separador, y «Colores oscuros» y «Colores claros». Las marcadas son Grafito y Papel.
- Elige Oscuro y recorre Grafito, Medianoche, Bosque y Brasa. Con cada una:
  - cambian la barra lateral, las pestañas, la barra de estado y el fondo de las terminales abiertas, sin reiniciar;
  - el menú marca la elegida;
  - el texto y los colores de `ls` se leen.
- Elige Claro y recorre Papel, Arena y Bruma, igual.

### 2. Ajustes y línea de órdenes

- En Ajustes, debajo de Tema, hay una fila «Colores oscuros» y otra «Colores claros». Al elegir en una, cambian la app y la marca del menú.
- En una terminal: `$L config set dark_colors midnight` con el tema oscuro. La app cambia en unos segundos, sin tocarla.
- `$L config set dark_colors neon` se rechaza con el mensaje de valores esperados.

### 3. Con «Sistema»

- Elige Sistema, Medianoche y Arena.
- Cambia macOS entre claro y oscuro (Ajustes del Sistema → Apariencia): la app pasa de Arena a Medianoche y vuelve.

### 4. Al arrancar no hay destello

- Con el tema Oscuro y Brasa, cierra la app (cmd+q) y ábrela. La ventana no aparece blanca ni un instante.
- Repite con Claro y Bruma: no aparece oscura ni un instante.
- Repite con Sistema en cada modo de macOS.

### 5. Idioma

- En inglés, los submenús dicen «Dark colors» / «Light colors» y las paletas «Graphite», «Midnight»…

### 6. Ronda de correcciones del 3G

- **Hover sobre el acento:** en un panel con una sesión detenida, pasa el puntero sobre «Abrir»/«Reanudar» con Medianoche, Bosque y Brasa. El texto se lee sobre el fondo de acento.
- **Puntos de estado:** con Bosque, una sesión trabajando y otra en reposo tienen puntos de colores distintos a simple vista. Con Brasa, lo mismo para una que falló y una en reposo.
- **Selección y colores de terminal:** con Arena y Bruma, selecciona texto en una terminal: la selección se ve. El amarillo y el cian de `ls --color` se leen.

- [ ] PASA  - [ ] FALLA

## Bloque 3E

`.app` instalable y pid reciclado (§3E; D-73). Los pasos son de Jhon y la planificadora: la ejecutora armó el `.app` solo en una carpeta temporal y no corrió `--install`.

### 1. Instalar

- **Cierra lithemux antes de `--install`** (cmd+q). Con la app abierta, el script se detiene sin tocar nada: pruébalo una vez, y el mensaje dice «quit lithemux before installing».
- `scripts/bundle.sh --install` reemplaza `/Applications/lithemux.app`. No deja otra copia en `target/bundle`.
- La app abre desde el Launchpad y desde Spotlight, con su icono.
- `ls -l ~/.local/bin/lithemux` apunta a `/Applications/lithemux.app/Contents/MacOS/lithemux`, y `lithemux status` responde.
- `plutil -p /Applications/lithemux.app/Contents/Info.plist` muestra `CFBundleShortVersionString` `0.1.0` y `CFBundleVersion` con el hash de `HEAD`.

### 2. Versión de revisión

- `scripts/bundle.sh --install --name "lithemux Dictado" --id dev.lithemux.app.dictation` deja `/Applications/lithemux Dictado.app` junto a la otra.
- Abre con su nombre en el Dock, y `~/.local/bin/lithemux` sigue apuntando a la app de siempre.
- `scripts/bundle.sh --install --name Safari --id dev.lithemux.prueba` se detiene: «… is not a lithemux app … it is left alone».

### 3. Pid reciclado

Con un home de prueba. `open` no pasa variables de entorno a la app, así que se lanza el binario del bundle directamente:

```sh
export LITHEMUX_HOME=$(mktemp -d)
L=/Applications/lithemux.app/Contents/MacOS
$L/lithemux cat add prueba --name Prueba --root ~/Personal/lithemux
$L/lithemux new prueba/sesion --role Prueba
$L/lithemux-app &
```

1. En la app, abre «sesion» y espera a que Claude responda: queda trabajando o en reposo.
2. Mata la app de golpe: `kill -9 %1`.
3. Escribe el pid del Dock en el lock de la sesión: `pgrep -x Dock > "$LITHEMUX_HOME/locks/<id>.lock"`. El id lo da `$L/lithemux status --json`.
4. Abre otra vez con `$L/lithemux-app &`: la sesión aparece **hibernada**, no en reposo.

- [ ] PASA  - [ ] FALLA

## Bloque 3H

Navegador completo (§3H; D-74 a D-77). Rama `feat/navegador`, en el worktree `~/Personal/lithemux-navegador`. Los pasos son de la planificadora y Jhon: la ejecutora no envió teclas ni clics, y solo lanzó la app para medir procesos y red.

**Antes de empezar:** arma el `.app` de revisión desde el worktree. Ten un servidor local en el `:3000` (por ejemplo `python3 -m http.server 3000`) y una sesión de shell con ese puerto en su tarjeta.

### 1. Abrir

- `cmd+shift+B` y el botón ◎ abren una pestaña «about:blank» con el cursor en la dirección. Funciona también con el foco en una página.
- El clic en `:3000` de una tarjeta abre una pestaña en el panel de esa sesión, y `cmd+clic` lo abre en tu navegador.
- Un enlace con `target=_blank` o un `window.open` abre una pestaña nueva en el mismo panel.
- Una descarga se abre en tu navegador, no en la app.

### 2. La pestaña

- Se arrastra a otro panel y a otra posición como una de sesión, y la página no se recarga: si escribiste en un formulario, sigue ahí.
- Su nombre es el título de la página, o la dirección mientras no tiene título.
- `cmd+w` la cierra. En un panel de una división, cerrar su última pestaña cierra el panel, sea página o sesión.
- Cierra la app con dos páginas abiertas y ábrela otra vez: las pestañas vuelven con su dirección. La que no se ve no carga hasta que la eliges; mira `ps` antes de elegirla.

### 3. La barra

- ← y → navegan, y se ven apagados cuando no hay adónde ir. ⟳ recarga, y es ✕ mientras carga.
- En la dirección:
  - `localhost:3000`, `:3000` y `127.0.0.1:3000` cargan el servidor;
  - `docs` va a `http://localhost/docs`;
  - `file:///etc/hosts` y `javascript:alert(1)` dan un aviso y no cargan.
- Esc devuelve la dirección de la página, y ↗ la abre en tu navegador.

### 4. Teclado y zoom

- Con el foco en la página: `cmd+=`, `cmd+-` y `cmd+0` cambian su zoom, y `cmd+1` muestra la primera pestaña del panel, aunque sea una de sesión.
- `cmd+a` selecciona dentro de la página.
- Al hacer clic en la dirección y escribir, las letras van al campo, no a la página.

### 4b. Seguridad (ronda de la auditoría)

Con una página de prueba local que intente lo siguiente:
- `setTimeout(() => window.open('/x'), 1000)` y `setInterval(() => window.open('/y'), 200)` no abren ninguna pestaña. Un botón con `onclick="window.open('/z')"` sí abre una;
- con el puntero quieto sobre la página y escribiendo en la terminal de otro panel, un `setInterval(() => window.webkit.messageHandlers.ipc.postMessage('click'), 200)` no le quita el teclado a la terminal;
- desde una pestaña oculta, `postMessage('key:cmd-1')` no cambia la pestaña;
- un enlace de descarga, o un `iframe` oculto que sirve `application/octet-stream`, solo muestra el aviso «Una página quiere descargar…», y el navegador del sistema se abre solo con «Abrir en tu navegador»;
- un `iframe` con `srcdoc` o `data:` se ve sin avisos, y un clic dentro de él enfoca el panel de la página: `cmd+w` cierra la página, no la terminal de otro panel;
- dentro de la página: `cmd+a`, `cmd+x`, `cmd+z` y `cmd+shift+z`; en la terminal hacen lo mismo que antes, es decir nada;
- con el teclado en la página, `setInterval(() => window.webkit.messageHandlers.ipc.postMessage('key:cmd-1'), 500)` no cambia de pestaña; `cmd+1` pulsado de verdad, sí;
- con una descarga ofrecida, otra descarga de la página no cambia la dirección del aviso;
- **pendientes de la segunda ronda (D-77):**
  - haz clic en la página de un panel que no tenga el foco y pulsa `cmd+w` enseguida: se cierra la pestaña de ESE panel;
  - pasa el puntero por ↗, junto al borde derecho: si gpui voltea el tooltip hacia la izquierda, anota si la página lo tapa;
  - una dirección que no responde (`localhost:9`): anota si el ✕ queda puesto después de que la carga falle.

### 5. Lo que dejó el spike

- Pasa el puntero por los botones de la barra de la página: la página se oculta mientras el tooltip cae sobre ella, y el teclado sigue donde estaba. Un tooltip de la barra lateral no oculta nada. Cierra una pestaña con × con el tooltip visible: la página siguiente se ve.
- Al borde de la página no queda una línea de medio punto. Mira con dos paneles lado a lado.
- Si hay una segunda pantalla, arrastra la ventana entre las dos con una página abierta. Si no la hay, anota «no probado».

### 6. Red, disco y procesos

- **Los procesos de WebKit no son hijos de la app,** sino de `launchd`. `nettop -p` de la app no los incluye, así que hay que medirlos también:

```sh
before=$(pgrep -f com.apple.WebKit | sort)       # antes de abrir la app
# … abre la app y una página …
mine=$(comm -13 <(echo "$before") <(pgrep -f com.apple.WebKit | sort) | paste -sd, -)
app=$(pgrep -f lithemux-app | head -1)
nettop -L 12 -s 10 -p "$app,$mine"
lsof -nP -i -a -p "$app,$mine"
```

- Durante 2 min con `about:blank` y otros 2 min sin páginas: ninguna conexión de la app ni de WebKit.
- Nada nuevo en `~/Library/WebKit`, `~/Library/Caches`, `~/Library/HTTPStorages` ni `~/Library/Containers`.
- Sin páginas abiertas no hay procesos `com.apple.WebKit.*` de la app. Con una página hay tres, y al cerrarla queda solo el de GPU (D-76).
- La latencia de tecleo y la CPU en reposo, como en la Fase 2.

- [ ] PASA  - [ ] FALLA

## Bloque 3I

Mover sesiones entre categorías y la carpeta de cada conversación (§3I; D-81 y D-82). Rama `feat/mover-sesiones`, en el worktree `~/Personal/lithemux-mover`. Los pasos son de Jhon y de la planificadora: la ejecutora no envió teclas ni clics, y no abrió la app.

**Antes de empezar:**
- arma el `.app` de revisión desde el worktree;
- ten al menos dos categorías con raíces distintas;
- deja una sesión de Claude sin carpeta propia y con conversación (por ejemplo, una importada antes de este bloque, que tenga `cwd` vacío).

### 1. Arrastrar

- Arrastra una tarjeta. Al pasar sobre el encabezado de otra categoría, sobre una de sus tarjetas o sobre su «Sin sesiones», ese destino se resalta. Sobre el encabezado de su propia categoría no se resalta.
- Suéltala sobre otra categoría:
  - la tarjeta pasa al final de esa lista;
  - la barra dice «“nombre” ahora está en CATEGORÍA».
- Suéltala sobre una tarjeta de su misma categoría: solo cambia de lugar, como antes.
- **Desde «Fijadas»:** arrastra una fijada a otra categoría. Se mueve y sigue fijada, en su mismo lugar.

### 2. El menú

- Clic derecho en una tarjeta → «Mover a categoría ›». Aparece la lista de las otras categorías, en el orden de la barra.
- Elige una con el ratón y otra con ↑/↓ y Enter: las dos mueven la sesión.
- Esc cierra la lista sin mover nada.

### 3. Lo que se conserva

- Mueve una sesión abierta en un panel mientras Claude trabaja:
  - sigue en el mismo panel y su proceso no se reinicia (`ps` muestra el mismo pid);
  - la barra agrega «El nombre y el contexto nuevos se aplican la próxima vez que se reanude».
- Hiberna y reanuda esa sesión:
  - la conversación sigue ahí;
  - `claude` arranca en la misma carpeta que antes del cambio, aunque la categoría nueva tenga otra raíz;
  - su nombre en `ListAgents` es `<categoría nueva>-<slug>`.
- Una sesión «abierta en otro lado» también se mueve, y su tarjeta sigue diciéndolo.
- El título, el modelo, «mantener viva», los no leídos y el aviso de la tarjeta no cambian.

### 4. Reglas

- Mueve una sesión a una categoría que ya tiene una con su mismo nombre: llega como `nombre-2`, y la barra lo dice.
- Mueve una coordinadora: llega como miembro, y la barra dice que la categoría de origen ya no tiene coordinadora.
- El tablero (`board.md`) de las dos categorías queda igual.

### 5. La CLI

```sh
lithemux mv jhonrivero/selektal-ejecutor selektal   # dice el nombre final y la carpeta
lithemux mv selektal/selektal-ejecutor selektal     # «already in selektal: nothing changed»
lithemux mv selektal/x nope                         # category "nope" not found
lithemux cat add memoria --name Memoria --root ~/.claude/projects   # rechazada
lithemux doctor            # avisa de cada conversación fuera de su carpeta
lithemux doctor --fix      # la pone en la carpeta encontrada; si no hay, no toca nada
lithemux set cat/sesion --cwd <carpeta>   # rechazada si la conversación no está guardada para esa carpeta
```

### 6. La raíz y el importador

- En el diálogo «Nueva categoría», elige una carpeta dentro de `~/.claude`: la barra dice que es la carpeta propia de Claude Code y no crea nada.
- Con una copia del archivo de cmux, importa y mira `sqlite3 <home>/lithemux.db "select slug, cwd from sessions"`:
  - ninguna sesión importada queda con `cwd` vacío;
  - una cuya conversación no está en ninguna carpeta candidata sale nombrada al importar y trae el aviso en su tarjeta.
- En la ventana de importación, una sesión cuya carpeta está dentro de `~/.claude` no ofrece «nueva categoría para su carpeta», y una categoría con raíz ahí (como «memory») no aparece en el selector. `lithemux import cmux --into memory` se rechaza.
- El aviso de la tarjeta de una sesión sin conversación encontrada sale en el idioma de la app. Desaparece tras `lithemux set … --cwd` o `lithemux doctor --fix`.
- Mueve una sesión a una categoría donde su nombre de mensajería chocaría con el de otra sesión (por ejemplo, `a-b/c` existe y mueves `x/b-c` a `a`): el aviso dice que el nombre respondería a `a-b-c`, no que la categoría ya tenía ese nombre.

- [ ] PASA  - [ ] FALLA

## Bloque 3F-e

Clics al programa, clic que mueve el cursor y pegar imágenes (§3F-e; D-83). Rama `feat/clic-mueve-cursor`, en el worktree `~/Personal/lithemux-clic`. Los pasos son de Jhon y de la planificadora: la ejecutora no envió teclas ni clics, y no abrió la app.

**Antes de empezar:** arma el `.app` de revisión desde el worktree y ábrelo con el registro de modos, como en el paso 11 del 3F-c.

### 1. Clics en Claude Code a pantalla completa

- Abre Claude Code en pantalla completa y lanza un agente o una tarea en segundo plano.
- Haz clic en la fila del agente o de la tarea: se abre. Haz clic en una sugerencia, en un menú y en un resultado colapsado: responden como en cmux.
- Haz clic dentro del prompt, sobre una palabra de la mitad: el cursor queda ahí. Escribe una letra y aparece en ese lugar.
- Doble clic en una palabra y triple clic en una fila: selecciona Claude Code, no la terminal. Al soltar, cmd+v en otro lado pega lo que seleccionaste.
- Con lithemux en segundo plano, haz clic sobre una fila de agente: la ventana se activa y el agente se abre con ese mismo clic.
- Arrastra desde dentro de la vista y suelta fuera del panel: Claude Code no queda con el botón «pegado» (el siguiente movimiento no sigue seleccionando).

- [ ] PASA  - [ ] FALLA

### 2. Shift y la selección local

- Con Shift, arrastra sobre la salida de Claude Code: se selecciona con la selección de la terminal, y cmd+c la copia.
- Shift + doble clic y Shift + triple clic: también seleccionan en la terminal.
- Sin selección de la terminal, cmd+c no cambia el portapapeles: copia algo en otra app, vuelve, pulsa cmd+c y pega en otra app: sigue lo de antes.
- Después de seleccionar con un clic de Claude Code (que copia al soltar), cmd+c no pisa lo que Claude Code copió.

- [ ] PASA  - [ ] FALLA

### 3. Clic que mueve el cursor en zsh

- En zsh, escribe una línea larga sin ejecutarla. Haz clic sobre una palabra del medio: el cursor va ahí. Escribe una letra: aparece en ese lugar.
- Con una línea que la terminal partió en dos filas, haz clic en la segunda fila y luego en la primera: el cursor llega a cada una.
- Haz clic en la salida de un comando anterior: el cursor no se mueve.
- Abre `less` sobre un archivo largo y haz clic: no pasa nada (no se mueve con flechas).
- Arrastra para seleccionar en zsh: selecciona como siempre, y el cursor no se mueve.
- **Nunca** aparece el historial de comandos ni de prompts por un clic.

- [ ] PASA  - [ ] FALLA

### 4. Pegar imágenes

- Toma una captura al portapapeles con cmd+ctrl+shift+4 y pulsa cmd+v en Claude Code: aparece «[Image #1]».
- Copia una imagen desde Vista Previa o desde un navegador y pégala: también se adjunta.
- Copia texto y pégalo: se pega el texto, como siempre.
- Copia un archivo en Finder y pégalo: se pega su ruta como texto, no se adjunta.
- Con el portapapeles vacío no pasa nada.
- ctrl+v con una captura en el portapapeles también la adjunta.
- En una sesión de shell (zsh), cmd+v con solo una captura no escribe nada.
- Si cmd+v con una captura no adjunta nada, anótalo para la planificadora: gpui podría no entregar el formato de la captura (D-83).

- [ ] PASA  - [ ] FALLA

### 5. Lo que no cambia

- La rueda y el touchpad siguen como en el 3F-c: en Claude Code nunca aparece «History n/m».
- ⌫ con una selección de la terminal (hecha con Shift en pantalla completa, o en Claude Code clásico) la borra como en el 3F-c.
- En zsh, haz un clic sobre «hola» y enseguida un triple clic sobre la misma línea, y pulsa ⌫: se borra toda la selección, no un solo carácter.
- En zsh con una sugerencia gris (zsh-autosuggestions o fish), un clic sobre la parte gris no la acepta.
- Abre `fzf` y elige una línea con el ratón: al volver a zsh no aparece basura como `^[[<0;…m`.
- cmd+clic sobre una URL todavía no la abre (pendiente).

- [ ] PASA  - [ ] FALLA
