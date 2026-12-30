# Instrucciones para Codex

## Formato del código

- Antes de generar o modificar código, lee el archivo `.editorconfig` de este repositorio.
- Aplica las reglas de la sección `[*]` y las de la sección correspondiente a la extensión del archivo, incluidas las opciones específicas de JetBrains cuando sean aplicables.
- Respeta la codificación, los finales de línea, la sangría, los espacios, la colocación de llaves y las reglas de saltos y longitud de línea definidas allí.
- Si hay archivos `.editorconfig` en subdirectorios, aplica las reglas que correspondan al archivo modificado.
- Si existe un formateador configurado en el proyecto, úsalo para comprobar el formato de los archivos modificados; evita reformatear archivos ajenos a la tarea.

## Documentation governance

- English is canonical. Maintain Spanish README, product introduction, prerequisites, installation, quick start and basic usage. Advanced documentation may remain English; identify English-only links from Spanish pages.
- Preserve valid translations and mirror relative paths under `docs/public/en` and `docs/public/es`. Do not create placeholder translations.
- Explain purpose, capabilities, limitations and reproducible setup before implementation details. Use actual commands and distinguish development from published releases.
- Keep public guides separate from architecture, contracts, historical records and QA evidence. Preserve historical evidence and normative contract semantics.
- Maintain README files, documentation indexes, `llms.txt`, changelog and contribution guidance as applicable.
- Verify documented commands and local links from an independent clean checkout before release. Prefer Docker and locked dependencies; do not alter unrelated resources.
- Read actual source before documenting behavior. Do not claim unverified features or parity with other runtimes.
- Maintain relevant README badges consistently across languages. Use actual CI workflows and verified version and license sources; distinguish foundation checks from runtime qualification. Review badges during documentation changes and before release.

## Rust development

- Keep the core independent of database drivers, HTTP frameworks and presentation.
- Treat arp-contract as normative; other implementations are reference material, not semantic test oracles.
- Pin toolchain, contract revisions and dependency resolution when introduced.
- Use isolated Docker resources for integration tests; never modify unrelated databases or containers.
- Keep generated observations, credentials and transient test output outside versioned source.
- Run relevant tests, rustfmt and Clippy once configured; inspect the diff before committing.
