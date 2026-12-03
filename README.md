# lithemux

A lightweight manager for terminal and [Claude Code](https://code.claude.com) sessions, organized in categories with a **coordinator session** and the other sessions.

- **Light.** Idle `claude` processes are meant to be hibernated and resumed, not kept alive. The hook is a tiny binary that never blocks.
- **No telemetry.** lithemux makes no network calls at all: no analytics, no crash reports, no update checks. CI fails if such a dependency sneaks in.
- **Reliable.** State lives in SQLite (WAL). Conversations persist through `claude --resume`, not through processes that stay open.
- **Not a wrapper.** It launches *your* `claude`, resolved from your shell on every start, and only uses documented interfaces: CLI flags and hooks.

macOS first; Windows later. MIT licensed.

> **Status:** phase 3 — the native app for macOS, its sessions and the command line (see `docs/PLAN.md`, in Spanish).

## How it works

A **category** groups the sessions of one project and has a root folder. Each **session** has a role. At most one session per category is the **coordinator**: it coordinates and keeps the category's board. Every session is started with `claude -n <category>-<session>`, so sessions can find and message each other by name, and a `SessionStart` hook tells each one who it is, who the coordinator session is and which are the other sessions.

## Build

```sh
cargo build --release
# target/release/lithemux and target/release/lithemux-hook must stay side by side
```

Requires the Rust toolchain pinned in `rust-toolchain.toml`.

## Install (macOS)

Quit lithemux first, then:

```sh
scripts/bundle.sh --install
```

This builds `lithemux.app` in release, with the app, the `lithemux` CLI and the hook side by side in `Contents/MacOS`, its icon and an ad hoc signature. It builds it in a temporary folder, then:
- puts it in `/Applications`, replacing the one there only once the new copy checks out;
- links `~/.local/bin/lithemux` to the CLI inside it (keep `~/.local/bin` on your `PATH`);
- registers it with Launch Services.

It stops without touching anything if lithemux is running, or if the app it would replace is not a lithemux one.

Without `--install` it only builds `target/bundle/lithemux.app`; `--out <dir>` builds it elsewhere.

For a build to review beside the real one, give it its own name and identifier. It leaves the `lithemux` link alone:

```sh
scripts/bundle.sh --install --name "lithemux Dictado" --id dev.lithemux.app.dictation
```

## Usage

```sh
lithemux cat add demo --name "Demo" --root ~/code/demo
lithemux new demo/planner  --role "Plans, reviews and writes prompts" --coordinator
lithemux new demo/executor --role "Implements what the planner defines"

lithemux open demo/planner     # in one terminal tab
lithemux open demo/executor    # in another

lithemux status                # coordinator -> other sessions, state and last activity
lithemux context demo/executor # what that session is told at startup
lithemux doctor                # which claude would run, database, hook
```

| Command | What it does |
|---|---|
| `cat add <slug> --name <Name> --root <dir> [--color <c>]` | Create a category and its board |
| `cat list [--json]` · `cat rm <slug> [--yes]` | List or remove categories (the board file is kept) |
| `new <cat>/<slug> --role "<text>" [--coordinator] [--profile claude\|shell] [--cwd <dir>] [--model <m>]` | Create a session |
| `open <cat>/<slug>` | Run the session in this terminal; reopening resumes the same conversation |
| `status [<cat>] [--json]` | Tree of sessions with state and last activity |
| `context <cat>/<slug>` | Print the context the session receives |
| `set <cat>/<slug> [--role] [--coordinator [bool]] [--keep-alive [bool]] [--model <m> \| --default-model]` | Change a session |
| `rm <cat>/<slug> [--yes]` | Remove a session (its Claude transcript is never touched) |
| `config get\|set\|unset <key>` | `claude_path`, `context_language` (`en`\|`es`) |
| `doctor` | Check the installation |

Data lives in `~/Library/Application Support/lithemux/` (override with `LITHEMUX_HOME`).

## Development

```sh
git config core.hooksPath .githooks   # fast pre-commit: fmt + findings lint
cargo fmt --all --check
cargo clippy --all-targets -- -D warnings
cargo test
cargo deny check
```

No test runs the real `claude`: they use `crates/core/tests/fakes/fake-claude`.

---

## En español

**lithemux** es un gestor ligero de sesiones de terminal y de Claude Code, organizado en categorías con una **sesión coordinadora** y las demás sesiones.

- **Ligero:** las sesiones que no se usan se hibernan y se reanudan con `claude --resume`.
- **Sin telemetría:** no hace ninguna llamada de red.
- **Confiable:** el estado vive en SQLite; un reinicio no pierde conversaciones.
- **No envuelve a Claude Code:** lanza tu propio `claude` y solo usa interfaces documentadas.

Uso básico:

```sh
lithemux cat add demo --name "Demo" --root ~/codigo/demo
lithemux new demo/planificadora --role "Planifica, revisa y redacta prompts" --coordinator
lithemux new demo/ejecutora --role "Implementa lo que define la planificadora"
lithemux config set context_language es
lithemux open demo/planificadora
```

Instalación en macOS, con lithemux cerrado:

```sh
scripts/bundle.sh --install
```

Arma `lithemux.app` en release, con la app, la CLI `lithemux` y el hook juntos en `Contents/MacOS`, su icono y una firma ad hoc. La arma en una carpeta temporal y después:
- la pone en `/Applications`, y reemplaza la que hay solo cuando la copia nueva está comprobada;
- enlaza `~/.local/bin/lithemux` a la CLI de dentro (`~/.local/bin` debe estar en el `PATH`);
- la registra en Launch Services.

Se detiene sin tocar nada si lithemux está abierta, o si la app que reemplazaría no es de lithemux.

Sin `--install` solo arma `target/bundle/lithemux.app`; con `--out <carpeta>`, en otro sitio.

Para una versión de revisión junto a la de siempre, dale su propio nombre e identificador; esta no toca el enlace `lithemux`:

```sh
scripts/bundle.sh --install --name "lithemux Dictado" --id dev.lithemux.app.dictation
```

El plan y las decisiones del proyecto están en `docs/` (en español).
