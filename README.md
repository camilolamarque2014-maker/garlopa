# Garlopa

App de escritorio **gratuita y de código abierto** para diseñar muebles de carpintería, de madera maciza y de placas. Se maneja como SketchUp, pero está pensada para el taller: maderas reales, herrajes, ensambles que se ven en la pieza, simulación, despiece y planos.

Está hecha para alumnos y profesores de escuelas técnicas de Argentina. Si venís de SketchUp o de AutoCAD, la vas a reconocer enseguida: botón del medio para girar, caja de medidas abajo a la derecha y atajos de una letra; o, con el perfil Clásico, la línea de comandos con los alias de AutoCAD (`M`, `CO`, `RO`, `@100,0,0`…).

> **Versión de prueba (0.x).** Sirve para usar en clase y encontrar problemas. Los resultados de la simulación son **orientativos**: no reemplazan un cálculo hecho por un profesional.

## Qué hace hoy

- **Interfaz a tu gusto:** tres temas (Oscuro, Claro tipo SketchUp y Oscuro tipo Blender), paneles que se acomodan y se recuerdan, etiquetas (capas) para ocultar grupos de piezas y colores de identificación.
- **Atajos editables:** perfiles Moderno (SketchUp) y Clásico (AutoCAD, con línea de comandos); se cambian, se exportan y se importan.
- **Modelado:** piezas como cajas con material, veta y tapacantos; mover, copiar y rotar con medidas exactas; espejo, alinear y distribuir (por ejemplo, estantes parejos); grupos y componentes (con «hacer única»); ocultar, aislar y bloquear; plano de sección para ver el interior; deshacer y rehacer.
- **Modo realista:** la veta de cada madera, orientada según la pieza, con sol y sombra; se alterna con el modo técnico (liviano) con un botón o la tecla Z.
- **Maderas y tableros reales:** 31 maderas y 8 tipos de tablero, con densidad, resistencia y medidas comerciales, cada dato con su fuente.
- **Uniones y herrajes:** tarugos, tornillos, minifix, tornillo oculto, bisagras de cazoleta, correderas, sistema 32, ranuras, rebajes, caja y espiga, media madera, cola de milano, ingletes y más. Los agujeros y los cortes se ven en la pieza (con Rayos X, por dentro). La app te dice cuáles podés hacer con las herramientas de tu taller.
- **Tiradores, puertas y cajones:** manijas y pomos; con la herramienta Probar se abren las puertas y los cajones con el mouse, y la app avisa si algo choca al abrirse, también contra las paredes.
- **Habitación:** paredes, piso, zócalo, puerta y ventana simples alrededor del mueble, para ver cómo queda y si el anclaje antivuelco tiene una pared detrás.
- **Simulación:** cuánto se flexiona un estante con su carga (con un semáforo y la deformación exagerada en colores), cuánto peso sostiene cada unión contra lo que declara el fabricante, y si el mueble vuelca, con los escenarios del ensayo ASTM F2057-23 y una animación de cómo cae.
- **Despiece y compras:** lista de cortes, placas, herrajes, tapacanto y cola, en CSV o PDF.
- **Planos:** láminas en PDF con vistas en método E (ISO-E), líneas ocultas, cotas y rótulo IRAM; una lámina por pieza con sus mecanizados.
- **Exportar:** DXF (vistas y piezas), STL y OBJ.

El detalle de cada herramienta, con sus atajos, está en el [manual](docs/MANUAL.md).

## Descargar e instalar

