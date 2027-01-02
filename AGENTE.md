# AGENTE.md: ejecución en un PC real

Este documento explica cómo completar en un PC con acceso normal a internet las tareas que el sandbox de Arena no pudo hacer: instalar Rust, descargar las dependencias de crates.io, compilar, ejecutar los tests, corregir errores de compilación, abrir la GUI y documentar el resultado con capturas de pantalla.

El sandbox solo tiene salida a `github.com`. `crates.io`, `static.rust-lang.org` y los mirrors de Debian devuelven HTTP `000`, así que allí no se pudo instalar Rust ni compilar. En un PC real esos accesos funcionan; este documento sirve de guía tanto a una IA como a una persona.

## 0. Contexto del proyecto

- Nombre: `ufo` v0.1.0, edition 2021.
- Aplicación: companion de escritorio tipo Dynamic Island para desarrolladores en Windows y Linux, hecho con Rust y egui/eframe. Ocupa una notch flotante arriba en el centro, pegada al borde superior, y se expande al pasar el ratón. Su estética está inspirada en Nusa (negro puro, esquinas inferiores redondeadas, anillo verde, puntos de página y tarjetas oscuras).
- Estructura:
  - `src/main.rs`: entrada y opciones de ventana nativa.
  - `src/app.rs`: máquina de estados (notch, animación y host de módulos).
  - `src/theme.rs`: sistema de diseño (paleta, fuentes nativas, iconos vectoriales y widgets propios).
  - `src/module.rs`: trait `Module` y `ModuleCtx`.
  - `src/config.rs` y `src/state.rs`: `Config` y `AppState`, persistidos en JSON.
  - `src/paths.rs`: `data_dir()`, ruta común de `config.json` y `state.json`.
  - `src/modules/*`: 6 módulos (clock, sysmon, terminal, logview, snippets y settings).
- Dependencias declaradas en `Cargo.toml`: eframe 0.29 (features wgpu, wayland y x11), egui 0.29, serde 1, serde_json 1, sysinfo 0.32, directories 5 y chrono 0.4.
- Tests actuales: 9 tests unitarios en `src/config.rs`, `src/state.rs` y `src/app.rs`, que comprueban `Default`, el round-trip de `serde`, el easing, el wrap-around de módulos y los límites de geometría.
- CI: `.github/workflows/ci.yml`, con build y test en Ubuntu y Windows.

## 1. Prerrequisitos del PC real

- Linux con X11 o Wayland, o Windows 10/11.
- Conexión a internet con acceso a crates.io y a rustup.
- `git` instalado.
- Unos 2 GB libres: wgpu y egui generan muchos artefactos de compilación.
- En Linux, las librerías del sistema indicadas en §3.3.
- En Windows, los MSVC Build Tools (Visual Studio Build Tools o `winget install Microsoft.VisualStudio.2022.BuildTools`).

## 2. Flujo recomendado

1. §3.1: ubicar el repositorio.
2. §3.2: instalar Rust.
3. §3.3: instalar las dependencias del sistema (solo Linux).
4. §3.4: descargar las dependencias de crates.io con `cargo fetch`.
5. §3.5: compilar con `cargo build --release`.
6. §3.6: ejecutar los tests con `cargo test --verbose`.
7. §3.7: pasar `cargo fmt --check` y `cargo clippy`.
8. §3.8: ejecutar la GUI y capturar las pantallas de §6 en `screenshots/`.
9. §5: documentar los resultados en este archivo.
10. §7 (opcional): subir los cambios y abrir un PR.

## 3. Pasos detallados

### 3.1 Ubicar el repositorio
```bash
cd <donde-quieras>
git clone https://github.com/rmdvcd/UFO.git ufo && cd ufo
git checkout arena/2b9a91eb-ufo   # rama de trabajo
```

### 3.2 Instalar Rust (rustup)
```bash
# Linux/macOS/WSL
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
source "$HOME/.cargo/env"

# Windows (PowerShell)
# irm https://static.rust-lang.org/rustup/dist/x86_64-pc-windows-msvc/rustup-init.exe -OutFile rustup-init.exe
# .\rustup-init.exe -y

rustc --version
cargo --version
rustup component add rustfmt clippy
```

