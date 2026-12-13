# Qué traer de OpenPremier

Fuente: <https://github.com/xXKuroiKenshiXx/OpenPremier> (v0.10.1, GPL-3.0). Lista sacada de su README; el estado
en Open Definitive Video Editor marcado como "por comprobar" no se ha verificado.

| Concepto | En Open Definitive Video Editor | Referencia en OpenPremier |
| --- | --- | --- |
| Subtítulos animados (26 estilos, palabra resaltada) | Sin resaltado | `op-core/src/captions.rs`, `docs/caption-editing.md` |
| Silencios, muletillas, repeticiones y tomas; lotes | Solo por transcripción | `op-silence`, `docs/silence.md`, `docs/openjumpcuts.md` |
| Vistas previas animadas de efectos | Por comprobar; no encontradas | `op-application/src/effect_preview.rs` |
| Efectos, transiciones y presets de estilo | Parcial (tiene catálogo propio) | `docs/effects.md` |
| Efectos de voz y música | Parcial | `op-audio/src/effects.rs` |
| Color por nodos | Por comprobar | `docs/color-nodes.md` |
| Curvas de movimiento, portales de carpetas, acciones rápidas | Por comprobar | `docs/native-plugins.md` |
| Efectos para manga (parallax, cámara, marcos) | Por comprobar | `docs/native-plugins.md` |
| Importar atajos `.kys` | No | `docs/keyboard-shortcuts.md` |
| Comportamiento de la línea de tiempo | Distinto de Premiere | `docs/timeline-behavior.md` |
| Perfiles de rendimiento y modo solo software | Por comprobar | `docs/performance.md`, `docs/interface-and-proxies.md` |
| Degradar la versión de un proyecto de Premiere | Por comprobar | `docs/premiere-compatibility.md` |

Orden: el de `PLAN.md`. Además de esto, añadir más efectos, presets y estilos de subtítulos propios.
