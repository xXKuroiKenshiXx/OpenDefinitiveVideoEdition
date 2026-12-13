# Estado y siguientes pasos

## Orden pedido (2026-12-13)

1. Traer las funciones de OpenPremier (`from-openpremier.md`) y comprobar que funcionan.
2. Interfaz: ventanas, comportamiento y aspecto lo más parecidos posible a Premiere (diseño propio, sin copiar
   recursos de Adobe).
3. Vídeo como código, al estilo Remotion.
4. Seguir incorporando lo útil de FilmCraft (`upstream`), revisado antes.

## Hecho

- Todo en un repositorio; `upstream/main` fusionado el 2026-12-13.
- Arrastrar una función de la lista a una tecla del teclado de atajos (con prueba).
- Pegar con Ctrl+V imágenes del portapapeles y archivos, en la línea de tiempo y en el panel Proyecto: ya venía en
  FilmCraft. La imagen se guarda en la carpeta de capturas del proyecto, si no junto al proyecto, y si no está
  guardado en `%APPDATA%\FilmCraft\Pasted Images`. No probado a mano todavía.

## Fork de NoelGisler (`osmo360`)

23 commits: importación y cosido de vídeo 360 (Insta360, DJI Osmo 360) y el efecto Sphere Reframe. Revisión
estática: sin binarios, sin `build.rs` nuevo, sin red, sin ejecución de procesos ni `unsafe` añadido. No es una
auditoría completa. Se fusiona sin conflictos con `upstream/main`. **No incorporado**: solo interesa si se edita 360.