El proyecto requiere Rust 1.85.1 o superior (ver README y `Cargo.lock`). Si `cargo` falla por `resolver` o MSRV, ejecuta `CARGO_RESOLVER_INCOMPATIBLE_RUST_VERSIONS=fallback cargo update`.

### 3.3 Dependencias del sistema (solo Linux)
```bash
sudo apt-get update
sudo apt-get install -y --no-install-recommends \
  pkg-config \
  libx11-dev libxkbcommon-dev libxkbcommon-x11-dev \
  libwayland-dev libxrandr-dev libxinerama-dev \
  libxcursor-dev libxi-dev libvulkan-dev libasound2-dev
# X11 también suele requerir libxkbcommon-x11-0 en runtime:
sudo apt-get install -y libxkbcommon-x11-0
```

### 3.4 Descargar dependencias de crates.io
```bash
cargo fetch          # descarga todo el árbol (345 crates y el paquete local, según Cargo.lock)
```

Si la descarga se cuelga con errores HTTP/2 (`Connection was reset`, `Failed receiving HTTP2 data`), prueba:

```bash
CARGO_HTTP_MULTIPLEXING=false CARGO_NET_RETRY=5 CARGO_HTTP_TIMEOUT=120 cargo fetch
```

En PowerShell:

```powershell
$env:CARGO_HTTP_MULTIPLEXING = "false"
$env:CARGO_NET_RETRY = "5"
$env:CARGO_HTTP_TIMEOUT = "120"
cargo fetch
```

### 3.5 Compilar
```bash
cargo build --release
# Si falla, anota el error y aplica las correcciones de §4.
```

### 3.6 Ejecutar los tests
```bash
cargo test --verbose
# Debe ejecutar los 9 tests de config.rs, state.rs y app.rs:
#   app::tests::smoothstep_endpoints_and_midpoint
#   app::tests::wrap_index_wraps_both_ways
#   app::tests::clamped_geometry_respects_bounds
#   config::tests::default_config_values
#   config::tests::config_serde_roundtrip
#   config::tests::config_clone_is_equal
#   state::tests::default_state_is_empty
#   state::tests::snippet_serde_roundtrip
#   state::tests::appstate_serde_roundtrip
```

### 3.7 Análisis estático
```bash
cargo fmt --all -- --check
cargo clippy --all-targets
# Las advertencias no bloquean, pero conviene corregir las que tengan sentido.
```

### 3.8 Ejecutar la GUI
```bash
cargo run --release
```

La app aparece como una notch arriba en el centro. Pasa el ratón para expandirla; cambia de módulo con `‹ ›`, las flechas del teclado o la rueda, y pulsa `Esc` para cerrar. Captura las pantallas indicadas en §6.

En Linux sin pantalla (headless o por SSH) hace falta una sesión gráfica. Usa `xvfb-run -a cargo run --release` (paquete `xvfb`) o ejecuta la app desde un escritorio X11/Wayland.

## 4. Correcciones y verificaciones (histórico)

Estos puntos se detectaron al revisar el código antes de compilar. Todos están resueltos en §5.3.

### 4.1 Ancho mínimo distinto en dos sitios

`src/main.rs` fijaba `with_min_inner_size(egui::vec2(360.0, 42.0))` y `src/app.rs` calculaba `self.config.width.clamp(320.0, 900.0)`. Si `config.width` era menor que 360, eframe podía rechazar el `InnerSize`.

Resuelto: `MIN_WIDTH = 360.0` y `MAX_WIDTH = 900.0` viven en `src/config.rs` y los usan `main.rs`, `app.rs` y el slider de Settings.

### 4.2 `data_dir()` duplicado

`src/config.rs` y `src/state.rs` definían la misma función.

Resuelto: movida a `src/paths.rs` como `pub fn data_dir()`; `config.rs` y `state.rs` la importan de ahí.

### 4.3 APIs de egui 0.29

- `ui.strong(&s.title)` en `src/modules/snippets.rs`: compila tal cual.
- `ViewportCommand::MousePassthrough(bool)` en `src/app.rs`: existe y compila en egui 0.29.

### 4.4 Click-through: limitación conocida

`src/app.rs` y `src/modules/settings.rs`: con una sola ventana, activar `click_through` desactiva la detección de hover, porque la ventana deja de recibir eventos de puntero. El README documenta el problema; la solución recomendada es una segunda ventana de hit-test. No se cambió.

### 4.5 Tests adicionales

