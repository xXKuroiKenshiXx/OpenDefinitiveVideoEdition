# Open Definitive Video Editor

Un editor de vídeo libre, escrito en Rust, que toma los conceptos probados de Premiere y añade lo que falta: vídeo
como código, edición con agentes, subtítulos animados, corte de silencios y muchos presets.

Parte de [FilmCraft](https://github.com/storytold/filmcraft) (MIT o Apache-2.0), al que se le siguen incorporando
novedades, e incluye dentro del propio repositorio todo lo que ese proyecto traía de fuera (`vendor/`).

## Compilar y abrir

```powershell
cargo run --release -p filmcraft
```

Los nombres internos de los paquetes siguen siendo `filmcraft-*` para poder seguir fusionando las novedades.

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
