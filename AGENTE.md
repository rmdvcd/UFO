# AGENTE.md — Manual de ejecución para una IA en PC real

> **Propósito.** Este archivo contiene instrucciones completas para que una IA
> (o un humano) ejecute en un PC **con acceso normal a internet** las tareas que
> el sandbox de Arena **no pudo** realizar: instalar la toolchain de Rust,
> descargar las dependencias desde crates.io, compilar, correr los tests,
> corregir errores de compilación, ejecutar la GUI y documentar todo con
> capturas de pantalla.
>
> El sandbox de Arena solo tiene salida a `github.com`; `crates.io`,
> `static.rust-lang.org` (rustup) y los mirror de Debian devuelven HTTP `000`.
> Por eso aquí no se pudo instalar Rust ni compilar. **Tú (la IA en el PC real)
> sí tienes esos accesos; este documento es tu runbook.**

---

## 0. Contexto del proyecto

- **Nombre:** `ufo` v0.1.0 (edition 2021).
- **Qué es:** un *companion* de escritorio estilo "Dynamic Island" para
  desarrolladores en **Windows y Linux**, hecho con **Rust + egui/eframe**.
  Vive como una "notch" flotante arriba-centro y se expande al pasar el ratón.
- **Estructura:**
  - `src/main.rs` — entrada + opciones de ventana nativa.
  - `src/app.rs` — máquina de estados (notch, animación, host de módulos).
  - `src/module.rs` — trait `Module` + `ModuleCtx`.
  - `src/config.rs` / `src/state.rs` — `Config` / `AppState` persistidos en JSON.
  - `src/modules/*` — 6 módulos: clock, sysmon, terminal, logview, snippets, settings.
- **Dependencias (declaradas en `Cargo.toml`):** eframe 0.29 (features wgpu/wayland/x11),
  egui 0.29, serde 1, serde_json 1, sysinfo 0.32, directories 5, chrono 0.4.
- **Tests ya presentes (agregados por el sandbox):** 6 tests unitarios en
  `src/config.rs` y `src/state.rs` (verifican `Default` y round-trip de `serde`).
- **CI ya presente:** `.github/workflows/ci.yml` (build + test en ubuntu y windows).

---

## 1. Prerrequisitos del PC real

- Sistema operativo: **Linux (X11 o Wayland)** o **Windows 10/11**.
- Acceso a internet (crates.io y rustup funciona).
- `git` instalado.
- Espacio libre ~2 GB (crates compilan mucho: wgpu/egui).
- En **Linux** se necesitan librerías del sistema (ver §3.3).
- En **Windows** se necesita el **MSVC build tools** (Visual Studio Build Tools
  o `winget install Microsoft.VisualStudio.2022.BuildTools`).

---

## 2. Flujo recomendado (orden)

1. §3.1 Ubicar el repo
2. §3.2 Instalar Rust
3. §3.3 Instalar dependencias de sistema (solo Linux)
4. §3.4 Descargar dependencias de crates.io (`cargo fetch`)
5. §3.5 Compilar (`cargo build --release`)
6. §3.6 Correr tests (`cargo test --verbose`)
7. §3.7 Análisis estático (`cargo fmt --check`, `cargo clippy`)
8. §3.8 Ejecutar la GUI y capturar pantallas (§4 + carpeta `screenshots/`)
9. §5 Documentar resultados en este mismo archivo
10. §7 (opcional) Subir cambios / abrir PR

---

## 3. Pasos detallados

### 3.1 Ubicar el repo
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
> **Versión mínima:** el proyecto requiere **Rust ≥ 1.85.1** (ver README y `Cargo.lock`).
> Si `cargo` falla con errores de `resolver`/MSRV, usa:
> `CARGO_RESOLVER_INCOMPATIBLE_RUST_VERSIONS=fallback cargo update`.

