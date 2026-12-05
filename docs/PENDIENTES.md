# Pendientes

Cosas vistas mientras se trabajaba en otra fase. Cada una dice de dónde salió y a qué fase corresponde.

## Interfaz
- **Mensaje de error nativo al arrancar** (visto en Fase 0 → Fase 1). Si la placa de video falla, hoy el mensaje sale por la consola; en Windows, la versión final no tiene consola. Mostrar un cuadro de diálogo (por ejemplo con `rfd`). Además, si el que falló ya era GL, el mensaje no debería sugerir `WGPU_BACKEND=gl`.
- **Reabrir pestañas y guardar la disposición** (Fase 0 → Fase 6). Hoy las pestañas no se pueden cerrar, porque no hay un menú para volver a abrirlas. Agregar Ver → Paneles y guardar la disposición del dock entre sesiones.
- **Íconos en la barra de herramientas** (Fase 0 → Fase 1). Por ahora las vistas usan rótulos cortos (Iso, Su, Fr…) con tooltip.

## Visor y cámara
- **Orbitar alrededor del punto bajo el cursor** (Fase 0 → Fase 1). Como SketchUp. Necesita picking contra las piezas; `Camara::orbitar` ya admite cualquier centro.
- **Doble clic con el botón del medio para centrar la vista en ese punto** (Fase 0 → Fase 1). Como SketchUp; también necesita picking.
- **Líneas más gruesas para ejes y selección** (Fase 0 → Fase 6). wgpu solo dibuja líneas de 1 píxel; en pantallas de alta densidad se ven finas. Haría falta dibujarlas como rectángulos.

## Rendimiento y compatibilidad
- **Medir con ~500 piezas en una PC de referencia real** (Fase 0 → Fase 6). La PC de desarrollo tiene una RTX 2060, así que sus números no representan una Intel UHD 620.
- **GL con el driver de NVIDIA** (Fase 0, sin fase asignada). wgpu en modo GL no encuentra una superficie compatible con el EGL de NVIDIA (ver DECISIONES.md). No afecta a las placas Intel/AMD con Mesa. Revisar cuando se actualice wgpu.

## Distribución
- **Licencia open source** (Fase 8). El campo `license` de los `Cargo.toml` queda sin poner hasta elegirla.
