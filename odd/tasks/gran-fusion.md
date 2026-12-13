# La gran fusión

Objetivo: un solo programa (Open Definitive Video Editor) y una sola carpeta con edición, color y VFX.
Rama `openeditor`. Pruebas con `cargo test -p <crate>`; compilación diaria con `compilar.bat`.

## Specs

- **S1** «fusionar lo de cortar al ritmo de la música y quitar […] Muletillas»
- **S2** «revisar bien todos esos programas […] sacar el código importante e fusionarlo con el nuestro», y los forks
  «que añaden más efectos o más cosas».
- **S3** «¿Hay formas de probar el programa sin tener que compilarlo todo el tiempo?»
- **S4** «la colorimetría, el formato de nodos y cómo funciona el tema del color. Todo en un apartado muy parecido como
  funciona en DaVinci Resolve». «por ahora lo vamos a dejar así, pero vamos a tener como una especie de placeholder».
- **S5** «tener el Effect Craft […] en nuestro programa de Open Editor, pero no va a ser un programa aparte, va a ser
  integrar todas esas funciones», como «otro apartado» para «hacer VFX», con «todas las dependencias» en una «única
  carpeta».
- **S6** «Open Definitive Video Editor podríamos usar ese nombre […] y ponerlo en todos lados».

## Estado de partida (comprobado el 2026-12-13)

- Quitar pausas y muletillas ya existe: `transcript.removePauses` y `transcript.removeFillers` (menú Secuencia ▸
  Transcript), sobre una transcripción con Whisper, activo por defecto. Sin probar con audio real.
- Detección de tiempos musicales ya existe (`crates/audio-dsp/src/remix.rs`), pero solo la usa Remix. Falta una orden
  que ponga marcadores o cortes en los tiempos.
- Forks de FilmCraft: 7846; 109 con commits propios entre los revisables (empujados después de crearse, hasta 1200
  más recientes). Forks de EffectCraft: 63 con commits propios entre los 800 más recientes.
- EffectCraft: unos 30 crates, fija otra revisión de `craft-libs` que la nuestra y repite nombres (engine, project,
  time, render), así que hay que renombrarlos y adaptarlos.

### Candidatos (solo títulos de commits leídos; revisar código y licencia antes de copiar)

| Fork | Aporta |
|---|---|
| iannitram/filmcraft | Importar proyectos reales de Premiere: efectos, fundidos y títulos |
| vansyson1308/editfilm | Reencuadre a 9:16, rampas de velocidad, packs de música y sonidos |
| akaydevelop/maku-editor | Subtítulos con resaltado por palabra y color por hablante |
| daverbj/filmcraft | Limpieza de voz en el equipo (DeepFilterNet 3) |
| IALatinoamerica/My-Faster-Filmcraft, mcalapurge/filmcraft, JMB702/filmcraft | Rendimiento y efectos en GPU |
| maarrsel/MarselFx | Paquete de efectos y animaciones (MIT) |
| web-dev-nav/autoedit-filmcraft | Ideas de ritmo (Python y solo macOS: se reimplementa) |
| moheshmohan/AutoCut | Voces y generación con modelos locales: no es prioritario, ya hay MCP |
| eliasx45/effectcraft | Más fidelidad con proyectos de After Effects |

## Tasks

| ID | Specs | Tarea | Estado |
|---|---|---|---|
| T1 | S6 | Nombre visible Open Definitive Video Editor | hecho, falta compilar y probar |
| T2 | S1 | Orden «marcar y cortar al ritmo» | pendiente |
| T3 | S1 | Probar quitar pausas y muletillas con audio real | pendiente |
| T4 | S5 | Traer EffectCraft a la carpeta y compilarlo junto | pendiente |
| T5 | S5 | Página VFX dentro del programa | pendiente |
| T6 | S4 | Página de color con panel de nodos de ejemplo | pendiente (ya existe el espacio de trabajo) |
| T7 | S2 | Portar los candidatos, uno por commit | pendiente |

Los crates y carpetas siguen llamándose `openeditor` por brevedad.

## Log

- **L1** (2026-12-13): pedido del usuario; sus frases están citadas en las specs.
