# Open Definitive Video Editor

Editor de vídeo en Rust, derivado de FilmCraft. Lee primero `README.md` y `ROADMAP.md`.

## Reglas

- La documentación propia se escribe en español neutro. El código y sus comentarios, en inglés.
- Sala limpia respecto a Adobe: se construye a partir de especificaciones de comportamiento y diseño propio. Nunca
  copies código, shaders, iconos, presets ni marcas de Adobe.
- El hilo de la interfaz nunca se bloquea por decodificar, renderizar o exportar.
- Cada acción de edición es una orden con un esquema público, para que interfaz, scripts, MCP y chat usen la misma
  vía.
- Una responsabilidad por crate o módulo.

## Arquitectura

- Rust puro, interfaz con egui sobre wgpu. Dependencias de git incluidas en `vendor/`.
- `crates/engine`: órdenes y sesión. `crates/ui-egui`: interfaz. `crates/interchange`: importar y exportar.
  `apps/openeditor`: el programa.
- Compilar: `compilar.bat` o `cargo build --profile local -p openeditor` (queda en `target/local/`).
- Probar sin clics: `openeditor --control <puerto>` (ver `docs/control-protocol.md`). Las pruebas necesitan
  `RUST_MIN_STACK=16777216`.
- Las crates y el ejecutable se llaman `openeditor`; el nombre visible es Open Definitive Video Editor. Los proyectos
  conservan el formato de FilmCraft.
- Pendientes: `FEATURES.md`. Código de otros forks: `docs/credits-forks.md`.

`AGENTS.md` son las reglas del proyecto original: sigue sus convenciones técnicas. Donde choquen con este archivo,
manda este (por ejemplo, se puede portar código propio de OpenPremier).

@AGENTS.md

## Documentación obligatoria

- Cada cambio confirmado se documenta en el mismo commit: `docs/site` (guía de uso) y, si aplica, `FEATURES.md`.
- Ventanas y diálogos nuevos siguen el estilo del diálogo de guardar/recuperar y la distribución de Premiere.
