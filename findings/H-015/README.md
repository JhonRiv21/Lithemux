# H-015 · Una sesión importada sin carpeta propia

**Fase:** bloque 3I de la fase 3. Estaba en el importador de cmux desde el bloque 3B, y la planificadora lo encontró en una copia de solo lectura de la base de Jhon (D-82).

**Qué pasó.**
- El importador dejaba `cwd` vacío cuando la carpeta de cmux coincidía con la raíz de la categoría. La sesión heredaba esa raíz, y una raíz se puede mover, o puede no ser la carpeta donde Claude Code guarda la conversación.
- Así, una categoría con raíz en la carpeta de memoria de Claude Code recibió tres sesiones sin carpeta propia. Una de ellas tenía su conversación en el proyecto del HOME, y `--resume` no la habría encontrado.

**Regla.** En el código del importador (`modules/import/`), el campo `cwd` de una sesión nunca se escribe como `None` ni como algo condicional (`(…).then(…)`): siempre es `Some(…)`, con la carpeta donde `TranscriptLocator` encontró la conversación o, si no la encontró, la de cmux y un aviso.

**Excepción.** Los fixtures de las pruebas (`/test/`) describen sesiones que ya estaban en lithemux, no importadas.

**Límite.** Mira solo `modules/import/`. Un `cwd` vacío armado en otra variable (`let cwd = None;` y luego `cwd,`) no lo vería. La otra defensa es `import_folder_test.rs`, que comprueba que ninguna sesión importada quede sin `cwd`.