Resuelto: se extrajeron a funciones libres sin egui (`smoothstep`, `wrap_index` y `clamped_geometry` en `src/app.rs`) con tres tests nuevos.

### 4.6 Errores de compilación no previstos

No apareció ninguno fuera de los avisos de Clippy corregidos (ver §5.3).

## 5. Resultados de la ejecución

Sección completada el 2026-12-28 en Windows 11 con Rust 1.100.1.

### 5.1 Entorno

| Ítem | Valor |
|---|---|
| SO | Windows 11 (x86_64-pc-windows-msvc) |
| Rust (`rustc --version`) | `rustc 1.100.1 (20ddd0171 2026-11-25)` |
| Cargo (`cargo --version`) | `cargo 1.100.1 (3acc79c0c 2026-11-05)` |
| Fecha de ejecución | 2026-12-28 |

### 5.2 Resultados de ejecución

| Paso | Comando | Estado | Notas |
|---|---|---|---|
| fetch | `cargo fetch` | Correcto con ajuste de red | La primera descarga se quedó colgada en HTTP/2 con errores `[56] Connection was reset` y `[55] Failed receiving HTTP2 data`. Con `CARGO_HTTP_MULTIPLEXING=false`, `CARGO_NET_RETRY=5` y `CARGO_HTTP_TIMEOUT=120`, `cargo test` descargó las 345 crates de `Cargo.lock` y compiló. |
| build | `cargo build --release` | Correcto | Terminado en 2m 25s sin advertencias. |
| test | `cargo test` | Correcto | 9 tests superados, 0 fallos (6 originales + 3 nuevos de `app.rs`). |
| fmt | `cargo fmt --all -- --check` | Correcto | El repositorio ya estaba formateado tras las correcciones. |
| clippy | `cargo clippy --all-targets` | Correcto | 4 avisos iniciales (`unnecessary_map_or`, `needless_range_loop`, `for_kv_map`, `field_reassign_with_default`), corregidos; sin avisos después. |
| run GUI | `cargo run --release` | Correcto | La ventana "UFO" arranca, responde y muestra la notch colapsada; al pasar el ratón se expande y permite recorrer los 6 módulos. |

### 5.3 Correcciones aplicadas

- 4.1: `MIN_WIDTH`/`MAX_WIDTH` en `src/config.rs` (360 y 900); `main.rs`, `app.rs` y `src/modules/settings.rs` usan las mismas constantes.
- 4.2: `data_dir()` movida a `src/paths.rs` y reutilizada desde `config.rs` y `state.rs`.
- 4.3: sin cambios; ambas APIs compilan en egui 0.29.
- 4.4: sin cambios; click-through sigue documentado como limitación.
- 4.5: `smoothstep`, `wrap_index` y `clamped_geometry` extraídas en `src/app.rs` con tests de puntos extremos, wrap-around y clamps de anchura/altura.
- Extras: `Stroke::new(1.0_f32, accent)` elimina el aviso `float_literal_f32_fallback` de Rust 1.100; bucles de `app.rs` y `sysmon.rs` ajustados según Clippy; `src/main.rs` registra el módulo `paths`.
- Rediseño visual Nusa (2026-12-30): añadido `src/theme.rs` con tokens de color (negro puro `#000000`, superficies `#1C1C1E`/`#2C2C2E`/`#3A3A3C`, acentos iOS), carga en tiempo de ejecución de fuentes nativas (`Segoe UI`/`Segoe UI Semibold` y `Cascadia Mono`/`Consolas` en Windows; DejaVu/Liberation en Linux, con fallback a las fuentes de egui), iconos vectoriales y widgets propios (tarjetas, botones, chips, sliders, toggle, barras de progreso, campos de texto, estado vacío con borde discontinuo, anillo de estado y puntos de página).
- `src/app.rs` (2026-12-30): notch pegada al borde superior con esquinas inferiores redondeadas; píldora colapsada de 176×34 px con anillo verde y resumen del módulo centrado; barra superior con título, reloj, anillo y pin; puntos de página fijados al pie y flechas `‹ ›` en los márgenes laterales; área de contenido de tamaño fijo para que los puntos no salten entre módulos. Se conservan hover, pin, `Esc`, flechas, rueda y click-through.
- `src/config.rs` y `src/main.rs` (2026-12-30): nuevos valores por defecto (`width = 460`, `collapsed_h = 34`, `expanded_h = 440`, `COLLAPSED_WIDTH = 176`) y tamaño inicial mínimo de la píldora; tests de geometría actualizados.
- `src/modules/*` (2026-12-30): reestilizados los 6 módulos con el tema (Clock centrado, SysMon con tarjetas y barras, Terminal/LogView con tarjetas de salida, Snippets con botón amarillo y estado vacío discontinuo, Settings con sliders/toggle/acciones). Se mantiene la lógica y los ids de los módulos.
- `src/module.rs` (2026-12-30): `#[allow(dead_code)]` en `icon()` porque la nueva UI usa iconos vectoriales del tema y ya no llama a ese método.
- Ajuste Nusa (2027-01-01): `src/theme.rs` añade iconos vectoriales de módulo (`Clock`, `Activity`, `Terminal`, `Logs`, `Note`, `Settings`) y `page_dock`, un dock cápsula oscuro con un icono por página, el activo teñido con su color de acento y separador antes de Settings; `panel_frame` redondea las cuatro esquinas como el panel flotante de las capturas de Nusa.
- `src/app.rs` (2027-01-01): barra superior con reloj sin espacio y en mayúsculas (`%-I:%M%p`, p. ej. `1:09PM`), dock de iconos sobre los puntos de página en el pie y mismas acciones de navegación; `src/modules/clock.rs` usa el mismo formato en la píldora colapsada.
- `src/modules/settings.rs` (2027-01-01): espaciado compactado y pie decorativo eliminado para que las tarjetas y acciones de Settings quepan sin scroll en 440 px con el nuevo dock.

