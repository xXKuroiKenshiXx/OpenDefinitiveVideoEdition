# Estado y siguientes pasos

## Orden

1. Traer las funciones de OpenPremier ([lista](docs/from-openpremier.md)): subtítulos animados, silencios, efectos.
2. Interfaz: ventanas, comportamiento y aspecto lo más parecidos posible a Premiere, con diseño propio.
3. Vídeo como código, al estilo Remotion (se toma la idea; su licencia no permite copiar el código).
4. Seguir incorporando lo útil de FilmCraft (`upstream`), revisado antes.

## Hecho

- Un solo repositorio, con las dependencias de ArtCraft en `vendor/`.
- `upstream/main` fusionado el 2026-12-13.
- Vídeo 360 (Insta360, DJI Osmo 360 y Sphere Reframe), tomado del fork de NoelGisler. Sin probar con material real.
- Arrastrar una función de la lista a una tecla del teclado de atajos.
- Pegar imágenes y archivos con Ctrl+V: ya venía en FilmCraft.

## Puntos de partida

| Tema | Hoy | Falta |
| --- | --- | --- |
| Subtítulos | Pistas, importar y exportar, estilos propios | Palabra resaltada y muchos estilos de fábrica |
| Silencios | A partir de la transcripción | Detección por audio, vista previa y lotes |
| Efectos | Miniaturas fijas en los presets de color | Miniatura animada por efecto y transición |
| Línea de tiempo | `vendor/craft-libs` | Zoom y desplazamiento como Premiere |
| Vídeo como código | No existe | Diseñarlo |
| MCP | Existe | Probarlo y mejorarlo |

OpenPremier es GPL-3.0 y este repositorio es MIT o Apache-2.0: solo se trae código propio.

La hoja de ruta original está en [docs/filmcraft-roadmap.md](docs/filmcraft-roadmap.md).