### 3.3 Dependencias de sistema (solo Linux)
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
cargo fetch          # descarga todo el árbol (303 paquetes según Cargo.lock)
```

### 3.5 Compilar
```bash
cargo build --release
# Si falla, anota el error y aplícale las correcciones de §4.
```

### 3.6 Correr tests
```bash
cargo test --verbose
# Debe ejecutar al menos los 6 tests de config.rs/state.rs:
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
# Reporta advertencias (no bloquean), pero corrige las que tengan sentido.
```

### 3.8 Ejecutar la GUI
```bash
cargo run --release
```
La app aparece como una "notch" arriba-centro. Pasa el ratón para expandir,
usa `‹ ›`, las flechas del teclado o la rueda para cambiar de módulo, y `Esc`
para cerrar. Captura las pantallas indicadas en §4.

> **Linux sin pantalla (headless / SSH):** la GUI necesita una sesión gráfica.
> Usa `xvfb-run -a cargo run --release` (paquete `xvfb`) o ejecuta desde un escritorio X11/Wayland.

---

## 4. Correcciones / verificaciones específicas (hallazgos del sandbox)

El sandbox no pudo compilar, así que **debes confirmar y, si aplica, corregir**
lo siguiente. Para cada ítem: indica en §5 si era un falso positivo, si lo
corregiste, o si requirió otro cambio.

### 4.1 Inconsistencia de ancho mínimo (probable bug)
- `src/main.rs:21` fija `with_min_inner_size(egui::vec2(360.0, 42.0))`.
- `src/app.rs:93` hace `let width = self.config.width.clamp(320.0, 900.0);`.
- **Riesgo:** si `config.width` < 360, eframe puede rechazar el `InnerSize`.
- **Corrección sugerida:** alinear ambos a 360 (o bien cambiar el clamp a
  `clamp(360.0, 1200.0)` y el slider de Settings a `360.0..=1200.0`).

### 4.2 `data_dir()` duplicado
- `src/config.rs:4-6` y `src/state.rs:4-6` definen la misma función idéntica.
- **Corrección sugerida:** crear `src/paths.rs` con `pub fn data_dir()` y
  reexportar desde ambos módulos para eliminar la duplicación.

### 4.3 APIs de egui 0.29 a confirmar al compilar
- `src/modules/snippets.rs:74` → `ui.strong(&s.title)` (pasar `&String`).
  Verifica que `egui 0.29` acepta `&String` en `ui.strong` (impl `From<&String>`).
  Si no compila, usa `ui.strong(s.title.as_str())`.
  **Estado actual:** no se pudo compilar (ver §5.2); queda pendiente de confirmar.
- `src/app.rs:126` → `ViewportCommand::MousePassthrough(bool)`. Confirmar que
  existe en egui 0.29; de lo contrario usa `ViewportCommand::MousePassthrough`.
  **Estado actual:** no se pudo compilar (ver §5.2); queda pendiente de confirmar.

### 4.4 Click-through (limitación conocida, no es bug)
- `src/app.rs:124-129` + `src/modules/settings.rs`: con ventana única,
  `click_through = true` deshabilita la detección de hover (deadlock). El README
  ya lo documenta; la solución recomendada es una segunda ventana "hit-test".
  **No lo cambies** salvo que implementes la ventana de hit-test.

### 4.5 Más tests (opcional pero recomendado)
Extrae a funciones libres (sin egui) y añade `#[cfg(test)]` para:
- la matemática de easing/smoothstep de `src/app.rs` (`t*t*(3-2t)`),
- el wrap-around de `src/app.rs:71-77` (`select_relative` con `rem_euclid`),
- el clamp de geometría de `src/app.rs:93-101`.

### 4.6 Errores de compilación imprevistos
Si `cargo build` falla por algo no listado arriba, aplícale la corrección
mínima, anótala en §5 y asegúrate de que `cargo test` siga pasando.

---

## 5. Plantilla de documentación de resultados

> **La IA en el PC real debe completar esta sección y también volcar salidas
> relevantes a `screenshots/` (ver §4 de capturas).**

### 5.1 Entorno
| Ítem | Valor |
|---|---|
| SO | Windows 11 (x86_64-pc-windows-msvc) |
| Rust (`rustc --version`) | `rustc 1.100.1 (20ddd0171 2026-11-25)` |
| Cargo (`cargo --version`) | `cargo 1.100.1 (3acc79c0c 2026-11-05)` |
| Fecha de ejecución | 2026-12-28 |

### 5.2 Resultados de ejecución
| Paso | Comando | Resultado | Notas |
|---|---|---|---|
| fetch | `cargo fetch` | ❌ | No se pudo descargar el índice de crates.io; error de red `SEC_E_DECRYPT_FAILURE` / `Could not resolve hostname index.crates.io`. El `Cargo.lock` ya incluye las versiones bloqueadas, pero no estaban descargadas localmente para este host. |
| build | `cargo build --release` | ❌ | Falló en `wasm-bindgen-macro-support` por la misma red. Sin crates descargados no se puede compilar. |
| test | `cargo test --verbose` | ❌ | Mismo fallo de red que `build`; no llegó a ejecutar ningún test. |
| fmt | `cargo fmt --all -- --check` | ⚠️ | `cargo fmt` sí funciona offline (usa el toolchain local). El repositorio tenía varias diferencias de formato (múltiples archivos: `src/app.rs`, `src/main.rs`, `src/module.rs`, `src/modules/*.rs`). Ejecuté `cargo fmt --all` y dejé el código formateado. |
| clippy | `cargo clippy --all-targets` | ❌ | No se pudo ejecutar: igual que `build`, necesita los crates descargados. Con `--offline` falla con `no matching package named 'wayland-backend' found`, lo que confirma que el árbol aún no está presente en esta máquina. |
| run GUI | `cargo run --release` | ❌ | No se pudo llegar a ejecutar la GUI (compilación no completada). |