### 5.4 Capturas de pantalla (`screenshots/`)

Generadas las 8 capturas con la app en ejecución: `collapsed.png`, `expanded_clock.png`, `expanded_sysmon.png`, `expanded_terminal.png`, `expanded_logview.png`, `expanded_snippets.png`, `expanded_settings.png` y `build_test.png`. La de `build_test.png` muestra el Terminal ejecutando `cargo build && cargo test` con 9 tests superados; `expanded_logview.png` usa `AGENTE.md` como archivo y `expanded_snippets.png` tiene dos snippets de ejemplo. Todas se regeneraron el 2027-01-01 con el rediseño Nusa y el dock de iconos en el tamaño por defecto (540×60 px la colapsada y 540×495 px las expandidas).

### 5.5 Conclusión

El proyecto compila en release, pasa `cargo test` (9/9), `cargo fmt --check` y `cargo clippy --all-targets` sin avisos, y la GUI funciona en Windows 11 con Rust 1.100.1. Las correcciones de §4 están aplicadas y documentadas en §5.3.

Queda como mejora futura, fuera de este alcance, la segunda ventana de hit-test para click-through (§4.4) y el PTY interactivo del Terminal.

### 5.6 Verificación del rediseño (2026-12-30, refinado 2027-01-01)

| Paso | Comando | Estado | Notas |
|---|---|---|---|
| build | `cargo build --release` | Correcto | Sin advertencias. |
| test | `cargo test` | Correcto | 9 tests superados, 0 fallos. |
| fmt | `cargo fmt --all -- --check` | Correcto | Código formateado. |
| clippy | `cargo clippy --all-targets` | Correcto | Sin avisos. |
| GUI | `target\release\ufo.exe` | Correcto | Verificado en Windows 11: hover y expansión, dock de iconos y puntos de página, flechas `‹ ›`, pin que mantiene el panel con el puntero fuera, `Esc` para colapsar, slider de ancho que redimensiona y recentra la ventana (641×440 px), Terminal ejecutando `cargo build && cargo test`, Log Viewer siguiendo `AGENTE.md`, Snippets con dos entradas y ajustes de Settings sin scroll en 440 px. |

El diseño toma como referencia la app Nusa en ejecución: panel negro puro pegado al borde superior con las cuatro esquinas redondeadas, anillo de estado verde con rayo, reloj `1:09PM`, dock inferior de iconos con acento por módulo, puntos de página debajo, tipografía semibold compacta y tarjetas oscuras. No se modificaron la licencia, el propósito ni la lógica de los módulos.

## 6. Capturas de pantalla (`screenshots/`)

Guarda en esta carpeta los PNG generados al ejecutar la app, con los nombres de §5.4:

