# Capturas de pantalla: UFO

Esta carpeta contiene las capturas de la GUI de UFO en Windows 11, generadas el 2026-12-28 (ver `AGENTE.md`, §5.4 y §6).

## Archivos

| Archivo | Contenido |
|---|---|
| `collapsed.png` | Notch colapsada (reloj) |
| `expanded_clock.png` | Módulo Clock expandido |
| `expanded_sysmon.png` | System Monitor expandido (CPU, memoria, discos, red y procesos) |
| `expanded_terminal.png` | Terminal ejecutando `cargo build && cargo test` |
| `expanded_logview.png` | Log Viewer mostrando el final de `AGENTE.md` |
| `expanded_snippets.png` | Snippets con dos entradas de ejemplo (botones Copy y borrar) |
| `expanded_settings.png` | Settings |
| `build_test.png` | Terminal con la salida de `cargo build && cargo test` y los 9 tests superados |

## Cómo regenerarlas

1. Sigue `AGENTE.md` §3.8 para compilar y ejecutar: `cargo run --release`.
2. Captura cada estado (colapsado y expandido por módulo).
3. Guarda los PNG aquí con los nombres de la tabla.
4. Registra los resultados en `AGENTE.md` §5.

Formato PNG y resolución libre.