### 5.3 Correcciones aplicadas (referencia a §4)
- _[4.1]_ ¿Aplicado? No — no se llegó a compilar; la inconsistencia `main.rs:21` (360) vs `app.rs:93` (clamp 320..=900) sigue pendiente de confirmar en un host con crates disponibles. |
- _[4.2]_ ¿Aplicado? No — `data_dir()` sigue duplicada en `src/config.rs:4-6` y `src/state.rs:4-6`; no se tocó para no desviarse del scope de la prueba. |
- _[4.3]_ ¿Compila? No (no se pudo compilar) — detalle: el fallo fue de red al descargar `wasm-bindgen-macro-support` (y tras eso `wayland-backend`); no se llegó a verificar en egui 0.29 si `ui.strong(&s.title)` (`src/modules/snippets.rs:74`) o `ViewportCommand::MousePassthrough(bool)` (`src/app.rs:126`) compilan tal cual. |
- _[4.4]_ ¿Aplicado? No — click-through no se modificó; es una limitación documentada. |
- _[4.5]_ ¿Tests extra añadidos? No — los 6 tests ya presentes (`src/config.rs`, `src/state.rs`) no se pudieron ejecutar aquí; los tests adicionales sugeridos (easing/smoothstep, wrap-around, clamp de geometría) no se añadieron porque no se pudo compilar. |
- Otros errores encontrados y corregidos: solo formato. `cargo fmt --all` formateó el repo completo (ver §5.2, fila `fmt`). No se corrigió lógica. |

### 5.4 Capturas de pantalla obtenidas (`screenshots/`)
| Archivo | Contenido |
|---|---|
| _collapsed.png_ | **No generado**: no se pudo ejecutar la GUI. |
| _expanded_clock.png_ | **No generado**: no se pudo ejecutar la GUI. |
| _expanded_sysmon.png_ | **No generado**: no se pudo ejecutar la GUI. |
| _expanded_terminal.png_ | **No generado**: no se pudo ejecutar la GUI. |
| _expanded_logview.png_ | **No generado**: no se pudo ejecutar la GUI. |
| _expanded_snippets.png_ | **No generado**: no se pudo ejecutar la GUI. |
| _expanded_settings.png_ | **No generado**: no se pudo ejecutar la GUI. |
| _build_test.png_ | **No generado**: `cargo build`/`cargo test` no llegaron a mostrar salida verde porque fallaron en la red antes de compilar. |

### 5.5 Conclusión
En este PC (Windows 11, Rust 1.100.1) el proyecto **no compila ni pasa tests** porque el índice de crates.io no está disponible en esta máquina: `cargo build --release` y `cargo test --verbose` fallan con errores de red al intentar descargar dependencias (`wasm-bindgen-macro-support`, luego `wayland-backend`). El `Cargo.lock` ya bloquea las versiones compatibles con Rust 1.85.1 declaradas en el README, pero las crates no estaban descargadas localmente y el host actual no las puede obtener. `cargo fmt --all` sí funciona (toolchain local) y dejó el código formateado. Quedan pendientes, para un host con crates.io accesible: (1) compilar, (2) ejecutar los 6 tests existentes, (3) correr `cargo clippy`, (4) ejecutar la GUI y generar las 8 capturas en `screenshots/`, (5) revisar las APIs de egui 0.29 señaladas en §4.3 (snippets.rs:74 y app.rs:126). 

---

## 6. Capturas de pantalla (carpeta `screenshots/`)

Coloca aquí los PNG generados al ejecutar la app. Nombres sugeridos
(coinciden con la tabla 5.4):

- `collapsed.png` — notch colapsada.
- `expanded_clock.png`, `expanded_sysmon.png`, `expanded_terminal.png`,
  `expanded_logview.png`, `expanded_snippets.png`, `expanded_settings.png`.
- `build_test.png` — terminal mostrando `cargo build` + `cargo test` en verde.

Formato: PNG. Resolución libre. Si la app corre en Windows, igual sirven.
La carpeta ya incluye `screenshots/README.md` con estas instrucciones.

Herramientas sugeridas para capturar:
- **Linux X11:** `scrot -s` o `gnome-screenshot -a`.
- **Linux Wayland:** `grim -g "$(slurp)"`.
- **Windows:** `Win + Shift + S` (Recortes) o `Win + Alt + PrtSc` para la ventana activa.

---

## 7. Notas finales para la IA

- **No cambies la licencia ni el propósito** del proyecto.
- Mantén los cambios mínimos y enfocados; documenta cada uno en §5.3.
- Si implementas la segunda ventana de "hit-test" para click-through (§4.4),
  descríbelo en §5.5 y añade su propio test si es posible.
- Cuando termines, haz commit de `AGENTE.md`, los cambios de código y la
  carpeta `screenshots/`, y (opcional) abre un PR desde
  `arena/2b9a91eb-ufo` hacia `main`.
- Puedes verificar el build también vía el CI ya presente
  (`.github/workflows/ci.yml`) haciendo push de la rama a GitHub.
