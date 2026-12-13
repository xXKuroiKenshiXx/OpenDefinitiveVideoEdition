# OpenEditor

Un editor de vídeo basado en un fork de FilmCraft (el código está en la carpeta superior): los conceptos probados de Premiere, más rápido, automatizable y fácil de usar para
agentes. Nombre provisional.

Lee primero `INDEX.md`.

## Reglas

- La documentación se escribe en español neutro. El código y sus comentarios, en inglés.
- Sala limpia respecto a Adobe: se construye a partir de especificaciones de comportamiento y diseño propio. Nunca copies código,
  shaders, iconos, presets ni nombres de Adobe en este proyecto.
- El rendimiento es una función del producto: el hilo de la interfaz nunca se bloquea por decodificar, renderizar
  o exportar.
- Cada acción de edición es una orden con un esquema público, para que interfaz, scripts, MCP y chat usen la misma
  vía.
- Modular: una responsabilidad por crate o módulo.
