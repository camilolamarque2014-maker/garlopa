# Registro de decisiones técnicas

Cada entrada: fecha, qué se decidió y por qué. Lo más nuevo va arriba.

---

## 2026-12-04 · Versiones fijadas de las dependencias principales
**Qué:** en `[workspace.dependencies]` del `Cargo.toml` raíz, con `=` (versión exacta):

| Crate | Versión | Motivo |
|---|---|---|
| eframe / egui | 0.38.0 | Última estable (2026-12-01). |
| egui_dock | 0.23.0 | Última estable; es la que pide egui ^0.38. |
| wgpu | 30.0.2 | **No la 31.0.0** (salió el 2026-12-04): egui-wgpu 0.38 depende de wgpu ^30. Si usáramos la 31, el visor y egui tendrían dos versiones de wgpu incompatibles entre sí. Se sube cuando salga un egui que use wgpu 31. |
| rapier3d | 0.36.1 | Última estable. Usa nalgebra 0.35. Comprobado que compila con Rust 1.100.1. |
| glam | 0.34.3 | Matemática de cámara y render (f32 para la GPU, `DVec3` f64 para el modelo en mm). |
| bytemuck | 1.25.2 | Para pasar vértices a los buffers de wgpu. |

**Por qué:** las APIs de egui, wgpu y rapier cambian mucho entre versiones (ejemplo real: en egui 0.38, `run_simple_native` pasó a ser `run_ui_native`, `App::update` pasó a ser `App::ui(&mut Ui)` y `TopBottomPanel` pasó a ser `Panel::top`). Con versiones exactas, todos compilan lo mismo y el código se escribe contra la documentación de esa versión.

Las dependencias que todavía no usa ningún crate (rapier3d, glam, etc.) ya quedan fijadas en el workspace. El lint `unused_workspace_dependencies` de cargo está en `allow` para que no avise por eso.

## 2026-12-04 · Toolchain de Rust fijado
**Qué:** `rust-toolchain.toml` fija Rust **1.100.1** (estable) con clippy y rustfmt. Edición 2024, `resolver = "3"`.
**Por qué:** que esta PC y el CI de GitHub (Ubuntu y Windows) compilen con exactamente el mismo compilador y clippy, así un aviso nuevo de clippy no rompe el CI de un día para el otro. Se actualiza a mano, con un commit propio.

## 2026-12-04 · Reglas de lint del workspace
**Qué:** `unsafe_code = "forbid"`; clippy avisa ante `unwrap_used` y `expect_used` (y como el CI corre con `-D warnings`, fallan).
**Por qué:** CLAUDE.md pide no usar `unwrap()`/`expect()` en caminos de la interfaz, y así lo controla el compilador en vez de la memoria. Si algún test los necesita, se permite localmente con `#[allow]` y un comentario.

## 2026-12-04 · Dependencias optimizadas en modo debug
**Qué:** `[profile.dev.package."*"] opt-level = 2`.
**Por qué:** wgpu, egui y rapier sin optimizar son muy lentos; así el modo debug es usable para probar la cámara y la física, y nuestro código sigue compilando rápido y con información de depuración.

## 2026-12-04 · Backend GL y el driver de NVIDIA
**Qué:** el respaldo GL se fuerza con la variable estándar de wgpu `WGPU_BACKEND=gl` (eframe 0.38 la respeta). Si Vulkan/DX12 no anda, wgpu prueba GL solo.
**Encontrado:** en la PC de desarrollo (Ubuntu 26.04, RTX 2060, driver 595), wgpu en modo GL **no encuentra una superficie compatible con el EGL de NVIDIA**, ni en Wayland ni en X11. Con el EGL de Mesa anda bien (llvmpipe). Para probar GL en esta PC:
```
__EGL_VENDOR_LIBRARY_FILENAMES=/usr/share/glvnd/egl_vendor.d/50_mesa.json WGPU_BACKEND=gl cargo run -p garlopa
```
**Por qué no bloquea:** el respaldo GL es para placas viejas (Intel UHD y similares), que en Linux usan Mesa. Queda anotado en PENDIENTES.md.
