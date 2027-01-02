# Capturas de pantalla: UFO

Esta carpeta contiene las capturas de la GUI de UFO en Windows 11, regeneradas el 2027-01-01 con el rediseño visual inspirado en Nusa y su dock inferior de iconos (ver `AGENTE.md`, §5.3 y §6). La ventana se muestra en su tamaño por defecto: notch colapsada de 176×34 px y panel expandido de 460×440 px, ambos pegados al borde superior.

## Archivos

| Archivo | Contenido |
|---|---|
| `collapsed.png` | Notch colapsada con el anillo de estado verde y el reloj |
| `expanded_clock.png` | Módulo Clock expandido (hora grande, fecha, huso horario y dock inferior con Clock activo en verde) |
| `expanded_sysmon.png` | System Monitor expandido (tarjetas de CPU y memoria, red, núcleos y scroll) |
| `expanded_terminal.png` | Terminal ejecutando `cargo build && cargo test` |
| `expanded_logview.png` | Log Viewer mostrando el final de `AGENTE.md` |
| `expanded_snippets.png` | Snippets con dos entradas de ejemplo (chips, Copy y borrar) y el icono de notas activo en amarillo en el dock |
| `expanded_settings.png` | Settings con sliders, toggle de click-through y acciones de datos |
| `build_test.png` | Terminal con la salida de `cargo build && cargo test` y los 9 tests superados |

Las capturas miden 540×60 px (`collapsed.png`) o 540×495 px (las expandidas) y recortan la zona superior central de la pantalla.

## Cómo regenerarlas

1. Sigue `AGENTE.md` §3.8 para compilar y ejecutar: `cargo run --release`.
2. Captura cada estado (colapsado y expandido por módulo); para cambiar de módulo usa el dock inferior, las flechas `‹ ›` o los puntos de página.
3. Guarda los PNG aquí con los nombres de la tabla.
4. Registra los resultados en `AGENTE.md` §5.

Formato PNG y resolución libre. Para capturar la notch colapsada, aleja el puntero de la ventana; para las expandidas, mantén el puntero dentro del panel y pulsa `Esc` antes de la siguiente captura si quieres volver al estado colapsado.
