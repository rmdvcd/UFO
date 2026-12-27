# Capturas de pantalla — UFO

Esta carpeta contiene las capturas de pantalla generadas al ejecutar UFO en un
PC real (ver `AGENTE.md`, sección §4 y §6). El sandbox de Arena no pudo
compilar ni correr la GUI, por lo que estas imágenes deben producirse fuera de
ese entorno.

## Archivos esperados (nombres sugeridos)

| Archivo | Contenido |
|---|---|
| `collapsed.png` | Notch colapsada (reloj) |
| `expanded_clock.png` | Módulo Clock expandido |
| `expanded_sysmon.png` | System Monitor expandido (CPU/mem/discos/red/procesos) |
| `expanded_terminal.png` | Terminal ejecutando un comando |
| `expanded_logview.png` | Log Viewer con un archivo cargado |
| `expanded_snippets.png` | Snippets (añadir / copiar / borrar) |
| `expanded_settings.png` | Settings |
| `build_test.png` | Terminal mostrando `cargo build` + `cargo test` en verde |

## Cómo generarlas

1. Sigue `AGENTE.md` §3.8 para compilar y ejecutar: `cargo run --release`.
2. Captura cada estado (colapsado y expandido por módulo).
3. Guarda los PNG aquí con los nombres de arriba.
4. Registra los resultados en `AGENTE.md` §5.

Formato: PNG. Resolución libre.
