# Open Definitive Editor

Editor de vídeo en Rust, derivado de FilmCraft. Lee primero `README.md` y `ROADMAP.md`.

## Reglas

- La documentación propia se escribe en español neutro. El código y sus comentarios, en inglés.
- Sala limpia respecto a Adobe: se construye a partir de especificaciones de comportamiento y diseño propio. Nunca
  copies código, shaders, iconos, presets ni marcas de Adobe.
- El hilo de la interfaz nunca se bloquea por decodificar, renderizar o exportar.
- Cada acción de edición es una orden con un esquema público, para que interfaz, scripts, MCP y chat usen la misma
  vía.
- Una responsabilidad por crate o módulo.

`AGENTS.md` son las reglas del proyecto original: sigue sus convenciones técnicas. Donde choquen con este archivo,
manda este (por ejemplo, se puede portar código propio de OpenPremier).

@AGENTS.md
