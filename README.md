# Open Definitive Video Editor

Un editor de vídeo libre, escrito en Rust, que toma los conceptos probados de Premiere y añade lo que falta: vídeo
como código, edición con agentes, subtítulos animados, corte de silencios y muchos presets.

Parte de [FilmCraft](https://github.com/storytold/filmcraft) (MIT o Apache-2.0), al que se le siguen incorporando
novedades, e incluye dentro del propio repositorio todo lo que ese proyecto traía de fuera (`vendor/`).

## Qué añade respecto a FilmCraft

- Nombre, icono y aspecto propios, cercanos a Premiere.
- Tres espacios de trabajo: Short Video, Color Page y Storyline.
- Importación de proyectos de Premiere con títulos, textos, más efectos y color.
- Bajar la versión de un proyecto de Premiere (menú Archivo).
- Limpieza de voz con red neuronal, en el propio equipo.
- Interfaz completa en español y detección del idioma al transcribir.

Lo que falta está en [FEATURES.md](FEATURES.md).

## Versiones

Todavía no hay ninguna publicada. Cada versión listará aquí lo que incluye. El programa busca actualizaciones en
[este repositorio](https://github.com/xXKuroiKenshiXx/OpenDefinitiveVideoEdition/releases).

## Compilar y abrir

Doble clic en `compilar.bat`, o:

```powershell
cargo run --profile local -p openeditor
```

## Documentos

| Necesitas | Lee |
| --- | --- |
| Qué se quiere construir | [docs/vision.md](docs/vision.md) |
| Estado y siguientes pasos | [ROADMAP.md](ROADMAP.md) |
| Qué traer de OpenPremier | [docs/from-openpremier.md](docs/from-openpremier.md) |
| Nombres y atajos | [docs/naming.md](docs/naming.md) |
| Por qué se partió de FilmCraft | [docs/origin.md](docs/origin.md) |
| Arquitectura | [docs/architecture.md](docs/architecture.md) |
| README original de FilmCraft | [docs/filmcraft-readme.md](docs/filmcraft-readme.md) |

Licencias y atribuciones: `LICENSE-MIT`, `LICENSE-APACHE`, `NOTICE` y `ATTRIBUTION.md`.