Los instaladores están en la página de [**Releases**](https://github.com/camilolamarque2014-maker/garlopa/releases).

**Windows 10 u 11:** bajá el archivo `.exe` y ejecutalo. Se instala para tu usuario, sin pedir permiso de administrador. Como el instalador no está firmado, Windows puede mostrar un aviso: elegí «Más información» → «Ejecutar de todas formas».

**Ubuntu 24.04 (y derivadas):** bajá el `.deb` e instalalo con

```bash
sudo apt install ./garlopa_*.deb
```

o con doble clic, desde el Centro de aplicaciones. Garlopa queda en el menú de aplicaciones, y los archivos `.garlopa` se abren con doble clic.

**Otras distribuciones de Linux:** bajá el `.AppImage`, dale permiso de ejecución (clic derecho → Propiedades → «Permitir ejecutar como programa», o `chmod +x Garlopa*.AppImage`) y abrilo con doble clic. No se instala: es un solo archivo que podés guardar donde quieras. En Ubuntu 24.04 y otras distribuciones recientes hace falta FUSE 2:

```bash
sudo apt install libfuse2t64
```

### Actualizaciones

Al abrir, Garlopa se fija si hay una versión nueva y te muestra qué cambió. En Windows y con el AppImage se actualiza con un clic (primero hay que guardar el proyecto, porque se cierra y vuelve a abrir sola). Con el `.deb`, la baja y te dice cómo instalarla. Sin internet no pasa nada. El aviso se apaga en Editar → Preferencias, y se puede buscar a mano en Ayuda → Buscar actualizaciones. La lista de cambios de cada versión está en [CAMBIOS.md](CAMBIOS.md).

### Qué PC hace falta

Garlopa está pensada para andar en las PCs de las escuelas. La de referencia tiene 4 GB de RAM y video integrado Intel UHD 620 o parecido, con Windows 11 o Ubuntu 24.04. Usa Vulkan o DirectX 12, y OpenGL como respaldo para placas de video viejas. Con F12 ves los cuadros por segundo y los tiempos.

## Compilar desde el código

Hace falta [Rust](https://rustup.rs/). La versión exacta la fija [`rust-toolchain.toml`](rust-toolchain.toml), y `rustup` la baja sola.

En Ubuntu, primero instalá las dependencias del sistema:

```bash
sudo apt install cmake ninja-build clang libxkbcommon-dev libwayland-dev libx11-dev libx11-xcb-dev libxcursor-dev libxrandr-dev libxi-dev libvulkan-dev libgl1-mesa-dev libfontconfig1-dev
```

Después, desde la carpeta del proyecto:

```bash
cargo run --release -p garlopa
```

Los tests y los controles que corren antes de cada cambio:

```bash
cargo fmt && cargo clippy -- -D warnings && cargo test
```

### Armar los instaladores

Se arman con [cargo-packager](https://github.com/crabnebula-dev/cargo-packager):

```bash
cargo install cargo-packager --version "=0.11.8" --locked
```

```bash
cargo packager --release --formats deb -p garlopa
```

El instalador queda en `target/paquetes/`. El `.exe` se arma en Windows con `--formats nsis`. En GitHub, el flujo [Release](.github/workflows/release.yml) arma los dos: corrido a mano (Actions → Release → Run workflow) los deja como artefactos para probar, y al subir una etiqueta `v*` crea la Release con los instaladores.

### Modelos de demostración

Para probar sin dibujar, la app carga un modelo de muestra si arranca con la variable `GARLOPA_DEMO`:

| Comando | Qué carga |
|---|---|
| `GARLOPA_DEMO=modulo cargo run -p garlopa` | Un módulo de cocina con uniones, puertas, cajones y tiradores |
| `GARLOPA_DEMO=comoda cargo run -p garlopa` | Una cómoda alta con cajones, para ver el vuelco |
| `GARLOPA_DEMO=esquina cargo run -p garlopa` | Dos módulos en esquina, cuyas puertas chocan al abrirse |
| `GARLOPA_DEMO=caja cargo run -p garlopa` | Cajas y un marco de macizo con ensambles |
| `GARLOPA_DEMO=500 cargo run -p garlopa` | 500 piezas, para medir el rendimiento |

Se combinan con otras variables, por ejemplo `GARLOPA_RAYOS_X=1` (arranca con Rayos X), `GARLOPA_PROBAR=1` (abre las puertas y los cajones), `GARLOPA_CARGAS=20` (pone cargas en los estantes) y `GARLOPA_SIMULACION=1` (arranca con «Ver simulación») y `GARLOPA_VUELCO=ac GARLOPA_VER_VUELCO=1` (con la cómoda: escenarios de vuelco y la animación).

## Cómo está armado

Es un workspace de Rust:

| Crate | Qué tiene |
|---|---|
| `crates/nucleo` | El modelo: proyecto, piezas, materiales, uniones, herrajes, unidades y comandos (deshacer y rehacer). Sin nada gráfico. |
| `crates/geometria` | Mallas de las piezas, cortes CSG de los ensambles, aristas, picking y snaps. |
| `crates/simulacion` | Flexión, vuelco, cinemática de puertas y cajones, y choques. |
| `crates/exportar` | PDF, DXF, STL, OBJ, CSV y el formato de proyecto `.garlopa`. |
| `crates/render` | El renderer 3D con wgpu. |
| `crates/app` | La ventana, los paneles y las herramientas (egui). |
| `data/` | Maderas, tableros, herrajes, ensambles, herramientas, insumos y datos de simulación, con sus fuentes. |

Las unidades internas son milímetros. El eje Z va hacia arriba, como en SketchUp.

## Documentación

- [Manual de uso](docs/MANUAL.md): herramientas, atajos, paneles y exportaciones.
- [Especificación](docs/ESPECIFICACION.md): qué tiene que hacer la app, en detalle.
- [Fases](docs/FASES.md): el plan de desarrollo.
- [Decisiones técnicas](docs/DECISIONES.md) y [pendientes](docs/PENDIENTES.md).
- [Maderas](docs/MADERAS.md) y las fuentes de los datos: [maderas](docs/FUENTES_MADERAS.md), [herrajes](docs/FUENTES_HERRAJES.md), [insumos](docs/FUENTES_INSUMOS.md), [dibujo](docs/FUENTES_DIBUJO.md) y [simulación](docs/FUENTES_SIMULACION.md).

## Problemas y sugerencias

Si algo no anda o se te ocurre una mejora, abrí un [issue](https://github.com/camilolamarque2014-maker/garlopa/issues). Si es un error, contá qué hiciste, qué esperabas y qué pasó, y si podés, adjuntá el archivo `.garlopa`.

## Licencia

Garlopa es software libre, con licencia [GNU GPL versión 3 o posterior](LICENSE) (GPL-3.0-or-later): la podés usar, copiar, estudiar, modificar y compartir. Si distribuís una versión modificada, tiene que seguir siendo libre, con la misma licencia y con su código.

Las tipografías de `data/fuentes/` tienen sus propias licencias libres, que están en esa misma carpeta: OpenGost Type A (SIL Open Font License) y DejaVu.
