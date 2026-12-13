# Plan del fork

Decidido el 2026-12-13: OpenEditor parte de FilmCraft y se va cambiando lo que no encaje.

- Un solo repositorio: rama `openeditor`, remoto `upstream` = `storytold/filmcraft`.
- Las dependencias de ArtCraft están en `vendor/` y estas notas en `openeditor/`.
- AdobeAtlas queda fuera: es privado y este repositorio podrá publicarse.

## Punto de partida (Observado en el código, sin probar en ejecución)

| Tema | FilmCraft hoy | Qué falta |
| --- | --- | --- |
| Subtítulos | Pistas, importar y exportar, estilos y presets propios, grabado en el vídeo | Palabra resaltada al hablar ([#4982](https://github.com/storytold/filmcraft/issues/4982), abierto) y muchos estilos de fábrica |
| Silencios | Quitar pausas y muletillas a partir de la transcripción | Detección por audio, previsualización y lotes ([#3757](https://github.com/storytold/filmcraft/issues/3757), abierto) |
| Efectos | Miniaturas fijas en los presets de color | Miniatura animada por efecto y transición |
| Línea de tiempo | Widget compartido de `craft-libs`; rueda configurable | Zoom y desplazamiento como Premiere |
| Vídeo como código | No encontrado | Diseñarlo |
| MCP | Existe | Probarlo y mejorarlo |

El comportamiento de la línea de tiempo vive en `vendor/craft-libs`.

## Qué recuperar de OpenPremier (publicado en GitHub)

- Subtítulos animados con 26 estilos (`op-core/src/captions.rs`, `op-render/src/captions.rs`).
- Silencios, muletillas y tomas repetidas (`op-silence`, `docs/silence.md`).
- Vistas previas animadas de efectos (`op-application/src/effect_preview.rs`).

OpenPremier es GPL-3.0 y FilmCraft es MIT o Apache-2.0. Si todo ese código es propio, se puede volver a licenciar;
si algo viene de terceros bajo GPL, el fork pasaría a ser GPL. Revisar antes de copiar.

## Proyectos parecidos

- [AutoCut](https://github.com/moheshmohan/AutoCut): derivado de FilmCraft para editar con agentes y modelos
  locales. Es lo más cercano encontrado; revisarlo antes de diseñar la parte de agentes.
- La búsqueda cubrió los forks con más estrellas y la búsqueda por nombre, no los miles de forks.

## Remotion

Su licencia no es de código abierto libre: gratis para particulares y empresas de hasta 3 personas, y prohíbe
vender o relicenciar derivados. No se copia ni se integra su código. Se toma la idea (el vídeo descrito como
código) con un formato propio.

## Orden propuesto

1. Compilar, probar y anotar lo que no convence.
2. Subtítulos: estilos y resaltado por palabra.
3. Silencios por audio.
4. Miniaturas animadas en el panel de efectos.
5. Línea de tiempo y ventanas, comparando con Premiere en ejecución.
6. Vídeo como código y MCP.

## Para no separarse de upstream

Cambios pequeños, funciones nuevas en crates propios y traer `upstream/main` a menudo.
Antes de publicar: nombre y marca propios, conservando licencias y atribuciones.