- `collapsed.png`: notch colapsada.
- `expanded_clock.png`, `expanded_sysmon.png`, `expanded_terminal.png`, `expanded_logview.png`, `expanded_snippets.png` y `expanded_settings.png`.
- `build_test.png`: terminal mostrando `cargo build` y `cargo test` con los tests superados.

Formato PNG y resolución libre. La carpeta ya incluye `screenshots/README.md` con estas instrucciones.

Herramientas para capturar:

- Linux X11: `scrot -s` o `gnome-screenshot -a`.
- Linux Wayland: `grim -g "$(slurp)"`.
- Windows: `Win + Shift + S` (Recortes) o `Win + Alt + PrtSc` para la ventana activa.

## 7. Notas finales

- No cambies la licencia ni el propósito del proyecto.
- Mantén los cambios mínimos y documenta cada uno en §5.3.
- Si implementas la segunda ventana de hit-test para click-through (§4.4), descríbelo en §5.5 y añade un test si es posible.
- Al terminar, haz commit de `AGENTE.md`, los cambios de código y `screenshots/`. Si quieres, abre un PR de `arena/2b9a91eb-ufo` hacia `main`.
- El CI existente (`.github/workflows/ci.yml`) también verifica el build al hacer push de la rama a GitHub.

---

## 8. Funciones añadidas: reproductor, descargas, archivos, GPU, ventiladores/RGB, sistema

Estos módulos se compilaron en CI (Windows + Linux) pero **no se han probado en
hardware real**. Verifica cada uno y documenta resultados en §5.

| Módulo | Qué hace | Requisitos | Cómo verificar |
|---|---|---|---|
| 🎵 Media Player | Cola de reproducción (mp3, wav, flac, ogg), play/pausa/anterior/siguiente, volumen | Salida de audio (ALSA en Linux, por defecto en Windows) | Añade un mp3 desde 🗂 Files (➕ Playlist), pulsa ▶. Sin dispositivo de audio muestra un aviso. |
| 🗂 Files & Quick Look | Explorador, Quick Look de texto/imágenes/metadatos | Ninguno | ↑ ↓ mueven, Enter abre carpetas, Espacio alterna Quick Look, Retroceso sube. |
| ⬇ Download Manager | Descargas HTTP(S) concurrentes a la carpeta de Descargas con progreso y cancelación | Red | Pega una URL de un archivo pequeño y comprueba el progreso y el archivo en disco. |
| 🎮 GPU | Carga, VRAM, temperatura, potencia, relojes; límite de potencia (NVIDIA) | NVIDIA: `nvidia-smi` en PATH. AMD: driver `amdgpu` (Linux) | Sin GPU muestra "No GPU detected". Cambiar el límite de potencia suele requerir root/administrador. |
| 🌀 Fans & RGB | RPM y PWM de ventiladores (hwmon, Linux, solo lectura), temperaturas, color RGB estático | Linux: sensores hwmon. RGB: CLI `openrgb` en PATH | Si OpenRGB no está, el panel lo indica. "List devices" muestra los dispositivos disponibles. |
| 🔔 System & Alerts | No molestar (banners), notificación de prueba, modo oscuro, transparencia | Windows: `reg` y `powershell`. Linux: GNOME con `gsettings` | Alterna cada opción y comprueba el ajuste en el SO. |

### 8.1 Limitaciones conocidas (no son bugs)
- **Control de ventiladores**: no implementado. En Linux escribir PWM exige root y soporte por placa; en Windows el control depende de software del fabricante.
- **RGB**: solo color estático a través de OpenRGB; no hay control genérico por sistema.
- **Overclock de GPU (offsets de reloj/voltaje, curvas de ventilador)**: requiere NVML o herramientas tipo Afterburner. No se expone aquí.
- **Notificaciones**: no hay historial de notificaciones; el panel controla No molestar y envía avisos de prueba.
- **Modo oscuro en Windows**: algunas aplicaciones necesitan reiniciarse para aplicarlo.
- **Dependencias nuevas**: `rodio`, `ureq`, `image`. El `Cargo.lock` se actualiza en el primer `cargo build` sin `--locked`; confírmalo tras compilar. Con Rust 1.85.1 algunas dependencias transitivas pueden exigir una versión más reciente (usa `CARGO_RESOLVER_INCOMPATIBLE_RUST_VERSIONS=fallback` o actualiza el toolchain).

