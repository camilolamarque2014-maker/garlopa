# Registro de decisiones técnicas

Cada entrada: fecha, qué se decidió y por qué. Lo más nuevo va arriba.

---

## 2026-12-05 · Arrastre continuo al orbitar y desplazar
**Qué:** mientras se orbita o se desplaza con el botón del medio, el mouse no se traba en el borde (`app/src/arrastre.rs`).
- **Windows y X11:** cuando el cursor sale del visor, se lo teletransporta al borde contrario (`ViewportCommand::CursorPosition`). El salto se descarta, no cuenta como movimiento.
- **Wayland:** el protocolo no deja mover el cursor por programa (winit solo lo permite con el cursor bloqueado). Se bloquea el cursor (`CursorGrab::Locked`) y se usa el movimiento crudo sin aceleración (`Event::MouseMoved`, que viene del protocolo de movimiento relativo). El cursor queda quieto y el giro no tiene límite, como hace Blender en Wayland. Si el compositor no manda el movimiento crudo, se usa el del cursor.
**Por qué:** lo pidió Camilo, para que la cámara no se trabe al girar.

## 2026-12-05 · Visor 3D: render en textura propia
**Qué:** `render::RendererVisor` dibuja en una textura `Rgba8Unorm` propia, con MSAA x4 (o sin MSAA si la placa no lo soporta) y profundidad `Depth24Plus`. Después la registra en egui-wgpu (`register_native_texture`, con filtro `Nearest` porque coincide píxel a píxel) y la interfaz la pinta como una imagen.
**Por qué:** el 3D no depende del render pass de egui ni de su formato o MSAA. Se puede redibujar solo cuando hace falta, y más adelante permite capturas y miniaturas (`miniatura.png` del formato `.garlopa`). La alternativa, un *paint callback* dentro del pass de egui, obliga a pedirle a eframe un buffer de profundidad y a compartir su configuración.
**Detalles:**
- Los colores se pasan en sRGB tal como están en la paleta y se escriben sin convertir, porque egui trata esa textura como sRGB. Las cuentas de luz en espacio gamma alcanzan para el modo técnico.
- Orden de dibujo: caras (con sesgo de profundidad), ejes, aristas (`LessEqual`: les ganan a los ejes donde coinciden, como en SketchUp) y grilla (con mezcla, sin escribir profundidad, desvanecida con la distancia).
- Redibujo reactivo: el visor solo se dibuja cuando cambia la cámara, el tamaño o el tema. El panel F12 fuerza el redibujo continuo para poder medir.

## 2026-12-05 · Cámara: representación y matemática
**Qué:** `render::Camara` guarda pivote, distancia, acimut y elevación, en `f32`. La base de la cámara se calcula a partir del acimut, así que está bien definida incluso mirando desde arriba. El alto visible en el plano del pivote es el mismo en perspectiva y en ortográfica, y por eso alternar entre ellas conserva la escala.
**glam 0.34:** las funciones `Mat4::look_to_rh`, `perspective_rh` y `orthographic_rh` ya no existen. Se usan `glam::camera::rh::view::look_to_mat4` y `glam::camera::rh::proj::directx::{perspective, orthographic}`; el módulo `directx` es el que da Z de 0 a 1 e Y hacia arriba, que es la convención de wgpu.
**Pendiente:** por ahora se orbita alrededor del pivote. Orbitar alrededor del punto que está bajo el cursor, como SketchUp, necesita picking (Fase 1). `Camara::orbitar` ya acepta cualquier centro y tiene test.

## 2026-12-04 · Tema oscuro elegante por defecto
**Qué:** la app arranca en el tema **Oscuro** (grafito neutro con un único acento miel). El **Claro tipo SketchUp** queda como opción en Ver → Tema. La elección se guarda entre sesiones con la persistencia de eframe (feature `persistence`, que también recuerda el tamaño de la ventana). Cambia la especificación (2.2), que ponía el claro por defecto y dejaba los oscuros para la Fase 6.
**Por qué:** lo pidió Camilo: quiere una interfaz elegante y oscura, pero que se pueda elegir. Se hizo en la Fase 0, antes del visor 3D, porque el visor también toma sus colores de la paleta.
**Cómo se controla:** tests de contraste WCAG en `tema.rs` (texto principal ≥ 7:1, texto tenue ≥ 4,5:1 en todos los temas).

## 2026-12-04 · Captura de pantalla para desarrollo
**Qué:** con `GARLOPA_CAPTURA=/ruta/archivo.ppm`, la app guarda una imagen de su ventana a los pocos cuadros y se cierra. `GARLOPA_TEMA=oscuro|claro_sketchup` fuerza un tema sin tocar la preferencia guardada.
**Por qué:** en Wayland no hay una herramienta de captura que se pueda usar desde la terminal, y hace falta poder revisar la interfaz de forma automática. Usa la captura propia de egui (`request_screenshot`) y escribe PPM para no sumar dependencias.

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
