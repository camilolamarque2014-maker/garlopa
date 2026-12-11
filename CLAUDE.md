# Garlopa (nombre provisorio)

App de escritorio gratuita y open source para diseñar muebles de carpintería (madera maciza y placas). Estilo SketchUp, pero pensada para el taller: maderas reales, herrajes, ensambles que se ven en la geometría, simulación (carga, vuelco, movimiento, uniones), despiece y planos.

Usuarios: alumnos y profesores de escuela técnica en Argentina. Muchos profesores vienen de SketchUp y AutoCAD, así que la interfaz les tiene que resultar familiar desde el primer minuto.

## Documentos (leé el que corresponda antes de trabajar)
- `docs/ESPECIFICACION.md`: qué hace la app, en detalle. Es la fuente de verdad funcional.
- `docs/FASES.md`: plan por fases. Trabajá SOLO en la fase que se te pida.
- `docs/MADERAS.md`: catálogo de maderas y tableros (fuente de `data/maderas.json`).
- `docs/DECISIONES.md`: registro de decisiones técnicas (crealo si no existe).
- `docs/PENDIENTES.md`: cosas vistas fuera de la fase actual (crealo si no existe).

## Stack (decidido, no cambiar sin preguntar)
- **Rust estable**, workspace de Cargo.
- **Interfaz:** egui vía eframe, con egui_dock para paneles acoplables.
- **3D:** renderer propio con wgpu, dibujado dentro de un panel de egui. Backends: Vulkan / DX12, con GL como respaldo para placas de video viejas.
- **Física y colisiones:** rapier3d.
- **Geometría de ensambles:** CSG. En Fase 0 evaluá `csgrs` contra bindings de Manifold; elegí uno y documentalo en DECISIONES.md.
- **Exportación:** PDF (printpdf o krilla), DXF (crate `dxf`), STL/OBJ, CSV.
- **Distribución:** instalador `.exe` para Windows, y `.deb` (Ubuntu) y AppImage (cualquier Linux) para Linux, los tres con cargo-packager y publicados en las Releases de GitHub. Sin Flatpak ni Flathub (decidido el 2026-12-11).
- **Por qué no Tauri/Electron:** en Linux, Tauri usa WebKitGTK, donde WebGL falla o anda lento en muchas placas. Electron es pesado para PCs viejas. La app tiene que andar fluida en PCs viejas con Windows 11 y con Ubuntu.

Las APIs de egui, wgpu y rapier cambian entre versiones. Fijá versiones exactas en Cargo.toml y, antes de usar una API, revisá la documentación de ESA versión en docs.rs. No escribas código de memoria basado en otra versión.

## Estructura
```
crates/
  nucleo/      modelo de datos: proyecto, piezas, materiales, uniones, herrajes, unidades, comandos (deshacer/rehacer). Sin dependencias gráficas.
  geometria/   mallas de piezas, CSG de ensambles, aristas para dibujar, picking, snaps.
  simulacion/  flexión, vuelco, resistencia de uniones, cinemática y colisiones.
  exportar/    PDF, DXF, STL, OBJ, CSV y el formato de proyecto .garlopa.
  render/      renderer wgpu: modo técnico y modo realista.
  app/         binario: ventana, paneles, herramientas, atajos, temas.
data/          maderas.json, tableros.json, herrajes.json, ensambles.json, herramientas.json, plantillas/
docs/
```

## Convenciones
- Unidades internas: milímetros (f64). Ángulos: grados en la interfaz, radianes por dentro. Masa en kg, fuerza en N, módulos en MPa.
- Ejes: Z hacia arriba, mano derecha (como SketchUp). Colores: X rojo, Y verde, Z azul.
- Identificadores en inglés. Comentarios, documentación y textos de la interfaz en español. Todos los textos de la interfaz van en un único módulo de cadenas, preparado para traducir más adelante.
- Todo cambio al modelo pasa por un Comando (patrón command), para que deshacer/rehacer funcione siempre.
- `nucleo` y `simulacion` son lógica pura y llevan tests. Cada cálculo de simulación tiene al menos un test con un caso resuelto a mano y comentado.
- Nada de `unwrap()`/`expect()` en caminos de la interfaz. Los errores se muestran al usuario en español claro.
- Los resultados de simulación son orientativos, y la interfaz lo dice claramente.

## Rendimiento (es un requisito, no un deseo)
PC de referencia: 4 GB de RAM, Intel UHD 620 o similar, Windows 11 o Ubuntu 24.04. Objetivo: 60 fps con ~500 piezas en modo técnico.
- El modo realista se puede apagar. El modo técnico tiene que ser liviano.
- El CSG se recalcula solo para la pieza que cambió (caché por pieza).
- La simulación corre en un hilo aparte y nunca bloquea la interfaz.
- Medí antes de optimizar: hay un overlay de FPS y tiempos (F12).

## Cómo trabajar
- El desarrollo se hace en Windows 11 (desde el 2026-12-11; antes era Ubuntu). Ubuntu se compila y prueba con GitHub Actions (runner ubuntu-latest). Toolchain local: rustup, Visual Studio 2022 Build Tools (C++) y CMake.
- Al terminar cada tarea: `cargo fmt`, `cargo clippy -- -D warnings`, `cargo test`, y correr la app.
- Trabajá solo en la fase indicada. Si ves algo de otra fase, anotalo en docs/PENDIENTES.md.
- Las decisiones técnicas importantes van a docs/DECISIONES.md (fecha, qué y por qué).
- Commits chicos y descriptivos, en español.
- Antes de publicar una versión (etiqueta `vX.Y.Z`): subí `version` en `Cargo.toml` y sumá su sección en `CAMBIOS.md`. Esa lista es la que ve el usuario en el cartel de «Hay una versión nueva»: cambios cortos, en español claro, pensando en quien usa la app.
- Si un dato técnico (madera, herraje, fórmula) no está en los docs, no lo inventes: buscalo en una fuente confiable y citala en el JSON (campo `fuente`).
