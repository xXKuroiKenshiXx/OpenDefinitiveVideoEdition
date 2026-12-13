# Evaluación de FilmCraft como base

Editor de ArtCraft en Rust, licencia MIT o Apache-2.0: <https://github.com/storytold/filmcraft>.
Copia local: `..\FilmCraft` (commit `770215a`, 2026-12-12). **Solo lectura del código; no se ha compilado ni
probado.**

## Qué es (Observado en el código)

- Unas 400.000 líneas de Rust en `crates/` y `apps/`, con 5.107 pruebas escritas (no ejecutadas aquí).
- Interfaz `egui` (versión propia bifurcada, igual que `winit`) y render con `wgpu`.
- Motor sin interfaz: cada acción es una orden; la usan la interfaz, la CLI y un servidor MCP.
- Tiempo entero a 254.016.000.000 ticks por segundo, como Premiere.
- Decodificación por hardware y NVENC en Windows. `unsafe` solo en `crates/platform`.
- Transcripción con Whisper.
- Códecs y piezas compartidas en otro repositorio, `storytold/craft-libs`; sin FFmpeg.

## Límites que declara el propio proyecto

- Estado alfa: 86 % de funciones presentes y 56 % "listo para trabajo real" (estimaciones suyas).
- Sin plug-ins (VST3, OpenFX).
- Importación de `.prproj` parcial; su README dice aún que no se puede, así que hay que probarlo.
- Cuelgues al arrancar en algunos equipos y problemas de rendimiento reportados.
- Nadie ha comparado sus efectos fotograma a fotograma con Premiere.
- Sus documentos muestran que se desarrolla con agentes de IA.

## Frente a la visión de OpenEditor

| Objetivo | FilmCraft |
| --- | --- |
| Acceso por MCP, automatización | Ya está |
| Voz con Whisper | Ya está |
| Paneles, atajos y flujo de Premiere | Ya está, fidelidad parcial |
| Color | Panel y scopes; no es el apartado al estilo Resolve |
| Chat integrado, silencios, presets masivos, vídeo como código | No comprobado |

## Opciones

| Opción | A favor | En contra |
| --- | --- | --- |
| Partir de FilmCraft (fork) | Años de trabajo ya hechos; centrarse en lo diferencial | Muy grande, cambia muy rápido y depende de repositorios propios |
| Escribir desde cero | Control total y diseño propio | Rehacer códecs, línea de tiempo y render |

**Recomendación:** partir de FilmCraft si la prueba en este equipo es satisfactoria. Antes de decidir: abrirlo,
importar un `.prproj` propio, reproducir material pesado y exportar.

Si se bifurca, conservar licencias y atribuciones, y cambiar nombre y marca.
