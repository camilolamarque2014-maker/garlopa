# Registro de decisiones técnicas

Cada entrada: fecha, qué se decidió y por qué. Lo más nuevo va arriba.

---

## 2026-12-05 · Render fotorrealista: con el Blender instalado, no adentro de la app
**Qué:** Camilo propuso usar Cycles (el motor de Blender) para ver la madera realista en PCs potentes. Se hace como opción aparte en la Fase 8 (especificación 7.4.1): Garlopa exporta la escena y le pasa a Blender un script que arma los materiales de madera. Blender, el que tenga instalado el usuario, renderiza en segundo plano con Cycles. El modo realista en tiempo real de la Fase 6 sigue igual: es para trabajar, y Cycles para la imagen final.

**Por qué no Cycles adentro:** Cycles se puede usar como biblioteca (licencia Apache 2.0), pero es C++ con muchas dependencias (OpenImageIO, OpenColorIO, Embree, TBB, y CUDA/OptiX/HIP para la placa de video), y no tiene bindings mantenidos para Rust. Haría el instalador varios cientos de MB más pesado para todos, incluidas las PCs de escuela que nunca lo usarían, y complicaría mucho el CI y los paquetes. Usar el Blender instalado da el mismo resultado, aprovecha su soporte de placas y se mantiene al día solo.

**A revisar en la Fase 8:** que el AppImage encuentre el Blender del sistema (en el PATH) igual que el `.deb`.

## 2026-12-05 · Distribución: `.exe`, `.deb` y Flatpak en Flathub (reemplazada el 2026-12-11: sin Flatpak, con AppImage)
**Qué:** Camilo eligió distribuir un instalador `.exe` para Windows, un `.deb` para Ubuntu y un Flatpak publicado en Flathub. Reemplaza a la AppImage del plan original.
- El `.exe` y el `.deb` salen de cargo-packager.
- El Flatpak se arma con flatpak-builder a partir de dos archivos: el manifiesto (`<id>.yml`) y el metainfo de AppStream (`<id>.metainfo.xml`), que Flathub exige. El manifiesto compila sin red con las fuentes de Cargo que genera flatpak-cargo-generator.
- Todo se compila al final (Fase 8), cuando haya una versión usable.
- **Id de la app:** se elige recién cuando el nombre sea definitivo, porque en Flathub no se puede cambiar. Para un proyecto en GitHub sería del estilo `io.github.<usuario>.<Nombre>`. Con el id se renombran el `.desktop`, el ícono y el metainfo.
- **Logo:** Camilo lo va a diseñar en SVG cuadrado (ver PENDIENTES). De ahí salen los PNG para Linux y Flathub, y el ICO para Windows.

**Por qué:** Flathub llega a casi todas las distribuciones Linux y actualiza solo. El `.deb` sirve para las PCs de escuela con Ubuntu sin Flathub configurado. La app ya usa diálogos por portal xdg (`rfd`), que es lo que pide un Flatpak.

## 2026-12-05 · Ícono provisorio y doble clic en los `.garlopa`
**Qué:** la app y sus archivos usan el mismo ícono, que hoy es provisorio (un cepillo de carpintero sobre madera). Lo genera `empaquetado/icono/generar_icono.py` (Pillow) en PNG de 16 a 512 px y en ICO para Windows. La ventana lo carga con `eframe::icon_data::from_png_bytes`.
- **Linux:** el `.desktop` (`empaquetado/linux/garlopa.desktop`, con el mismo id que la ventana: `garlopa`) declara `MimeType=application/x-garlopa`. El tipo MIME (`garlopa-mime.xml`) reconoce `*.garlopa`, desciende de `application/zip` y usa el ícono `garlopa`. El ícono también se instala como `application-x-garlopa`, por si el explorador busca el nombre estándar.
- **Doble clic:** el sistema abre `garlopa <archivo>`, y la app abre el primer argumento al arrancar, pasando por la recuperación si hace falta.
- **Instaladores:** registrar la extensión es tarea del instalador (`.exe`, `.deb` y Flatpak), en la Fase 8. Para probar ya en Ubuntu, `empaquetado/linux/instalar-local.sh` instala los mismos archivos en `~/.local/share`, sin sudo, y `desinstalar-local.sh` los saca.

**Por qué:** en Windows la asociación vive en el registro y la escribe el instalador. En Linux, los mismos archivos sirven para el paquete y para probar a mano. Que la app se registre sola al arrancar ensuciaría la PC de quien solo la prueba.

## 2026-12-05 · Archivo `.garlopa` (Fase 1)
**Qué:** un ZIP (crate `zip` 9.9.0, solo con `deflate-flate2-zlib-rs`) con `manifiesto.json`, `proyecto.json`, `materiales/NNN_<id>.json` (un archivo por material propio) y `miniatura.png`.
- **Versiones:** `manifiesto.version_formato` (hoy 1). Las migraciones son funciones sobre el JSON crudo (`serde_json::Value`), una por versión, en `exportar::archivo::MIGRACIONES`. Un archivo sin manifiesto es del formato 0 (piezas, grupos y etiquetas en listas); hay un test que abre uno escrito a mano. Un archivo de un formato más nuevo se rechaza con un mensaje que pide actualizar la app.
- **Guardado seguro:** se escribe `<nombre>.guardando` al lado y después se renombra; si algo falla, el archivo anterior queda intacto.
- **Al abrir:** cada parte del ZIP se lee con un tope de 256 MB, por si el archivo está dañado o armado para llenar la memoria.
- **Miniatura:** captura del visor con `ViewportCommand::Screenshot`, pedida un cuadro después de "Guardar" (para que no salga el diálogo), recortada al visor y achicada a 256 px con promedio de bloques (crate `png` 0.18.1). Si la captura no llega en 2 s, se guarda sin miniatura.
- **Diálogos nativos:** `rfd` 0.18.0 con sus features por defecto (portal xdg en Linux, que anda en Wayland y X11; diálogo de Windows en Windows). Se llama la versión sincrónica desde la interfaz: el cuadro queda quieto mientras el diálogo está abierto, que es lo esperable.
- **Cambios sin guardar:** el historial guarda la revisión del último guardado. Abrir o Nuevo reinician el historial (deshacer no cruza de un proyecto a otro).

**Por qué:** un ZIP de JSON se puede abrir y revisar a mano, los materiales propios se pueden sacar o meter de un proyecto sin herramientas, y las migraciones sobre JSON no obligan a mantener los tipos viejos en Rust. Sin zopfli (viene en la feature `deflate`) porque comprime muy lento y no hace falta.

## 2026-12-05 · Guardado automático y recuperación
**Qué:** cada 5 minutos, si hay cambios nuevos, se guarda una copia en la carpeta de datos de la app (`eframe::storage_dir("garlopa")/recuperacion`, en Linux `~/.local/share/garlopa/recuperacion`).
- Cada instancia usa `<pid>.lock` (bloqueado con `File::try_lock` mientras corre), `<pid>.garlopa` (la copia) y `<pid>.txt` (ruta original y nombre).
- Al cerrar bien se borran los tres. Si al arrancar hay un candado que nadie tiene bloqueado, esa instancia se cerró mal: si dejó copia, se ofrece recuperarla.
- Lo recuperado queda marcado con cambios sin guardar y con la ruta original.
- `GARLOPA_AUTOGUARDADO=<segundos>` acorta el intervalo para probar.

**Por qué:** con el candado bloqueado, dos ventanas de Garlopa abiertas a la vez no se confunden, y no hace falta averiguar si un pid sigue vivo (que en Windows y Linux se hace distinto). El bloqueo lo libera el sistema operativo aunque la app muera de golpe.

## 2026-12-05 · Aviso de medida no comercial
**Qué:** `nucleo::comercial` compara la pieza con lo que se consigue.
- **Tableros:** la pieza entra en alguna placa (derecha o girada), y el espesor coincide con alguno de la lista (margen 0,5 mm).
- **Madera maciza:** largo contra el largo comercial mayor, ancho contra la tabla más ancha en bruto y espesor contra la tabla más gruesa ya cepillada (`medidas_comerciales` de `maderas.json`).

El motivo va en amarillo en Propiedades, armado en `cadenas.rs`. Los espesores sugeridos de madera maciza son el máximo cepillado de cada tabla, redondeado hacia abajo.

**Por qué:** es lo que pide la especificación (3.1) y sale solo de los datos con fuente; la regla de qué se puede pedir (unir tablas, por ejemplo) queda para el despiece de la Fase 3.

## 2026-12-05 · Materiales propios (versión básica)
**Qué:** un material propio se crea duplicando uno del catálogo (id `propio_N`) y se le cambian nombre, color, densidad y notas. Vive en `Proyecto::materiales_propios`, así que viaja con el archivo, y se cambia con `Comando::PonerMaterialPropio` (deshacer incluido). No se puede borrar uno que alguna pieza usa. La densidad editada lleva la fuente "Dato del usuario".

**Por qué:** cubre el caso del aula (una melamina de color que no está en el catálogo) sin un editor completo, que queda para más adelante (ver PENDIENTES).

## 2026-12-05 · Modelo de piezas y comandos (Fase 1)
**Qué:** el modelo vive en `nucleo`, en `f64` y mm.
- **`Pieza`:** medidas, material (id del catálogo), veta, tapacantos, nombre, notas, etiqueta, color, y una `Transformacion` (posición `DVec3` + rotación `DQuat`, de `glam` con `serde`).
  - En los ejes propios de la pieza, la caja va de (0, 0, 0) a (largo, ancho, espesor).
  - `Pieza::desde_caja` deja siempre **largo ≥ ancho ≥ espesor**, eligiendo la rotación sin cambiar el lugar que ocupa. Así una pata dibujada como un cuadrado de 45 × 45 en el piso y levantada 720 queda con largo 720 (la veta corre a lo largo, y el despiece de la Fase 3 sale bien).
- **Ids:** `IdPieza(u64)`, de un contador del proyecto que nunca retrocede (ni al deshacer). Son estables al guardar y abrir, y no suman dependencias.
- **Comandos:** `enum Comando` con `CrearPiezas`, `BorrarPiezas`, `ReemplazarPiezas` (sirve para mover, rotar y cambiar cualquier propiedad) y `Lote`.
  - `aplicar` valida todo antes de tocar el proyecto: si falla, no cambia nada.
  - `aplicar` devuelve el comando inverso. El `Historial` guarda los inversos, y al deshacer obtiene el comando para rehacer.
  - La descripción de cada paso ("Pieza nueva", "Borrar") la pone la app desde `cadenas.rs`, porque `nucleo` no tiene textos de interfaz.
  - Hay tests de que cada comando, hecho y deshecho, deja el proyecto exactamente igual.
- **Selección:** no es parte del modelo, así que no entra al historial. Vive en `app::documento`.

**Por qué:** es el patrón command que pide CLAUDE.md, con el mínimo de tipos de comando. Reemplazar la pieza entera es más simple que un comando por propiedad, y para 500 piezas el costo es despreciable.

## 2026-12-05 · Catálogo de materiales: esquema y versión provisoria
**Qué:** `data/maderas.json` y `data/tableros.json` se embeben en el ejecutable (`include_str!`), así la app funciona sin conexión.
- Esquema `version_esquema: 1`. Cada dato numérico es `{valor, min, max, fuente, tipo_fuente, nota}`.
- Un test exige que todo número tenga `fuente`, que estén las 31 maderas y los 8 tableros de MADERAS.md, y que los colores estén bien escritos.

**Provisorio (entrega 1):** los JSON se generaron solo con lo que dice docs/MADERAS.md (nombres, categoría, rango de densidad, textos de uso y medidas de placa). Los colores son aproximados, para el modo técnico. Janka, MOE, MOR y contracciones están vacíos, y todo material está marcado con `datos_incompletos`.
- La investigación con fuentes se hace en una sesión aparte, con este mismo esquema, y se integra en la entrega 3.
- Para multilaminado, MADERAS.md da "3 a 25 mm" sin la lista de espesores, así que la lista quedó vacía en lugar de inventarla.

## 2026-12-05 · Picking, selección y herramientas
**Picking en la CPU, en `f64`** (`geometria::picking`): rayo contra cada caja orientada, con el método de las placas en los ejes de la pieza. Con 500 piezas son 500 pruebas baratas por movimiento del mouse; si hiciera falta, se agrega una grilla o un BVH.

**Selección por rectángulo:** se proyectan las esquinas con la cámara del cuadro.
- **Ventana** (hacia la derecha): las 8 esquinas adentro.
- **Cruce** (hacia la izquierda): toca alguna arista proyectada, o el rectángulo queda entero adentro de una cara proyectada.
- Las piezas que tienen alguna esquina detrás de la cámara no se seleccionan por rectángulo.

**Caja de medidas:** se escribe sin hacer clic en ningún lado, como en SketchUp.
- Para no chocar con los atajos de una letra, solo empieza con un número, un signo, `,` `.` `x` `*` o `/`.
- Coma decimal (Argentina): varios valores van con `;` o `x` (`600;400`, `600 x 400`).
- Unidades: mm (por defecto), cm, m y pulgadas.
- Un valor escrito toma el sentido hacia donde apunta el mouse.
- Con el mouse, las medidas se redondean a 1 mm.

**Atajos:**
- Se desactivan solo si hay un campo de texto con foco (`text_edit_focused`). `egui_wants_keyboard_input` también da verdadero con un botón o el visor enfocados después de un clic.
- `Delete` en egui es la tecla Supr.

**Vista previa:** el renderer tiene una capa "temporal" (`poner_temporal`) para lo que se está dibujando. Se reemplaza solo cuando cambia, así no se rearma la escena del modelo en cada movimiento.

**Medido** (release, RTX 2060, 500 placas de 600 × 400 × 18):
- rearmar la escena entera: 0,8 ms;
- render 3D: 0,4 ms de CPU.

Alcanza con rearmar los buffers cuando cambia el modelo. Falta medir en una Intel UHD (ver PENDIENTES).

**Para desarrollo:** `GARLOPA_DEMO=1` carga una mesa de 5 piezas y `GARLOPA_DEMO=500`, una grilla de 500 placas.

## 2026-12-04 · Datos de maderas y tableros: fuentes y esquema
**Qué:** `data/maderas.json` (31 especies) y `data/tableros.json` (8 tableros), con la bibliografía completa en `docs/FUENTES_MADERAS.md`. Cada número es un «dato» `{valor, min, max, fuente, tipo_fuente, nota}`; si `valor` no es `null`, tiene fuente y tipo. El esquema es el contrato que acordaron las sesiones de la Fase 1 (`version_esquema: 1`).

**Regla de fuentes (decidida por Camilo):** primero primarias; si no hay, una secundaria seria marcada como `secundaria`; si no hay nada confiable, `null` y `datos_incompletos: true`. No se estimó ningún valor.

**Fuentes que se usaron y por qué:**
- **CIRAD Tropix** (primaria) para densidad, MOR, MOE y contracciones de 14 especies. Varias fichas son de género (por ejemplo *Cedrela* spp., *Astronium* spp.); la `nota` lo aclara.
- **Pérez Galaz 1987, INFOR Chile** (primaria) para densidad, MOR y MOE de raulí, lenga, coihue y ciprés de la cordillera.
- **The Wood Database** (secundaria) para la dureza Janka (Tropix no la da) y para las especies sin primaria accesible.
- **Fichas de fabricantes** (Arauco, Sonae Arauco, LP, Betanzos) para los tableros. Varios valores son mínimos de norma; la `nota` lo dice y `min` repite el valor.
- El Wood Handbook y Chudnoff (USDA) habrían sido la primaria natural para muchas especies, pero sus servidores rechazaron la descarga automática (HTTP 403). Está anotado, con lo que falta, en la sección «Lo que no se pudo usar» de `docs/FUENTES_MADERAS.md`.

**Resultado:** 82 datos primarios, 65 secundarios y 39 `null` en maderas; 19 primarios y 5 `null` en tableros. Quedan incompletas: incienso, anchico colorado, guatambú blanco, guayubira, urunday, cedro misionero, raulí, lenga, coihue, ciprés de la cordillera y timbó. En tableros: fenólico, multilaminado (sin MOE ni MOR) y hardboard (sin MOE).

**Campos visuales:** `color_base`, `color_veta` y `escala_veta_mm` son aproximaciones para el shader, elegidas a partir de la descripción del aspecto de cada madera. No son datos medidos y no llevan fuente.

**Ojo al usarlos:**
- La densidad de melamina y enchapado es la del tablero base (aglomerado P2 o MDF), y lo dice la nota.
- El pino de plantación argentino suele ser más liviano y menos rígido que los valores de EE. UU. del JSON (la nota cita la ficha de la DPF).

## 2026-12-05 · Motor de CSG: Manifold (crate `manifold3d` 0.4.2)
**Qué:** los ensambles se calculan con [Manifold](https://github.com/elalish/manifold) (C++, v3.5.5) a través del crate `manifold3d` **0.4.2**, sin la feature `parallel`. Está en `geometria::csg`, junto con `geometria::Malla`, que mide el volumen y revisa si la malla está cerrada.

**Cómo se comparó:** se escribió el mismo programa para los dos motores. El material es una placa de 600 × 400 × 18 mm y los cilindros tienen 48 lados. Para cada caso se midió:
- el volumen, contra el calculado a mano;
- si la malla queda cerrada (cada arista usada por dos triángulos, uno en cada sentido);
- los triángulos que resultan;
- el tiempo (el mejor de 5, en release, en la PC de desarrollo, Core i7-9700; el CSG corre en la CPU).

| Caso | csgrs 0.20.1 | Manifold 0.4.2 |
|---|---|---|
| A: cazoleta Ø35×13 + ranura 6×8, herramientas que sobresalen | 4,6 ms · 222 tri · **abierta** | 0,75 ms · 220 tri · cerrada |
| B: lo mismo con caras coplanares (al ras) | 5,2 ms · **abierta** | 0,67 ms · cerrada |
| C: lateral de placard: 64 agujeros sistema 32 + 4 cazoletas + ranura (69 restas de a una) | 348 ms · 16 302 tri · **abierta** (13 956 aristas mal) | 60 ms · 13 086 tri · cerrada |
| D: lo mismo, uniendo las 69 herramientas y restando una vez | 727 ms · **abierta** | 60 ms · cerrada |
| Volumen | exacto | exacto |
| Crates que suma / compilación desde cero | 151 / 18,6 s | 15 / 29,3 s (incluye clonar y compilar el C++) |

**Por qué Manifold:**
- **La malla sale cerrada siempre**, incluso con caras coplanares. Es lo que necesitan la exportación a STL, el cálculo de volumen y masa, y los próximos cortes. csgrs (árboles BSP) deja vértices en T, y la malla no queda cerrada en ningún caso.
- **Es 6 a 12 veces más rápido.** Con 500 piezas importa, aunque haya caché por pieza.
- **Está mantenido** (el C++ tiene releases frecuentes). La última versión de csgrs es de julio de 2025 y **hoy no se puede instalar**: depende de `core2 0.4`, retirada de crates.io, y hay que parchearla desde git. Además, con `f64`, csgrs arrastra rapier3d 0.24 / parry3d 0.19, versiones viejas que se pelean con nuestro rapier3d 0.36.
- **Licencia** Apache-2.0 (el C++) y MIT o Apache-2.0 (el crate), compatibles con las licencias open source habituales (MIT, Apache, GPLv3; no con GPLv2 sola).

**Costos que se aceptan:**
- Compilarlo necesita git, cmake y un compilador de C++. Están en Ubuntu (`cmake`, `clang`) y en los runners de GitHub (en Windows, MSVC).
- El primer build clona `github.com/elalish/manifold` (unos 30 s). Para compilar sin internet se puede apuntar `MANIFOLD_CSG_LIB_DIR` a una biblioteca ya compilada.
- El ejecutable queda enlazado a la biblioteca estándar de C++ (en Linux, `libstdc++`, que viene en Ubuntu).

**Detalles:**
- Manifold es *perezoso*: las operaciones se calculan cuando se pide la malla, así que los tiempos tienen que medir hasta `a_malla`.
- Unir las herramientas con `batch_boolean` y restar una vez da el mismo resultado que restar de a una.
- `parallel` (TBB) queda apagado por ahora: suma otra biblioteca de C++ para compilar y empaquetar, y lo pesado de la app es tener muchas piezas chicas, no una sola enorme. Queda en PENDIENTES.md.

**Cómo se controla:** tests de volumen y malla cerrada en `geometria` (resueltos a mano, también con caras coplanares). El ejemplo `cargo run --release -p geometria --example prueba_csg` repite la medición del caso C/D, y el CI lo corre en Ubuntu y Windows.

## 2026-12-05 · Integración continua en GitHub Actions
**Qué:** `.github/workflows/ci.yml` corre en `ubuntu-latest` y `windows-latest`, en cada push a `main` y en cada pull request:
- `cargo fmt --check`;
- `cargo clippy --workspace --all-targets -- -D warnings`;
- `cargo test --workspace`;
- el build release de la app;
- la medición de CSG.

Usa `--locked` (el `Cargo.lock` está en el repo) y caché de cargo (`Swatinem/rust-cache`). El compilador lo fija `rust-toolchain.toml`.
**Por qué:** el desarrollo se hace en Ubuntu, y Windows se prueba solo acá (lo dice CLAUDE.md). Es también la prueba de que Manifold compila con MSVC.

## 2026-12-05 · Arrastre continuo al orbitar y desplazar
**Qué:** mientras se orbita o se desplaza con el botón del medio, el mouse no se traba en el borde (`app/src/arrastre.rs`).
- **Windows y X11:** cuando el cursor sale del visor, se lo teletransporta al borde contrario (`ViewportCommand::CursorPosition`). El salto se descarta, no cuenta como movimiento.
- **Wayland:** el protocolo no deja mover el cursor por programa (winit solo lo permite con el cursor bloqueado). Se bloquea el cursor (`CursorGrab::Locked`) y se usa el movimiento crudo sin aceleración (`Event::MouseMoved`, que viene del protocolo de movimiento relativo). El cursor queda quieto y el giro no tiene límite, como hace Blender en Wayland. Si el compositor no manda el movimiento crudo, se usa el del cursor.
**Por qué:** lo pidió Camilo, para que la cámara no se trabe al girar.
**Puntero oculto:** mientras dura el arrastre, el puntero no se ve (`CursorIcon::None`). También lo pidió Camilo: así no distrae, y no se nota cuando da la vuelta al borde.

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

## 2026-12-05 · Grupos y componentes
**Qué:** los grupos son planos (sin anidar) y viven en `Proyecto::grupos`. Cada grupo guarda la lista de sus piezas y un marco (`transformacion`). Las piezas siguen todas en `Proyecto::piezas`, así el render, el picking y el despiece no cambian. Un **componente** es un grupo con `componente: Some(id)`. Todas las instancias de un mismo id comparten definición: la pieza *k* de una instancia corresponde a la pieza *k* de las otras.
- Editar una pieza adentro de un componente abierto se propaga así: se pasa la pieza al marco de su instancia y de ahí al marco de cada una de las otras (`nucleo::grupo::propagar_a_instancias`).
- Crear o borrar adentro de un componente hace lo mismo en todas las instancias, manteniendo el orden.
- Copiar un componente entero crea otra instancia del mismo componente (así salen "4 puertas iguales").

Comandos nuevos: `CrearGrupos`, `BorrarGrupos` y `ReemplazarGrupos`. Se validan así: ids únicos, piezas existentes, ningún grupo vacío y ninguna pieza en dos grupos. `BorrarPiezas` rechaza una pieza que siga en un grupo, así nunca queda un grupo apuntando a una pieza que no existe. Las operaciones de la app arman un `Lote`.
**Por qué:** es lo más simple que cumple 3.4 de la especificación sin un árbol de escena. Anidar grupos queda en PENDIENTES.

## 2026-12-05 · Snaps, inferencias y encastre
**Qué:** `geometria::snaps::buscar` compara todo en la pantalla, con una tolerancia de 10 puntos, así se siente igual con cualquier zoom. El orden de prioridad es:
1. punto final;
2. punto medio;
3. centro de la cara apuntada;
4. inferencia desde el punto de partida (sobre un eje, o paralela a la última arista señalada);
5. en arista;
6. en cara;
7. en el piso.

Un punto cuenta solo si ninguna pieza lo tapa: se tira un rayo paralelo al del mouse que termina en el punto.

Las flechas bloquean a un eje, como SketchUp: → rojo, ← verde, ↑ azul y ↓ libera.

El **encastre magnético** compara las cajas alineadas a los ejes:
- si una cara de lo que se mueve queda a menos de 12 puntos de pantalla de una cara opuesta de otra pieza, y las dos se superponen en los otros dos ejes, se pegan;
- después se alinean los cantos con esa pieza;
- respeta el bloqueo o la inferencia de eje;
- no actúa si el destino es un punto exacto.

**Rendimiento:** 0,44 ms por búsqueda con 500 piezas (release, PC de desarrollo). Sin índice espacial por ahora.

## 2026-12-05 · Corregir lo último escribiendo (Mover y Rotar)
**Qué:** después de mover, rotar o copiar, escribir otra distancia o ángulo, `x4` o `/4` **deshace la operación y la vuelve a hacer** cambiada, en un solo paso del historial. Antes se comprueba que la revisión del historial no cambió (que no hubo otro cambio en el medio); si cambió, se avisa que ya no se puede corregir.
- La vista previa de Mover y Rotar no toca el modelo: la herramienta le pasa a la escena las piezas que no tiene que dibujar y las movidas (`AjustesEscena`).
- La escena se rearma cuando cambia el documento o la herramienta: 0,8 ms con 500 piezas.

## 2026-12-05 · Uniones: el modelo guarda el pedido y los cortes se calculan
**Qué:** `nucleo::union::Union` guarda solo qué piezas une, el tipo y sus medidas (`Parametros`). Dónde va cada agujero no se guarda: `geometria::uniones::calcular` lo saca del contacto actual entre las dos piezas (`geometria::contacto`) y devuelve `Operacion`es (en coordenadas de cada pieza) y `Herraje`s (en el modelo). Si una pieza cambia de medida o se corre a lo largo del contacto, los agujeros se reacomodan solos. Si las piezas se separan, la unión queda «suelta», no corta nada y el panel lo avisa.
- **Desvío del plan:** el plan ponía `operaciones()` en `nucleo`, pero necesita la geometría del contacto. Los tipos quedan en `nucleo` y el cálculo pasa a `geometria`.
- **Comandos:** `CrearUniones`, `BorrarUniones` y `ReemplazarUniones`. `BorrarPiezas` rechaza una pieza con uniones; la app borra antes sus uniones en el mismo `Lote`. Copiar las dos piezas de una unión copia la unión. Una unión entre piezas del mismo componente se repite en todas sus copias (y se edita y se borra en todas).
- **Contacto:** solo cajas con las caras enfrentadas y los bordes paralelos, con 0,5 mm de tolerancia. Tipos: cara contra cara, a tope en T, a tope en L y canto contra canto. Tarugos y tornillos admiten solo a tope.
**Por qué:** guardar posiciones absolutas obligaría a recalcularlas en cada edición, y se desfasarían. Derivarlas mantiene una sola fuente de verdad.

## 2026-12-05 · Corte CSG por pieza, en otro hilo, y aristas de verdad
**Qué:** `geometria::cache::CacheMallas` corta cada pieza (caja menos operaciones) **en sus coordenadas** con Manifold. La clave es medidas + operaciones, así que mover o rotar una pieza no recalcula nada. Un hilo `garlopa-csg` con canales de `std` atiende los pedidos y, si se juntan varios de la misma pieza, calcula solo el último. Mientras tanto el visor muestra la malla anterior (si tiene las mismas medidas) o la caja lisa. Mientras el hilo entrega piezas, la escena se rearma como mucho cada 250 ms.
- Lados de los cilindros: 16 hasta Ø10, 24 hasta Ø20 y 32 en adelante.
- Aristas a dibujar: donde las caras forman más de 25° y los bordes sueltos. Se calculan una vez por malla, en el mismo hilo. Así no se ven las diagonales ni las facetas de los agujeros, solo su borde.
**Medido** (release, PC de desarrollo, 100 módulos = 500 piezas, 600 uniones): corte de 1,5 a 6 ms por pieza, 373 200 triángulos, 180 FPS con la escena quieta. Armar la escena entera: 31 ms (ver PENDIENTES).

## 2026-12-05 · Rayos X y herrajes en el visor
**Qué:** los herrajes van en su propio buffer de triángulos: tarugo como cilindro color madera, tornillo como cono de 90° en la cabeza más un cilindro gris. Los rayos X son un pipeline más: las caras de las piezas se dibujan al final, al 25 %, con mezcla y sin escribir profundidad, después de los herrajes y las aristas, que quedan opacos. Una unión en vista previa (panel Herrajes y ensambles) prende los rayos X sola y resalta sus herrajes con el color de selección.
**Por qué:** es lo más barato que deja ver agujeros y herrajes por dentro sin ordenar triángulos por profundidad.

## 2026-12-05 · Formato de archivo 2
**Qué:** `VERSION_FORMATO` pasa a 2 porque el proyecto suma `uniones`. La migración del 1 al 2 no cambia nada (`uniones` tiene `serde(default)`). El número sube igual para que una versión vieja de la app rechace el archivo con un aviso, en vez de abrirlo y perder las uniones sin decir nada.

## 2026-12-05 · Medidas propuestas de las uniones, desde los datos con fuentes
**Qué:** `nucleo::herrajes::DatosHerrajes` lee `data/herrajes.json`, `data/ensambles.json` y `data/herramientas.json` (incluidos en el binario) y propone las medidas de una unión nueva según el espesor y el material de las dos piezas:
- **Tarugos** (wolfcraft, «ABC für Holzverbindungen», p. 6): el tarugo cuyo rango de espesor de tablero incluye el de la pieza que apoya el canto y, de esos, el más largo (como el ejemplo de la guía: tablero de 18 con tarugo de 40). En la cara entra 2/3 del espesor, redondeado hacia abajo al medio milímetro. La luz para la cola (2 mm) va solo en el agujero del canto. Primero y último a 37 mm, el retiro del sistema 32 (Häfele).
- **Tornillos:** con un tablero, confirmat 7 × 50 con su mecha escalonada (cuerpo 7, piloto 5, avellanado 10). En madera maciza, el fresado más corto cuya rosca entra 7 diámetros (Wood Handbook, cap. 8), con el agujero de paso igual a la caña. Primero y último a no menos que el espesor de la pieza sujeta (Wood Handbook).
- **Lo que no tiene dato no se inventa:** el pre-agujero en mm y el avellanado de los fresados quedan en 0 y el panel explica qué medir. La cantidad inicial (2) es un criterio del proyecto, no un dato: ninguna fuente da una separación máxima para muebles de placa.
- Las semiduras se tratan como duras para elegir el pre-agujero.
- Un test recorre los tres JSON: todo número tiene fuente, o su nota dice que es un criterio del proyecto (las escalas de resistencia y facilidad de 1 a 5).

## 2026-12-05 · Elementos de una unión ubicados a mano
**Qué:** `Union.posiciones: Option<Vec<f64>>`. `None` reparte parejo (cantidad y margen); una lista ubica cada elemento a mano, en mm a lo largo del contacto desde su extremo inicial. Un elemento que queda fuera del contacto (porque una pieza se achicó) no se borra: no corta y el panel avisa cuántos quedaron afuera. El campo es opcional y no se escribe cuando es `None`, así que el formato sigue en 2 (no había archivos con uniones fuera de esta PC).
- **Panel:** "Repartir parejo" o "A mano", con la lista de distancias, sacar y agregar (en el medio del hueco más grande).
- **Visor** (`editor_union`, mientras se edita una unión en el panel): se dibuja la línea del contacto con un punto verde en el extremo inicial. Se arrastra un elemento, con imanes cada 32 mm desde los dos extremos, al retiro del sistema 32 y a los extremos; si no hay imán cerca, va al milímetro. Un clic sobre la línea agrega uno. Un clic sobre un elemento lo elige: Supr lo saca, Esc lo suelta y la caja de Medidas le da la distancia exacta. Tiene prioridad sobre la herramienta activa solo cuando el mouse está sobre un elemento o la línea.
- Lo arrastrado vive en la vista previa del documento hasta que se aplica desde el panel, así deshacer no se llena de pasos intermedios.

## 2026-12-05 · Perfil de taller
**Qué:** `nucleo::taller`: `Taller { perfiles, activo }`, con perfiles con nombre y el conjunto de herramientas de cada uno. `evaluar` toma el requisito del ensamble en `data/herramientas.json` (alternativas: alcanza una entera) y devuelve «Lo podés hacer» o «Necesitás: …» con lo que le falta a la alternativa más cercana (la de menos herramientas faltantes).
- Es una preferencia de la app, no del proyecto: se guarda como JSON en el almacenamiento de eframe (clave `taller`) y vive en `Documento.taller`, que no cambia al abrir otro archivo.
- La primera vez (si esa clave no existe) la app abre la bienvenida: un saludo, el asistente del taller ("Paso 1 de 2") y un tour de 6 pasos. "Ahora no" o "Más tarde" igual crean la clave, así no vuelve a aparecer. Después, el asistente está en Herramientas → Perfil de taller y el tour en Ayuda → Tour de la app. No aparece en las corridas de prueba (`GARLOPA_DEMO`, `GARLOPA_CAPTURA`); `GARLOPA_BIENVENIDA` la fuerza y `GARLOPA_TOUR=n` abre el tour en el paso n.
- El tour oscurece la ventana menos la zona de la que habla (menú, herramientas, visor, paneles, barra de estado), que la app anota en cada cuadro, y pone un globo al lado: debajo, arriba, a la derecha o a la izquierda, lo primero que entre. Una capa encima de todo se come los clics mientras está abierto, y las flechas, Enter y Esc lo manejan.
- El panel ordena las uniones: primero las que se pueden hacer con el perfil activo, después por resistencia y, a igual resistencia, por facilidad (escalas de 1 a 5 de `ensambles.json`). Las que necesitan algo se pueden agregar igual.

## 2026-12-05 · Ranura y rebaje a partir de piezas encastradas
**Qué:** un contacto nuevo, "encastrada": una pieza tiene todo su espesor metido en la otra, y entra por una sola cara sin atravesarla. La pieza con el espesor entero adentro es la entrante (el fondo); la otra, la base (el lateral). Si la canaleta llega a un borde de la base a lo ancho, es un rebaje; si no, una ranura. El largo, el ancho y la profundidad salen de cuánto está metida la pieza, así que para cambiarlos se mueve o se cambia la pieza, como en SketchUp.
- El corte es una `Operacion::Caja` (prisma alineado con la pieza). En el CSG, los lados que llegan a una cara se estiran 1 mm hacia afuera para no dejar caras coplanares.
- `holgura` agranda el ancho (mitad a cada lado). Arranca en 0: ninguna fuente da un número («el juego que el usuario elija»).
- Las dos piezas tienen que tener los ejes paralelos (como los demás contactos, por ahora).

## 2026-12-05 · Minifix, tornillo oculto y soportes del sistema 32
**Minifix** (Häfele): en la pieza que apoya el canto, la excéntrica de Ø 15 en una cara, a la cota B (24 mm) del canto, con la profundidad de la tabla según el espesor (la fila del mayor espesor mínimo que no pasa el de la pieza), y un agujero de Ø 8 en el canto hasta la excéntrica. En la cara de la otra pieza, el perno en Ø 5 × 12. Häfele no le da largo al agujero del canto: llega hasta el centro de la excéntrica (geometría, no dato). Primero y último a 37 mm, como los tarugos.
**Tornillo oculto** (Kreg): el largo, de la fila de la tabla con el espesor más cercano (hasta 3 mm de diferencia). Va a 15° de la cara, sale por el medio del canto y entra 12,7 mm (el mínimo de Kreg) en la otra pieza. Kreg no da la profundidad de la cajera en mm: sale de esa geometría. El diámetro del piloto no tiene fuente, así que no se dibuja y el panel lo avisa. Primero y último a 51 mm.
**Sistema 32:** agujeros de Ø 5 en la cara del lateral, a 37 mm de las puntas, con el centro 2,5 mm debajo de la cara de abajo del estante (el soporte queda tangente). Ninguna fuente da la profundidad del agujero: se usa lo que entra el perno soporte (8 mm), lo mínimo que lo aloja. "Agujeros extra" suma una hilera cada 32 mm arriba y abajo de cada soporte. Solo para contactos en T.
- La excéntrica y la cajera van, por defecto, en la cara de la pieza que mira al centro de la otra (suele ser la de adentro del mueble), con una casilla para la otra cara.
- El demo `GARLOPA_DEMO=modulo` arma piso con tarugos, estante sobre soportes con dos agujeros extra, techo con minifix y fondo en ranuras.

## 2026-12-05 · Bisagras de cazoleta
**Qué** (Blum, «Concealed hinges», 2016):
- **Codo y cota C:** salen de cuánto cubre la puerta el canto del lateral, con la fórmula de Blum para la placa de altura 0: solape = distancia fija del codo + C. Se elige el codo cuyo rango de solape incluye lo que cubre la puerta (si ninguno, el más cercano) y C = solape − distancia fija, dentro de 3 a 7 mm. Una puerta interior tiene solape negativo (la luz con el lateral).
- **Cantidad:** de la tabla «Hinges per door», según el alto de la puerta.
- **Agujeros:** la cazoleta de Ø 35 × 13 en la cara de atrás de la puerta, con el centro a C + 17,5 del canto. La base va en dos agujeros de Ø 5 de la cara de adentro del lateral, a 37 mm del frente y a 32 mm entre sí. Su profundidad no tiene fuente: se usa la del sistema 32 (8 mm), porque esos agujeros son del sistema 32.
- **Posiciones:** se miden a lo alto de la puerta, no del contacto con el lateral. Así una puerta que también tapa el canto del techo lleva las bisagras a 100 mm de sus puntas. Esos 100 mm son un criterio del proyecto: Blum solo pide que las de las puntas queden más separadas que el ancho de la puerta, y eso se valida.
- **Dos casos:** puerta superpuesta (a tope en L: la puerta apoya en el canto del lateral) y puerta interior (con luz: el canto de la puerta frente a la cara del lateral). En la interior, el retiro de 37 mm de la base no está verificado (los datos son de la superpuesta) y el panel lo avisa.
- Los dos agujeros de fijación de la cazoleta no se dibujan: su profundidad no tiene fuente.

## 2026-12-05 · Correderas telescópicas
**Qué** (Accuride 3832): la corredera más larga de la lista comercial (de 250 a 700 cada 50) que entra en el costado del cajón con sus 3,2 mm de retroceso. Los tornillos van en agujeros del sistema 32 del lateral (Ø 5, a 37 mm del frente y cada 32), mientras caigan dentro de la corredera; Accuride los admite de 4,4 a 6,4 mm.
- **Contacto con luz:** el costado y el lateral son caras paralelas enfrentadas, separadas por la luz (12,7 a 13,5 mm). Se detecta cualquier luz de hasta 30 mm (criterio del proyecto) y la validación avisa si no es la de la corredera. La base es la cara más grande (el lateral).
- **Frente:** el frente del mueble mira a −Y, lo que muestra la vista Frontal. Si el cajón corre en X, el frente es la punta del costado más cerca del borde del lateral.
- **Altura:** al medio del costado. Es un criterio del proyecto: Accuride no da la altura.
- Los agujeros del costado del cajón no se dibujan: la hoja técnica no da su posición, y el panel lo dice.

## 2026-12-05 · Caja y espiga, media madera y las lecturas de un contacto
**Qué:** las dos se modelan superponiendo las piezas, como el rebaje. El largo del travesaño incluye la espiga, y las dos tablas de una media madera quedan al mismo nivel. Los cortes salen del volumen superpuesto.
- **Caja y espiga:** la espiga es la parte metida, adelgazada a 1/3 del espesor (redondeado al medio mm) y centrada. Se cortan las dos mejillas hasta la punta, y en la otra pieza la caja, 1,6 mm más honda en la ciega (el mínimo de la holgura del fondo). La ciega toma un encastre; la pasante, una pieza que atraviesa la otra de lado a lado (contacto «pasante»).
- **Media madera:** contacto «cruzadas». Las dos tienen el espesor en el mismo eje y entero en el cruce, y cada una atraviesa a la otra a lo ancho. Es en cruz si las dos siguen de largo, en T si sigue una (que queda como base) y en esquina si ninguna. A la base se le saca la mitad de arriba del cruce y a la otra la de abajo (o al revés, con «invertir»).
- **Lecturas:** una espiga pasante del mismo espesor que el montante es exactamente la misma geometría que una media madera en T. Por eso `contactos()` devuelve todas las lecturas posibles, en orden (cruzadas, encastre, apoyadas, con luz), y cada unión usa la primera que admite. El panel muestra la primera y ofrece todas las uniones que sirven para alguna.
- **Caras de piezas de sección cuadrada:** en una pata de 45 × 45, las cuatro caras largas cuentan como grandes. Si no, un faldón contra la pata daba «canto contra canto» y no se ofrecían tarugos.

## 2026-12-05 · Validaciones en vivo
**Qué:** `geometria::validaciones` revisa cada unión con las piezas como están y da una lista de avisos. Cada aviso tiene una explicación de una línea y, si se arregla cambiando las medidas de la unión, las medidas que lo arreglan. «Arreglar» las aplica con el comando de editar la unión, así que se puede deshacer.
- **Reglas, todas de los datos con fuente:**
  - tarugo: hasta 2/3 del espesor en la cara, o atraviesa; diámetro hasta 0,6 del espesor del canto; que entre en la pieza;
  - tornillo: que pase de la pieza que sujeta, con 7 diámetros de rosca (salvo el confirmat), a un espesor de las puntas y a medio espesor del canto; sin pre-agujero en el canto de MDF o aglomerado; común en el canto de melamina (el arreglo es el confirmat);
  - minifix: placa de al menos 12 mm;
  - espiga: hasta 1/3 del espesor; caja que llega a la punta (la distancia mínima no tiene dato, así que solo se avisa si queda abierta);
  - rebaje: de 1/3 a 2/3 del espesor;
  - bisagras: cota C de 3 a 7, la cantidad de la tabla, las de las puntas más separadas que el ancho de la puerta, y que la cazoleta no se cruce con otra perforación de la puerta (los agujeros como cápsulas);
  - corredera: luz de 12,7 a 13,5 y que entre en el costado;
  - unión suelta o que ya no sirve para cómo se tocan las piezas.
- **Veta cruzada:** en tarugos, caja y espiga y media madera entre maderas macizas con las vetas cruzadas, avisa si la unión mide más de 150 mm a lo largo de la veta de alguna. Los 150 mm son un criterio del proyecto (no encontramos una fuente con un número) y el aviso lo dice.
- **Dónde se ve:**
  - en el panel, debajo de las uniones de las piezas elegidas;
  - en la vista previa, mientras se cambian las medidas;
  - con una pieza elegida, los avisos de sus uniones; sin nada elegido, todos los del proyecto, con «Ver» para elegir las piezas;
  - en la barra de estado, «⚠ n avisos», que lleva al primero.
- **Cuándo:** se recalculan solo cuando cambia el modelo (no la selección). Con 100 módulos (1400 uniones) tardan 4,9 ms en release en la PC de desarrollo.

## 2026-12-05 · Tabla de colores en la GPU
**Qué:** las caras y aristas de las piezas no llevan su color en los vértices: llevan el número de su pieza, y el sombreador de vértices lee el color de una tabla. La tabla es una textura `Rgba8Unorm` de 1024 texeles de ancho, con dos por pieza (cara y arista), que crece de a filas. El número 0 es «sin pieza»: herrajes, ejes, grilla y vistas previas usan el color de sus vértices.
- **Por qué una textura:** un buffer de almacenamiento no está garantizado en el respaldo GL, y un buffer uniforme tiene un límite de tamaño (16 KiB en las placas más viejas, unas 1000 piezas). Leer una textura con `textureLoad` en el sombreador de vértices funciona en GL ES 3.0 (sale como `texelFetch`), y 1024 de ancho entra en cualquier placa (el mínimo garantizado es 2048).
- **Tres partes, cada una con su momento:**
  - la geometría del modelo se rearma solo si cambia el modelo (`Documento::modelo`, que no cambia con la selección), qué piezas se están moviendo o qué unión está en vista previa;
  - los colores se rearman con cada cambio de selección, de lo resaltado, del grupo abierto, del tema o de los rayos X (la opacidad de los rayos X va en la tabla);
  - lo que se mueve con el mouse (las piezas que se arrastran o copian y los herrajes de la unión en vista previa) va en una capa aparte, con sus colores en los vértices: son pocas cosas.
- **Medido:** con 45 módulos (495 piezas agujereadas), elegir o resaltar una pieza pasó de rearmar y subir toda la escena (27 ms en release) a 0,03 ms. El F12 muestra los dos tiempos por separado.

## 2026-12-05 · El resto de los ensambles tradicionales (entrega 4 de la Fase 2)
**Qué:** trece uniones más: a tope encolado, ranura para estante, ranura y lengüeta, lengüeta suelta, galletas, horquilla, dedos, cola de milano pasante, ciega y deslizante, inglete simple, con lengüeta y con estaquillas. Como las anteriores, las piezas se dibujan superpuestas y los cortes salen del volumen superpuesto.
- **Contacto «esquina de caja»:** dos tablas que se cruzan en la punta, superpuestas en todo el espesor de cada una y al ras por fuera (la esquina de una caja o de un cajón). Se lee cuando una pieza atraviesa a la otra al borde, en todo su alto, y sobresale de un solo lado. Es el contacto de los dedos, las colas de milano, los ingletes y las estaquillas. Los ingletes también sirven para dos listones cruzados en esquina (un marco).
- **Corte `Prisma` y herraje `Taco`:** un prisma de cuatro puntos (un triángulo repite uno) corrido en una dirección, con Manifold `hull_pts`. Sirve para las colas (trapecios), los ingletes (medio bloque), las ranuras inclinadas de la cola deslizante y las ranuras de lengüetas, galletas y estaquillas. El `Taco` es la pieza de madera que va en esas ranuras (lengüeta, galleta, estaquilla); se dibuja en el color del tarugo. Los cortes sobresalen 1 mm solo de las caras que quedan fuera de la pieza, para no dejar láminas sin cortar.
- **De los datos con fuente:** pendiente de las colas 1:8 (Fairham, que no admite más que 1:6) y solape de 6,35 mm en la ciega; espiga de la horquilla 1/3; dedos de medio espesor; lengüeta de 1/3 (Popular Woodworking, Rodriguez); ancho de la lengüeta suelta 22,2 mm (Fairham); galletas Lamello 0, 10 y 20 con su espesor mínimo, a 51 mm de las puntas y a no más de 254 mm entre sí (DeWalt); canaleta del estante hasta la mitad del espesor; deslizante de 1/3 a 1/2; estaquillas de 3,2 mm y el corte hasta 3,2 mm de la esquina de adentro (Woodsmith, Woodcraft).
- **Criterios del proyecto (sin dato):**
  - una cola cada tres espesores de la tabla de las colas, y pines de medio espesor en su lado angosto;
  - en la deslizante, la boca se elige para que en el fondo la cola tenga todo el espesor del estante;
  - dos estaquillas, a un espesor de cada punta;
  - la lengüeta suelta no entra en la cara de la base más de 2/3 de su espesor (la regla de los tarugos), y la validación avisa con esa misma regla;
  - los dedos se achican un poco para que entren enteros en el cruce.
- **Cómo se cortan:**
  - en la cola ciega, a la tabla de las colas se le saca la punta en el largo del solape (queda más corta) y las colas no llegan a la cara de afuera de la otra;
  - la ranura de la galleta se dibuja como una caja: la de verdad es un arco (la fresa de la galletera);
  - «a tope con tornillo» es la unión de tornillos que ya existía.
- **Validaciones nuevas:** galleta más grande que el canto (con el arreglo a la que entra), pendiente de la cola fuera de 1:8 a 1:6, colas que no entran en el cruce, canaleta de estante o de cola deslizante más honda que lo recomendado, lengüeta suelta muy honda y encolado por la testa de una madera maciza. El aviso de veta cruzada también cubre ranura y lengüeta, horquilla, dedos y colas de milano.
- **Elegir con el mouse lo que se ve:** antes una pieza se elegía con su caja entera. En una esquina superpuesta las dos cajas empiezan en el mismo plano y empataban, así que podía quedar elegida la que no se veía. Ahora las piezas con cortes se prueban con su malla cortada (la misma que se dibuja): gana la que se ve, y por un agujero o una parte cortada el rayo sigue de largo. Las cajas se prueban primero, de la más cercana a la más lejana, y se deja de buscar cuando la caja que sigue está más lejos que lo ya tocado. Los snaps siguen usando las cajas. **Medido** (release, PC de desarrollo, 45 módulos = 495 piezas, 270 con cortes y 234 540 triángulos, 2400 rayos desde la vista iso): 0,016 ms por rayo en promedio y 0,037 ms el peor, contra 0,012 ms solo con las cajas.

## 2026-12-05 · Despiece y lista de compras (entrega 1 de la Fase 3)
**Qué:** `nucleo::despiece` arma la lista de corte y `nucleo::compras` la lista de materiales, las dos como lógica pura con tests resueltos a mano. Los mecanizados de cada pieza los junta `geometria::mecanizados` (cada unión que está bien, calculada una vez) y llegan como un `Mecanizados`. La app arma con eso un `exportar::informe::Informe` (títulos, columnas y filas ya con los textos de `cadenas.rs` y la coma decimal) que se muestra en la pestaña Despiece y se escribe en CSV o PDF.
- **Piezas iguales:** mismo material, medidas y veta, y los mismos mecanizados y tapacantos después de dar vuelta la pieza (los tres giros de media vuelta de una caja sobre sí misma). Si para que coincidan hay que reflejarla (las otras cuatro simetrías de la caja), van en la misma fila marcadas «en espejo»: el lateral izquierdo y el derecho de un módulo se cortan igual y se perforan al revés.
- **Medida de corte:** en placas, la terminada menos el espesor del tapacanto de cada canto (se puede apagar); en macizo, en bruto: sobremedida a lo largo y a lo ancho, y el espesor de la tabla comercial más fina que, cepillada, todavía da la medida. Una pieza más ancha que la tabla comercial más ancha se arma con tablas encoladas a lo ancho: las justas para que cada una (su parte más la sobremedida) entre en esa tabla (la regla que había quedado para esta fase).
- **Resumen de mecanizados:** los agujeros, por diámetro y profundidad (o «pasantes»); los cortes rectos, según cuántos ejes recorren enteros y a cuántas caras se abren: ranura (de punta a punta, abierta a una cara), rebaje (abierta a dos caras, en un canto) o caja (no llega de punta a punta; la profundidad es la que entra desde la cara grande); los cortes inclinados (colas, ingletes) se cuentan.
- **Compras (estimación, la interfaz lo dice):**
  - madera maciza: pies tablares de las piezas en bruto (1 pie × 1 pie × 1 pulgada, `docs/MADERAS.md`) y tablas sugeridas: cada pieza en la sección comercial más angosta que la contiene (tablas o listones de ese espesor), y los largos repartidos de mayor a menor probando cada largo comercial como tabla «de compra» y achicando cada tabla al largo más corto que alcanza; gana el reparto que compra menos metros. No se aprovecha el ancho sobrante;
  - placas: por tablero y espesor, en franjas a lo largo de la placa (como en una escuadradora), respetando la veta;
  - herrajes contados por tipo y medida, con la unión de la que salen (un perno es de minifix o un soporte de estante);
  - tapacanto en metros con el sobrante por canto; cola por la superficie de contacto de las uniones encoladas (`compras::lleva_cola`, criterio del proyecto: los herrajes desarmables, los tornillos solos y el fondo en su ranura van sin cola).
- **Datos:** `data/insumos.json` (consumo de cola, tapacantos, sobremedidas, hoja de sierra), con fuente en cada número y un test que lo exige (bibliografía en `docs/FUENTES_INSUMOS.md`). Si falta un valor, se usa 0, la interfaz dice qué falta y el usuario puede poner el suyo en las opciones (que se guardan con el proyecto, formato 3, con `Comando::CambiarOpcionesDespiece`).
- **PDF con `krilla` 0.8.2** (MIT o Apache-2.0, del equipo de Typst), sin la parte de imágenes. Incrusta la fuente recortada y arma el texto con rustybuzz (que también usamos, en la misma versión, para medir el ancho de cada texto y partir las celdas en renglones). `printpdf` 0.13 trae por defecto un motor de HTML que no hace falta. El informe se acomoda primero en páginas (con el encabezado de la tabla repetido) y después se dibuja, así el pie sabe cuántas hay.
- **Fuente del informe:** DejaVu Sans Condensed (licencia Bitstream Vera, permisiva, en `data/fuentes/`): angosta para que entren las tablas, y con negrita. Para los planos, la sesión de datos eligió OpenGost Type A (OFL 1.1), parecida a la letra normalizada IRAM 4503 (`docs/FUENTES_DIBUJO.md`); solo tiene regular, por eso no reemplaza a DejaVu en el informe.
- **CSV:** separador `;`, coma decimal, UTF-8 con BOM y CRLF, para que Excel y LibreOffice lo abran bien en una PC en castellano.
- **Fecha local:** con `jiff` 1.1.0 (ya venía con `env_logger`), con la zona horaria de la PC.

## 2026-12-06 · Cinta métrica, guías y cotas (entrega 2 de la Fase 3)
**Qué:** `nucleo::cota` con `Cota` (dos `Ancla` y un desplazamiento) y `Guia` (punto y dirección), guardadas en el proyecto y cambiadas solo con `CrearCotas`, `BorrarCotas`, `CrearGuias` y `BorrarGuias`. Herramientas Cinta métrica (T) y Acotar (D).
- **Anclas:** cada punta de una cota es un punto libre o un punto de una pieza en los ejes de la pieza; así la cota sigue a la pieza cuando se mueve o se rota. El desplazamiento queda en coordenadas del modelo (no gira con la pieza): alcanza para las cotas generales de un mueble.
- **Borrar una pieza con cotas:** el comando `BorrarPiezas` lo rechaza, como con las uniones; la app arma un lote que borra antes las cotas ancladas, y deshacer devuelve todo junto.
- **Cotas y guías comparten el contador de ids** (`siguiente_id_anotacion`): un solo número identifica a cualquiera de las dos.
- **Formato 4** con migración vacía: el formato 3 ya se publicó con la entrega 1, y una app vieja tiene que avisar en vez de abrir el archivo y perder las cotas.
- **Cinta:** si el primer clic cae en una arista (o en su punto medio, o en una guía) deja una guía paralela por el segundo clic o a la distancia escrita, del lado del mouse; desde un punto, solo mide. Ctrl alterna dejar guía o solo medir. Escribir otra distancia después corrige la última guía (deshace y la vuelve a dejar), como en Mover.
- **Acotar:** la línea de cota se corre en el plano que contiene el segmento y un eje del modelo y más mira a la cámara; un snap de punto (una esquina) la alinea con él.
- **Snaps nuevos:** «En guía» (con el rango de «En arista») y «Cruce» de una guía con una arista o con otra guía (con el rango del punto medio).
- **Dibujo:** cotas y guías se dibujan con el pintor de egui encima del visor (el texto siempre mira a la pantalla y no cuesta nada en la GPU). Las guías se recortan contra el plano cercano y el visor en f64: en f32, con puntos a un millón de mm, el recorte daba NaN.
- **Elegir y borrar:** Seleccionar elige una cota o una guía (ganan sobre las piezas a menos de 6 puntos); Supr la borra; Editar → Borrar guías las saca todas. La anotación elegida no entra al historial, como la selección.

## 2026-12-06 · Planos del conjunto en PDF (entrega 3 de la Fase 3)
**Qué:** `geometria::vistas` dibuja una vista (frente, planta, laterales, posterior, inferior o isométrica) con líneas visibles, ocultas y ejes; `exportar::planos` arma la lámina (`exportar::lamina`, un dibujo 2D en mm de papel) y la escribe en PDF con krilla; la app la muestra en el diálogo Archivo → Exportar planos.
- **Líneas ocultas:** las aristas de cada vista son las aristas vivas de la malla cortada (más de 25° entre caras), las siluetas de esa vista (una cara de frente al lado de una de espaldas: así un agujero visto de costado da sus dos líneas ocultas) y los bordes sueltos. Cada arista se parte donde cruza a otra en el plano (con una grilla para no probar todas contra todas) y el medio de cada tramo se prueba con un rayo hacia el observador (Möller-Trumbore). El borde de un triángulo cuenta como choque (con 0,01 mm de tolerancia): si no, una arista cuyo medio cae justo en la diagonal de una cara salía visible. Después se juntan los tramos seguidos con la misma visibilidad, se sacan los repetidos y las ocultas que quedan debajo de una visible.
- **Ejes:** salen de las operaciones de agujero (exactas, no de la malla): una cruz si el agujero se ve de punta, una línea si se ve de costado. La isométrica va sin ocultas.
- **Ejes de las vistas:** con Z arriba, como SketchUp: el frente mira hacia +Y, la planta desde arriba y la lateral izquierda hacia +X.
- **Ubicación (método E, IRAM 4501):** frente arriba a la izquierda, planta debajo, lateral izquierda a la derecha del frente; la isométrica en el lugar libre a la derecha de la planta, a la escala que entre. El conjunto va centrado en el lugar que deja el rótulo.
- **Escala:** la normalizada más grande con la que entran las tres vistas (IRAM 4505, de `dibujo.json`), o la elegida a mano; si la elegida no alcanza, se dibuja igual y el diálogo lo avisa. El aire para las cotas es criterio del proyecto: a la izquierda y entre el frente y la planta, la distancia de la segunda línea de cota más el texto (28 mm con los datos); entre el frente y la lateral, la mitad; 5 mm en los bordes.
- **Cotas:** las generales (ancho y alto en el frente, profundidad en la lateral) en la segunda línea; las del usuario en la primera vista donde la cota y su desplazamiento quedan paralelos al plano del papel. El largo de la flecha (3 mm) es criterio del proyecto: la fuente solo da la proporción 1:4; el ángulo (15°) sale de los datos.
- **Letra:** OpenGost Type A (OFL), incrustada; el texto se mide con rustybuzz y el tamaño se elige para que las mayúsculas midan lo que pide IRAM 4503. En el rótulo, si un valor no entra en su casilla se achica hasta que entre; la fecha va corta (dd/mm/aa) porque la casilla mide 10 mm.
- **Rótulo:** las casillas y sus medidas salen de `dibujo.json` (IRAM 4508). Título, escuela, curso, alumno, profesor, fecha y tolerancia se guardan con el proyecto (`Planos`, formato 5, migración vacía, `Comando::CambiarPlanos`); vacíos, el título es el nombre del proyecto y la fecha la de hoy. La escuela y el profesor se recuerdan en las preferencias para el próximo proyecto. El material son los nombres de los materiales de las piezas visibles.
- **Si faltan datos:** espesor de línea 0,25 mm continua; formato sin medidas: error en español.
- **Hilos:** la lámina se arma en un hilo aparte (se vuelve a armar cuando cambia el modelo o una opción, uno a la vez) y el PDF se escribe en otro. La vista previa es la misma lámina dibujada con el pintor de egui (formas guardadas mientras no cambie).
- **Medido** (release, PC de desarrollo, 50 módulos = 550 piezas): 4,7 s en armar la lámina (1,0 s las mallas cortadas, el resto las tres vistas con ocultas), 70 473 trazos; la interfaz sigue andando mientras tanto y la vista previa queda a 71 cuadros por segundo.

## 2026-12-06 · Lámina por pieza, DXF, STL y OBJ (entrega 4 de la Fase 3)
**Qué:** `geometria::caras` reparte los mecanizados de una pieza por cara; `exportar::lamina_pieza` arma una lámina por fila del despiece; `exportar::dxf` escribe las vistas y las piezas en DXF; `exportar::mallas` escribe STL y OBJ. En la app: la opción «Una lámina por pieza» y el botón «Exportar DXF…» del diálogo de planos, y Archivo → Exportar → Piezas en DXF, Modelo en STL y Modelo en OBJ (en un hilo aparte).
- **Caras:** cara A (arriba), cara B (abajo, vista desde abajo) y los cantos con el nombre de su tapacanto (L1, L2, A1, A2). Se despliegan en método E alrededor de la cara A, así que el borde de cada canto que queda contra la A es el de atrás. Un agujero va en la cara por la que entra la mecha; una caja o un corte inclinado, en la cara desde la que entra menos (una ranura de punta a punta se lee desde la cara, no desde los cantos).
- **La cara con más trabajo es la A:** si la cara B tiene más mecanizados que la A, la pieza se dibuja dada vuelta (media vuelta alrededor de su eje Y; los cantos A1 y A2 se cambian). En el módulo, los laterales y el techo tienen todo en la cara de adentro, que en el modelo es la de abajo. La lámina y el DXF de la pieza usan la misma regla.
- **Acotación de los mecanizados:** por coordenadas (IRAM 4513) desde la esquina de abajo a la izquierda de cada cara, más una tabla con los mecanizados iguales juntos (cara, Ø × profundidad, cantidad) y notas (cantidad, en espejo, tapacanto, veta). Con decenas de agujeros, acotar en cadena no entra; por coordenadas sí, y es como se lee en una perforadora. Las cifras que se pisan se corren y la guía hace un quiebre.
- **Escala de la lámina de pieza:** siempre la normalizada más grande que entra (la escala elegida a mano es solo para la lámina del conjunto). El tapacanto se marca con una línea gruesa por dentro del canto en la cara A, y la veta con una flecha doble.
- **DXF de las vistas:** la lámina entera agrandada por la escala (a 1:10, por 10): las piezas quedan a tamaño real, como se dibuja en un CAD, y el marco y el rótulo a la misma escala. La escala general de tipos de línea ($LTSCALE) es la misma, así que impreso a la escala del plano se ve como el PDF. Capas VISIBLE, OCULTA, EJES, COTAS, MARCO y TEXTOS, con su tipo de línea y su espesor.
- **DXF de las piezas:** uno por fila del despiece, en la carpeta que se elija («01 Lateral izquierdo, Lateral derecho.dxf»), con la cara A y las caras con mecanizados a tamaño real, el contorno en la capa CONTORNO y cada mecanizado en una capa que dice cara, tipo y profundidad (`CARA_A_AGUJERO_D8_P12`, `CANTO_A1_AGUJERO_D8_P30`, `CARA_A_RANURA_P8`, `..._PASANTE`). Los decimales van con coma (`D3,5`).
- **STL binario y OBJ con MTL** escritos a mano (son formatos simples). Van las piezas visibles con sus cortes y los herrajes de las uniones con todas sus piezas a la vista, igual que en el visor.
  - **STL en milímetros y con Z hacia arriba**, como lo esperan los programas para imprimir en 3D. Blender lo toma en metros: se importa con escala 0,001.
  - **OBJ en metros y con Y hacia arriba** (el punto (x, y, z) en mm pasa a (x, z, −y) / 1000), como lo leen Blender y la mayoría de los programas de 3D. En milímetros, Blender lo mostraba mil veces más grande. Un objeto por pieza y por herraje (con el nombre de la lista de compras) y un material por cada par (material, color).
  - **Las formas de los herrajes** pasaron de la app a `geometria::herrajes` (en f64): el visor y la exportación usan las mismas.
  - **Los agujeros** son de 16, 24 o 32 lados, como en el visor. Una cara plana con agujeros se reparte en triángulos largos que van de cada agujero a las esquinas: es lo mínimo que se puede (unos 70 triángulos por agujero; el módulo entero tiene unos 6000).
- **Rótulo con valores largos:** si un valor no entra en su casilla, primero se parte en renglones (por palabras) y recién después se achica la letra; las alturas posibles van de 7 a 1,8 mm. La vista previa usa la misma letra del PDF (OpenGost) y corrige el ancho con el que mide rustybuzz, así lo que se ve es lo que sale.
- **`Planos.por_pieza`** se suma con `serde(default)` sin subir el formato: una app anterior lo ignora y no se pierde nada del modelo, solo esa opción.

## 2026-12-06 · Cargas y flexión (entrega 1 de la Fase 4)
**Qué:** `nucleo::carga` (`Carga` repartida o puntual, `Anclaje`), con los comandos `CrearCargas`, `BorrarCargas`, `ReemplazarCargas`, `CrearAnclajes` y `BorrarAnclajes`; `simulacion::viga` (elementos finitos 1D) y `simulacion::flexion`; la herramienta Cargas (K) y el panel Simulación.
- **Viga por elementos finitos** (Euler-Bernoulli, elementos de Hermite de dos nodos): un solo método para apoyos simples, empotramientos, voladizos, apoyos intermedios y cargas repartidas o puntuales. Con esas cargas, la flecha en los nodos es exacta; los tests la comparan con las fórmulas de manual (5qL⁴/384EI, PL³/48EI, PL³/3EI, dos tramos, empotrada). El momento sale por equilibrio de lo que queda a la izquierda de cada nodo. 40 elementos más los nodos de apoyos y cargas.
- **Apoyos:** una pieza unida a la cargada (menos bisagras y correderas) que baja más que el medio de su espesor la sostiene. Se proyecta en los ejes de la cargada: si cruza al menos la mitad del ancho, es un apoyo en el centro de lo que ocupa a lo largo. Si corre a lo largo de la luz (un fondo), no cuenta, del lado seguro. Se prueba la luz a lo largo y a lo ancho; si las dos sirven, gana la que más flecha da.
- **Todo apoyo es simple.** La ranura encolada es semiempotrada (especificación 6.1), pero sin un grado de empotramiento con fuente se calcula como simple (conservador) y el resultado lo avisa. Si la sesión de datos encuentra el dato, se suma.
- **Veta:** la madera maciza se calcula con el MOE y el MOR del catálogo, que son a lo largo de la veta; si la luz va contra la veta, no hay dato y no se calcula. Los tableros sin veta usan su ficha en cualquier dirección.
- **Peso propio** (densidad × volumen) como carga sostenida. **Fluencia:** las cargas sostenidas y el peso propio se multiplican por el factor de fluencia del material (`data/simulacion.json`, por tipo: maciza, aglomerado (también la melamina), MDF, multilaminado, OSB). Sin dato, no se multiplica y se avisa. Las cargas escritas a mano quedan sostenidas (lo conservador); en el panel se cambia.
- **Criterios** de la especificación: flecha L/600 y L/300, factor de seguridad sobre el MOR 3 y 2; gana el peor. En un voladizo, L es el doble del voladizo (la convención usual). Gravedad 9,81 m/s².
- **Carga máxima:** todo es lineal, así que la carga del usuario que llega al rojo (L/300 o factor 2) sale exacta de cada nodo, sin iterar.
- **Sugerencias calculadas:** el espesor comercial más chico que deja la pieza en verde (de la ficha del tablero; en maciza, el cepillado mínimo de cada espesor comercial, del lado seguro) y un apoyo en el medio del tramo más largo si mejora el semáforo.
- **Las cargas viven en el proyecto** (formato 6, migración vacía), con un contador de ids propio para cargas y anclajes. Borrar una pieza se lleva sus cargas y anclajes en el mismo paso.
- **Herramienta Cargas (K, de kilos):** clic en una pieza para una carga repartida, Ctrl + clic para una puntual; el peso sale del preset elegido en el panel o se escribe en la caja de medidas. K no la usa SketchUp para nada importante (ahí alterna las aristas ocultas).
- **Hilo y debounce:** `Simulador` recalcula en un hilo aparte cuando el modelo queda quieto 300 ms; uno a la vez, y el resultado de un modelo viejo se reemplaza por el nuevo. Solo se calculan las piezas con cargas.
- **Flechas de las cargas:** con el pintor de egui encima del visor, con un largo fijo en la pantalla; se dibujan encima de todo (sin ocultarse detrás de las puertas).

## 2026-12-07 · Deformación y mapa de colores (entrega 2 de la Fase 4)
- **Qué:** con «Ver simulación» (menú Ver y barra), cada pieza cargada se dibuja como su caja partida en los tramos de la viga (los nodos del cálculo), bajada por la flecha × exageración y pintada por tramo con σ/MOR. Las piezas originales se ocultan mientras tanto (`reemplazadas`) y la escena se suma a la de piezas móviles del visor.
- **Mapa de colores:** azul (0) → verde (FS 6) → amarillo (FS 3) → rojo (FS 2 o menos): los límites del semáforo de 6.1. Pinta la **tensión**; una pieza puede dar rojo en el semáforo por flecha y verse azul (pasa con el estante del módulo con 20 kg: L/99 pero FS 14). La leyenda dice «Tensión respecto de la rotura».
- **Exageración:** automática, la que deja la flecha más grande en el 5 % de su luz, acotada entre ×1 y ×100; el deslizador (logarítmico) la fija a mano y «Automática» la devuelve.
- **Por qué la caja y no la malla con agujeros:** alcanza para ver la forma, son unos cientos de triángulos por pieza y no toca el CSG. La escena se rearma solo cuando cambia una clave (modelo, resultado, selección, exageración), no en cada cuadro.
- **Selección:** la fila de la pieza elegida se resalta en el panel y se trae a la vista una vez; el nombre de la fila ya elegía la pieza en el visor.

## 2026-12-07 · Vuelco con escenarios y anclaje (entrega 3 de la Fase 4)
**Qué:** `simulacion::vuelco` (centro de masa, base de apoyo y los 5 escenarios de 6.2), la sección «Vuelco del mueble» del panel Simulación, el botón «Agregar anclaje a la pared» y la demo `GARLOPA_DEMO=comoda`.
- **Centro de masa:** densidad × volumen (la caja llena) de cada pieza visible, más las cargas de uso y la carga del cajón según el escenario. Los herrajes no suman: no hay masas con fuente. Pieza sin densidad: no cuenta y se avisa.
- **Base de apoyo:** la envolvente convexa (Andrew) de las esquinas que están a 0,5 mm o menos del punto más bajo del mueble. Si no forma una superficie, no se calcula.
- **Criterio:** para cada borde de la base, el peso sostiene con `P · d` y la fuerza horizontal del escenario 4 vuelca con `F · h`; el margen es `d − F · h / P` en el borde más desfavorable (la fuerza va hacia ese borde). **Fuerza que lo vuelca:** `P · margen / h`, con h = alto del mueble, como mucho 1422 mm (ASTM F2057-23, 9.2.2). **Ángulo crítico:** `atan(d / z)`, con la menor distancia del centro de masa a un borde y su altura sobre el piso.
- **Cajones:** el costado de cada corredera (la entrante del contacto con luz) más todo lo unido a él por uniones fijas. Sale hacia afuera lo que mide la corredera (extracción total); la dirección es la del herraje (`-eje`), la misma que ya usa la geometría para saber dónde está el frente. Un cajón con dos correderas se mueve una vez.
- **Puertas:** giran 90° alrededor de un eje vertical en el canto de las bisagras, sobre la cara de afuera, hacia afuera del mueble (lejos del lateral). Las rebatibles (eje no vertical) no se abren y se avisa.
- **Trabado:** si un cajón o una puerta está unido con uniones fijas a una pieza del cuerpo (la que lleva una corredera o una bisagra), no se mueve y se avisa.
- **Carga en el cajón (escenario 3):** 27,2 kg (dato con fuente) colgados del frente del cajón abierto; se prueba en cada cajón y se queda el que da menos margen. Como el ensayo, abre todo aunque el escenario 2 no esté marcado. El taco de 10,9 mm bajo las patas de atrás del ensayo no se simula.
- **Anclaje:** con un anclaje en una pieza visible el resultado es «Anclado: no vuelca»; el margen se sigue mostrando para que se vea qué pasaría sin él. El botón lo pone en el medio del borde de atrás (+Y, porque el frente mira a −Y como en la vista Frontal y en las correderas) de la pieza más alta. Es un comando: se deshace.
- **Los escenarios no se guardan en el archivo:** son un ajuste del panel (`Documento::escenarios_vuelco`), como el preset de carga. Entran en la clave del simulador junto con el modelo, así que marcar uno recalcula (con el mismo debounce). Con 550 piezas el vuelco tarda 1,4 ms en el hilo aparte.
- **Visor:** con «Ver simulación», el modelo pasa a rayos X (si no, el centro de masa y la base quedan tapados por el mueble). El centro de masa es un cubito con su cruz y su vertical; la base, un relleno verde con una franja en el borde crítico; los cajones y puertas abiertos, fantasmas; la carga del cajón, una caja colgada; los anclajes, cubitos verdes. Las marcas opacas van como herrajes, que en rayos X se dibujan opacos.
- **Sin recomendación por margen chico:** solo se recomienda anclar cuando vuelca. Un umbral («queda justo si el ángulo es menor que X») necesitaría una fuente.


## 2026-12-07 · Tiradores y modo Probar (entrega 1 de la Fase 5)
**Qué:** tiradores como objeto del modelo (formato de archivo 7), apertura de cada juego de bisagras, `simulacion::cinematica` (cajones y puertas, la misma que usa el vuelco), la herramienta **Probar** (A) con «Abrir todo» y «Cerrar todo».
- **Tiradores:** `Tirador` guarda una copia de las medidas del modelo elegido (entre agujeros, largo, cuánto sobresale, diámetro), así el archivo no depende de los datos instalados. Centro, normal y dirección van en los ejes de la pieza: el tirador acompaña a la pieza cuando se mueve o se abre. Se crean, se mueven y se borran con comandos; borrar una pieza borra sus tiradores en el mismo lote. Entran en la lista de compras y en STL/OBJ.
- **Dónde se proponen:** en un cajón, horizontal al centro de la cara de afuera; en una puerta, vertical, a media altura y con su centro a 50 mm del canto libre (`DISTANCIA_CANTO_PUERTA`). Esos 50 mm son un **criterio del proyecto**, no un dato de fabricante: se mueve a mano desde el panel (posición a lo largo y a lo ancho, girar 90°, pasar a la otra cara). Sin cajón ni puerta, la cara que mira a −Y.
- **Apertura de las bisagras:** `Parametros::Bisagras.apertura` (radianes, opcional). La propuesta toma 110° si los datos la traen; si no, la más chica de los datos. Sin dato, la cinemática usa 90°.
- **Lo abierto no es del modelo:** como la selección, es estado de la interfaz (`Documento::aperturas`, por unión), no entra al historial ni se guarda. Se dibuja como las piezas que mueve una herramienta: las abiertas salen de la geometría (`reemplazadas`) y van movidas en la capa de móviles, con su color y sus tiradores. Cambiar la apertura rearma solo esa capa y los colores; la geometría cortada se rearma solo cuando cambia qué piezas están abiertas.
- **Arrastre:** un cajón sigue al mouse sobre la recta de salida (la más cercana al rayo); una puerta gira lo que gira el punto agarrado alrededor del eje de las bisagras, en el plano horizontal. Las dos se frenan entre cerrado y todo abierto. Clic sin arrastrar: abre del todo o cierra. Para agarrar algo abierto se prueban las piezas en su lugar abierto; si lo primero que toca el rayo es el cuerpo, no se agarra nada (un cajón detrás de una puerta cerrada no se alcanza).
- **Demos:** el módulo (`GARLOPA_DEMO=modulo`) ahora encola el frente del cajón a sus costados (antes no se movía con ellos) y pone tiradores en las puertas y el cajón si los datos traen algún modelo; la cómoda, en cada frente. `GARLOPA_PROBAR=1` arranca con Probar y todo abierto.
- **Formas de bisagras y correderas:** la bisagra tiene la cazoleta con su ala en la puerta, la base en el lateral (largo = separación de sus agujeros + 3 × su diámetro) y un brazo plano entre las dos. La corredera son tres rieles telescópicos: el fijo, una C contra el lateral; el del medio; y el del cajón. Las proporciones son constantes de dibujo en `geometria::herrajes` (no son medidas de fabricante): lo que importa para el taller (la cazoleta, los agujeros, el largo y la luz) sigue saliendo de los datos.
- **Herrajes de lo abierto:** cada forma viene por partes (`herrajes::partes`), según la pieza a la que van pegadas: la cazoleta con la puerta, el riel del cajón con el cajón y el del medio a mitad del recorrido; lo que va en el lateral queda quieto. El brazo de la bisagra se rearma de la cazoleta movida a la base. Las uniones entre piezas del mismo cajón se mueven enteras. Se dibujan en la capa de móviles, porque cambian con cada cuadro del arrastre.

## 2026-12-07 · Choques al abrir (entrega 2 de la Fase 5)
**Qué:** `simulacion::choques` con las consultas de parry 0.31.1 (la que trae rapier3d 0.36.1), el freno y el rojo en Probar, el barrido en el panel Simulación y la demo `GARLOPA_DEMO=esquina`.
- **Formas:** cada pieza es su caja orientada y cada tirador, la caja que ocupa; todas achicadas 0,25 mm de cada lado, para que lo que se toca cerrado no cuente. Parry trabaja en f32 y con glam 0.33 (vía glamx): las cajas se pasan con su posición relativa a un origen cercano (el centro de lo que se mueve), para no perder precisión lejos del origen del modelo.
- **Qué no choca:** un móvil con sus propias piezas, ni con las piezas unidas a ellas por cualquier unión (la del herraje, por ejemplo). Un par que ya se cruza con todo cerrado tampoco: es así en el dibujo, no un choque al abrir.
- **Ángulo exacto:** se abre de a 1° (puerta) o 1 mm (cajón) y, entre el último paso libre y el primero que choca, se afina por bisección hasta 0,1° o 0,1 mm. Se informa el primer valor que choca, así que el número es como mucho 0,1 más que el exacto. Antes, una caja que contiene todo el recorrido (con margen para la cuerda del giro) descarta lo que queda lejos.
- **Probar:** al agarrar una puerta o un cajón se calcula su primer choque con los demás como están, y no se abre más allá; el clic también para ahí. «Abrir todo» abre del todo sin frenar, para ver todos los choques juntos. Lo que se cruza con lo abierto (sin contar lo que ya se toca cerrado) se pinta de rojo; el rótulo del mouse dice con qué y a cuánto.
- **Barrido:** cada móvil por separado, con el resto cerrado. Corre en el hilo de la simulación, con la misma clave y la misma espera; con 100 módulos (1100 piezas, 300 móviles) tarda 70 ms. El botón «Ver» cierra todo y abre ese móvil hasta el choque.
- **Mensajes:** el móvil se nombra por su pieza más hacia afuera (el frente). Si lo que choca es solo su tirador, dice «El tirador de…».
- **Demo de esquina:** el segundo módulo girado 90°, con el frente a 22 mm del lateral del primero. Además del choque de las puertas (87,07° a mano, el tirador contra la puerta vecina), los cajones de la esquina chocan con el tirador del cajón vecino a los 244,5 mm: es un problema real de las esquinas y se deja así.

## 2026-12-07 · Instaladores adelantados: versión 0.1.0
**Qué:** Camilo pidió adelantar la compilación para Linux y Windows (todavía no probó la app en Windows), con Release en GitHub. Es parte del punto 4 de la Fase 8; el Flatpak sigue para la Fase 8, porque necesita el id definitivo de la app.
- **cargo-packager 0.11.8**, configurado en `[package.metadata.packager]` de `crates/app/Cargo.toml` (claves en camelCase). `.deb` en Ubuntu y `.exe` con NSIS en Windows, en `target/paquetes`.
- **`.deb`:** binario en `/usr/bin`, `.desktop` (desde `empaquetado/linux/garlopa.desktop.hbs`), íconos de 16 a 512 en hicolor y el tipo MIME en `/usr/share/mime/packages` (los triggers de dpkg actualizan las bases solos). Dependencias: libc, libstdc++ (por Manifold) y las bibliotecas que abren winit y wgpu al arrancar (xkbcommon, wayland, X11, y Vulkan o GL). Se arma en ubuntu-latest (24.04): pide glibc 2.39, la de la PC de referencia.
- **`.exe`:** instalador NSIS en español, por usuario (sin administrador), con `.garlopa` asociado. El ícono va adentro del ejecutable con `winresource` (solo al compilar en Windows, en `crates/app/build.rs`). Sin firma de código por ahora.
- **Id provisorio:** `io.github.garlopa`. Windows lo usa para reconocer una instalación anterior: cambiarlo con el nombre definitivo, antes de la 1.0.
- **Release:** `.github/workflows/release.yml`. Al subir una etiqueta `v*` arma los dos instaladores y crea la Release; las 0.x salían como versión de prueba (desde el 2026-12-11 ya no: ver «Actualizaciones»). A mano (`workflow_dispatch`) arma los dos como artefactos, sin Release.
- **Error al arrancar:** además de la consola, un cuadro de diálogo del sistema (`rfd::MessageDialog`), porque en Windows la versión instalada no tiene consola.
- **Símbolos:** el binario queda con los nombres de las funciones (47 MB; sin ellos, 36), para que un error diga dónde pasó. El `.deb` pesa 16 MB.

## 2026-12-07 · Licencia: GPL-3.0-or-later
**Qué:** Camilo eligió la GPL 3. Va como «GPL 3 o posterior», la forma que recomienda la FSF, en `LICENSE` (el texto oficial) y en el campo `license` de todos los crates.
**Por qué:** cualquiera puede usar, estudiar y modificar Garlopa, pero las versiones que se distribuyan tienen que seguir siendo libres. Las dependencias (MIT/Apache) y las tipografías (OFL y la licencia de DejaVu) son compatibles con la GPL.

## 2026-12-07 · Resistencia de uniones (Fase 5, entrega 3)
**Qué:** `simulacion::uniones` da, para cada unión, la fuerza vertical que sostiene y lo que aguanta, con un semáforo. Se ve en el panel Simulación (sección «Uniones»), debajo de cada unión en Herrajes y ensambles, y con «Ver simulación» los herrajes se pintan del color de su semáforo.
- **Fuerzas:** las reacciones de la flexión, repartidas entre las uniones de cada apoyo (la flexión ahora guarda qué uniones forman cada apoyo); el peso de cada cajón con lo que tiene cargado, repartido entre sus correderas; el peso de cada puerta en sus bisagras. Los tiradores no se pesan (no hay dato de masa).
- **Por contacto:** si la pieza cargada se apoya en la otra (la otra termina debajo, o es una ranura de estante o una cola de milano deslizante), la carga pasa por contacto y la unión no cuenta fuerza.
- **Capacidades:** solo las que tienen fuente. Soporte de estante: 196,2 N cada uno (Häfele, 80 kg los 4). Correderas: 45,5 kg el par (Accuride 3832), la mitad cada una. Bisagras: el peso de puerta de «Hinges per door» de Blum para esa cantidad de bisagras.
- **Semáforo:** como son cargas **declaradas por el fabricante**, que ya traen su margen, es verde hasta lo declarado y rojo si lo pasa; no hay amarillo. Los factores 3 y 2 de 6.1 quedan para capacidades de rotura, que todavía no hay para el corte de estas uniones.
- **Sin dato:** tarugos, tornillos, minifix y ensambles tienen datos de extracción y de momento, pero no de corte (que es lo que hace el peso de un estante). La fuerza se calcula igual y la unión dice «sin dato». Para los tornillos hay fórmula de corte en el Wood Handbook (ec. 8-13), pero su K depende de si la madera es latifoliada o conífera, y el catálogo no lo dice.

## 2026-12-07 · Animación del vuelco con rapier
**Qué:** «Ver cómo vuelca» (panel Simulación, cuando el resultado es «Vuelca») reproduce en el visor cómo cae el mueble. `simulacion::animacion` lo simula en el hilo de la simulación, junto con el vuelco.
- **Modelo:** todo el mueble es un solo cuerpo rígido de rapier, con una caja por pieza visible y la masa de cada una (densidad × volumen), en la posición del escenario (cajones y puertas como los deja `vuelco`). La carga del cajón y las cargas de uso son masas puntuales. Piso fijo, rozamiento 0,8, gravedad 9,81. La fuerza horizontal del escenario empuja durante 1 s. Se simulan 3 s a 60 cuadros por segundo.
- **Choques con el piso:** solo el cuerpo del mueble toca el piso; los cajones y puertas abiertos y las cargas no. Así coincide con el cálculo, que apoya el mueble en lo que toca el piso cerrado. Si no, el frente del cajón de abajo, que queda a pocos mm del piso, frenaba el vuelco de la cómoda apenas empezaba. Por eso, al caer, un cajón abierto puede atravesar el piso.
- **Solo visual:** el «vuelca / no vuelca» sigue saliendo del cálculo estático. Las piezas no se separan ni se rompen.
- **Visor:** cada cuadro mueve todas las piezas como si estuvieran abiertas (la misma capa que usa Probar). Mientras dura, se saca la escena de «Ver simulación».

## 2026-12-07 · Perfiles de atajos y línea de comandos (Fase 6, entrega 1)
**Qué:** los atajos dejan de estar fijos en el código. `app/src/atajos.rs` tiene la tabla acción → teclas de cada perfil; `linea_comandos.rs`, la línea estilo AutoCAD; `editor_atajos.rs`, la ventana Editar → Atajos de teclado…
- **Dos perfiles de fábrica:** Moderno (SketchUp, las teclas de siempre) y Clásico (AutoCAD). Los de Ctrl, Supr y F12 son iguales en los dos. El Clásico no tiene atajos de una letra: las herramientas se piden por la línea.
- **La línea de comandos es una opción del perfil** (el Clásico la trae prendida). Con la línea visible, todo lo que se escribe va a ella, también los números (hace de caja de medidas), y las teclas sin Ctrl ni Alt no disparan atajos. Así no se pelean las letras de los comandos con los atajos de una letra; el editor marca esas teclas en amarillo.
- **Despacho:** cada cuadro se prueban las teclas del perfil de más modificadores a menos, porque egui compara Shift y Alt «lógicamente» (Ctrl+Shift+Z también cuenta como Ctrl+Z). Si dos acciones comparten tecla gana la primera, y el editor las marca en rojo; no se borra la otra sin preguntar.
- **Comandos como en AutoCAD:** cada comando elige una herramienta que ya existía (MOVE → Mover, COPY → Mover con copiar prendido, DIST → Cinta, DIM → Acotar, BOX → Pieza nueva). MOVE termina después de un movimiento y COPY sigue hasta Enter o Esc, como en AutoCAD. `@x,y,z` mueve lo seleccionado sin marcar el punto base (la opción «Desplazamiento» de AutoCAD). Enter vacío termina el comando o, sin comando, repite el último; la barra espaciadora es Enter. Esc cancela el comando entero.
- **Alias:** los de AutoCAD en inglés (con o sin `_`) y los nombres completos de la versión en español (DESPLAZA, COPIA, GIRA, BORRA, SIMETRIA, MATRIZ, CAPA). No se inventaron alias cortos en español.
- **ARRAY:** no hay matriz rectangular ni polar; usa el arreglo que ya tenía Mover (`x4`, `/4`) después de una copia.
- **Guardado:** como preferencia de la app (clave `atajos` del almacenamiento de eframe), en JSON. El archivo exportado usa el mismo formato (`"formato": "garlopa-atajos"`, versión 1) con las teclas escritas como `Ctrl+Shift+Z` con los nombres de egui en inglés, para que no dependa del idioma. Las acciones que falten en un perfil guardado o importado toman las teclas de fábrica de su base, así una versión nueva puede sumar acciones sin romper los perfiles viejos; lo que no se entiende se saltea y se avisa cuántas cosas fueron.
- **Teclas fijas:** Esc, Enter, Retroceso y las flechas no se pueden asignar (cancelar, caja de medidas y bloqueo de eje).

## 2026-12-07 · Modo realista (Fase 6, entrega 2)
**Qué:** el visor tiene un modo realista con la veta de cada madera, sol y sombra. Se alterna con el técnico con el botón «Realista», la tecla Z (perfil Moderno) o el comando `VS` (Clásico). El modo y la calidad se guardan como preferencia.
- **Misma geometría, otro sombreador:** no hay malla ni pipeline aparte; el sombreador de caras elige el modo con un uniforme. Así alternar no rearma nada y no se traba.
- **Veta procedural:** anillos cilíndricos alrededor de un eje paralelo a la veta, con el centro del «tronco» afuera de la pieza (en las caras anchas se ven líneas y, en las testas, arcos), deformados con ruido de valor 3D menos que la separación entre anillos. La figura (recta, entrelazada, ondulada, jaspeada), la separación (`escala_veta_mm`) y los colores (`color_base`, `color_veta`) salen de `data/maderas.json`. Los tableros, las piezas «sin veta» y las maderas sin esos datos van lisos.
- **Pegada a la pieza:** cada vértice lleva su posición en las coordenadas de su pieza (X largo, Y ancho, Z espesor) y la veta empaquetada (escala, eje, figura y una semilla sacada del número de la pieza). Así la veta no «resbala» cuando una puerta se abre o una pieza se mueve, y dos piezas de la misma madera no tienen el mismo dibujo. El color de la veta va como cociente veta / base, que se multiplica por el color de la tabla: la selección y lo resaltado siguen tiñendo la pieza.
- **Luz:** se ilumina en espacio lineal (sRGB → lineal → sRGB): cielo (más claro desde arriba), un sol fijo en el mundo (adelante a la izquierda y arriba, vista desde la isométrica) y un brillo especular suave (barniz en la madera, más en el metal). Es «PBR simple» en el sentido de la especificación, no un modelo físico completo.
- **Sombra:** mapa de sombras ortográfico desde el sol, ajustado a la esfera que envuelve el modelo, con sesgo de profundidad y el punto empujado sobre la normal. Un piso transparente alrededor del mueble recibe la sombra (no tapa la grilla). Calidad baja: sin sombras; media: 1024 × 1024; alta: 2048 × 2048 con suavizado 3 × 3. En rayos X y en solo aristas no hay sombras.
- **Medición:** ver PENDIENTES («Medir el modo realista en la PC de referencia»). La demo `GARLOPA_DEMO=500` ahora alterna melamina y pino, para medir también la veta.
- **Para probar:** `GARLOPA_REALISTA=1` y `GARLOPA_CALIDAD=baja|media|alta` fuerzan el modo sin guardarlo.

## 2026-12-07 · Paneles, etiquetas y preferencias (Fase 6, entrega 3)
**Qué:** tema Oscuro tipo Blender, pestañas que se cierran y se recuerdan, panel Etiquetas, color de identificación, archivos recientes, datos del proyecto y la ventana de Preferencias.
- **Tema Oscuro tipo Blender:** grises medios (paneles 48, visor 61), campos casi negros, foco y botón activo en azul, y lo seleccionado en el visor en naranja, como en Blender. Pasa los mismos tests de contraste que los otros dos.
- **Disposición:** `app/src/disposicion.rs`. La columna derecha arranca partida en dos (arriba Propiedades, Herrajes y Simulación; abajo Árbol, Etiquetas y Materiales), para que cada barra de pestañas entre con sus cruces. Todas las pestañas menos el visor se cierran con la cruz, el botón del medio o el clic derecho, y vuelven desde Ver → Paneles (al lado de otro panel lateral). Ver → Paneles → Restablecer disposición vuelve a la inicial. La disposición se guarda con la función `serde` de egui_dock (clave `disposicion`); si al leerla está rota, repite una pestaña o no tiene el visor en la ventana principal, se usa la inicial. Los rectángulos sin dibujar son infinitos y JSON los escribe como `null`: al leer se pasan a 0. Los textos de egui_dock (menú del clic derecho) están en castellano en `cadenas.rs`.
- **Etiquetas = capas:** el modelo ya las tenía (Fase 1). Se suman `CrearEtiquetas`, `BorrarEtiquetas` y `ReemplazarEtiquetas`, y `Proyecto::se_ve`: una pieza se ve si no está oculta y su etiqueta (si existe) está prendida. Todo lo que antes miraba `oculta` (visor, selección, picking, exportación, simulación) usa `se_ve`. Una etiqueta no se borra mientras la use una pieza: el panel saca la etiqueta a sus piezas y la borra en un solo paso de deshacer. Una pieza con una etiqueta que no existe (pegada de otro proyecto) se trata como sin etiqueta. `visible` faltante en archivos viejos se lee como `true` (antes era `false`).
- **Color de identificación:** 8 colores fijos en `tema::COLORES_IDENTIFICACION` (datos del modelo, iguales en todos los temas), o «Material». Con color propio, el modo realista no dibuja veta: se ve el color.
- **Recientes:** hasta 8, en las preferencias (clave `recientes`), al abrir o guardar. Un reciente que ya no existe sale de la lista cuando falla al abrirlo.
- **Datos del proyecto:** Archivo → Datos del proyecto… edita `autor` y `escuela` del manifiesto. No es parte del modelo (no se deshace), pero marca el proyecto con cambios. El autor y la escuela se recuerdan y se proponen en el próximo proyecto.
- **Preferencias:** Editar → Preferencias… junta tema, calidad del modo realista, intervalo de la copia de recuperación (1 a 60 minutos, clave `autoguardado_min`; `GARLOPA_AUTOGUARDADO` lo sigue pisando), los datos que se recuerdan y accesos al perfil de taller y a los atajos. La ventana trabaja sobre una copia y la app aplica lo que cambió.
- **Para probar:** `GARLOPA_ETIQUETAS=1` (o `apagada`) arma etiquetas y un color sobre la demo y trae el panel al frente. En las corridas de prueba (`GARLOPA_DEMO`, `GARLOPA_CAPTURA`) no se leen la disposición ni los recientes.

## 2026-12-07 · Habitación (Fase 6, entrega 4)
**Qué:** `nucleo::habitacion`: paredes, piso, zócalo, puertas y ventanas simples (especificación 3.5). Ver → Habitación… la crea y la edita; choca en Probar y en el barrido; el panel Simulación dice si el anclaje tiene una pared detrás.
- **Modelo:** un rectángulo alineado con los ejes, con medidas interiores, piso en z = 0, cuatro paredes que se prenden o apagan (el fondo es la de y máximo, detrás del mueble), zócalo opcional y aberturas ubicadas en su pared con «desde» (desde la esquina de la izquierda, mirando la pared desde adentro). `Proyecto::habitacion` es opcional; un solo comando, `CambiarHabitacion`, la pone, la cambia o la saca (se deshace). Formato de archivo 8 (sin migración: un archivo viejo no tiene habitación).
- **Sin CSG:** cada pared se parte en cajas alrededor de sus huecos (antepecho, dintel y tramos enteros), y el zócalo se corta en las puertas. Las mismas cajas sirven para dibujar y para chocar. Para que no se vean las uniones entre cajas, las aristas son el contorno de cada pared y de cada hueco.
- **Dibujo:** colores fijos de dibujo (pared, zócalo, piso), sin pieza en la tabla de colores, así no se eligen con el mouse ni se resaltan. El piso queda 2 mm debajo de z = 0 para no pelearse con la grilla. La caja de la escena crece con la habitación, y el mapa de sombras se reparte en más espacio; con la calidad alta no se nota.
- **Choques:** con la habitación visible, sus paredes y su zócalo son obstáculos (`Cosa::Habitacion`); el piso no, porque el mueble se apoya en él. Test resuelto a mano: la puerta de 400 contra una pared a 100 mm de las bisagras toca a los 104,56°.
- **Habitación de ejemplo:** 3600 × 3000 × 2600 (o más, si el mueble no entra), paredes de 150, zócalo de 70 × 10, una puerta de 800 × 2000 y una ventana de 1200 × 1100 a 900 del piso. No son datos técnicos: son un punto de partida para editar. El mueble queda contra el zócalo del fondo.
- **Anclaje:** con habitación, se busca la pared más cercana al punto del anclaje. Se avisa si no hay ninguna o si está a más de 50 mm (lugar para el zócalo o un listón separador; es un criterio para avisar, no un dato técnico). El cálculo del vuelco no cambia: anclado sigue siendo «no vuelca».
- **Edición:** la ventana edita una copia y la pasa al modelo cuando no se está arrastrando ni escribiendo, así cada cambio es un paso de deshacer. Si la copia no es válida (una ventana que no entra), se queda con un aviso hasta que se arregle.
- **Para probar:** `GARLOPA_HABITACION=1` (o `ventana`, que abre también la ventana) pone la habitación de ejemplo.

## 2026-12-08 · Edición: sección, espejo, alinear, distribuir, hacer única y bloquear (Fase 6, entrega 5)
**Qué:** las herramientas de edición que faltaban de ESPECIFICACION 3.2 y 3.3.
- **Bloquear:** `Pieza::bloqueada` (formato de archivo 9, sin migración: falta = desbloqueada). El núcleo no deja cambiar el lugar ni las medidas de una pieza bloqueada (`ReemplazarPiezas` con la pieza bloqueada antes y después), ni borrarla (`ErrorModelo::PiezaBloqueada`). Así ningún camino se lo saltea. La app avisa antes, en castellano, en Mover, Rotar, Borrar, las medidas de Propiedades, espejo, alinear y distribuir. Bloquear y desbloquear son un cambio más (se deshacen). Copiar una pieza bloqueada sí se puede. En un componente, el bloqueo es de cada copia: `propagar_a_instancias` conserva el de la otra.
- **Hacer única:** le da a la copia un `IdComponente` nuevo. Sigue siendo un componente (como en SketchUp), pero ya no comparte cambios con las demás.
- **Espejo sin matrices con reflejo:** una pieza sigue siendo posición + rotación (mano derecha). El reflejo de una caja es una caja con las mismas medidas; se invierte el eje local más parecido a la normal del espejo y el origen pasa a la otra punta de ese eje (`Pieza::reflejada`). Lo que está en los ejes de la pieza (tiradores, anclajes, cargas puntuales) se lleva con `reflejar_local` (la coordenada de ese eje pasa a `medida − c`) y `reflejar_direccion`. Tests: una tabla en x = 0 y una pieza girada en un plano cualquiera, punto por punto.
- **Espejo y lo que no se refleja:** las posiciones a mano de las uniones se miden desde una punta del contacto: al espejar vuelven a «parejo» (y se avisa). Los marcos de grupo solo se mueven y giran: el grupo espejado queda con el marco derecho en su esquina mínima. Un componente no se espeja (sus copias comparten piezas a través de su marco). La copia en espejo trae tiradores y uniones internas; los anclajes y las cargas no se copian, como en Copiar.
- **Planos del espejo:** en el lugar, el plano pasa por el centro de lo elegido (queda en el mismo lugar); la copia usa la cara del lado positivo del eje, así queda pegada al lado. Sin elegir un plano a mano: alcanza para laterales, puertas y medios muebles, y se pide con dos clics o con `MI`.
- **Alinear y distribuir:** trabajan por unidades (un grupo cerrado entero es una) y mueven con `comando_mover`, así los grupos, los marcos y los componentes abiertos se comportan como al mover a mano. Distribuir deja quietas las dos puntas e iguala los huecos (test: base, dos estantes y techo de un módulo de 800).
- **Plano de sección en el sombreador:** un plano en los uniformes (`seccion`); las caras, los herrajes y las aristas del modelo descartan lo que queda del lado sacado. Con sección, las caras del modelo se dibujan sin descartar las de atrás: por el corte se ven las caras de atrás del interior y se pintan rayadas (rayas a 45° en la pantalla, rojo ladrillo apagado), lo que se lee como la cara cortada sin calcular tapas. Las vistas previas, los ejes y la grilla no se cortan. El pase de sombras también descarta lo sacado. Sin sección se usan los mismos pipelines de siempre (no cuesta nada).
- **Sección y mouse:** el rayo del mouse arranca donde cruza el plano, así lo sacado no se elige. Una pieza cortada se elige por sus caras visibles, no por la parte rayada (ver PENDIENTES).
- **Sección como estado de la vista:** como los rayos X, no está en el modelo ni en el archivo ni en el historial. Arranca en el eje Y (corte de frente), en el medio del mueble, sacando el lado de la cámara iso.
- **Para probar:** `GARLOPA_SECCION=x|y|z` prende la sección en ese eje.

## 2026-12-08 · Datos de las plantillas (Fase 7)
**Qué:** `data/plantillas/<id>.json`, uno por plantilla (15), con cada medida y su valor por defecto, rango, fuente y nota. Fuentes: EN 1116 (cocina) y EN 1729-1 (mobiliario escolar) leídas en resúmenes (CATAS y reproducciones de fabricantes), porque las normas son pagas; Blum y Häfele para luces y ancho de puertas; el Código de la Edificación de CABA para alzada y pedada; colchones argentinos de 1 plaza; Lang (Popular Woodworking) y Fine Woodworking para mesas, sillas y taburetes. Lo que no tiene fuente queda en `null` con una nota; las medidas que son elección de diseño llevan valor y `fuente: null`.

## 2026-12-08 · Plantillas: motor, asistente y bajo mesada (Fase 7, entrega 1)
**Qué:** `nucleo::plantillas` arma muebles a partir de una plantilla; Archivo → Nuevo desde plantilla… e Insertar plantilla… abren el asistente.
- **Datos aparte del código:** cada plantilla es un JSON en `data/plantillas/<id>.json` (`version_esquema: 1`) con sus parámetros: valor por defecto, rango, unidad, fuente, tipo de fuente y nota. Un parámetro sin fuente va con `valor: null` y el usuario lo tiene que escribir (`validar` dice que falta). La geometría (dónde va cada pieza y qué unión lleva) es código Rust con tests, uno por plantilla. Así una medida se corrige sin tocar código y la cuenta se prueba sin tocar datos. Los datos los junta una sesión aparte, con fuentes citadas.
- **Fondo atornillado atrás por defecto** (decidido por Camilo): la profundidad de la ranura y el retiro del fondo no tienen fuente seria (`ensambles.json` tampoco), así que el fondo en ranura no podía salir «sin tocar nada». Por defecto el fondo (hardboard de 3, si está en el catálogo) va atornillado sobre los cantos de atrás de los laterales, el piso y el techo, y la profundidad lo incluye. Las dos medidas de la ranura son parámetros opcionales (`"opcional": true` en el JSON): con las dos escritas, el fondo va en ranura; con una sola, falta la otra.
- **Tornillos en piezas finas:** el confirmat no se propone si la pieza que atraviesa es más fina que el agujero de su cuerpo (7 mm): el fondo de 3 lleva 3,5 × 30, que entra 27 en el canto (7 diámetros). El aviso «tornillo en el canto de melamina» (ESPECIFICACION 4.4) tampoco salta en ese caso, porque no hay mejor arreglo (decidido por Camilo; la especificación quedó con la excepción). Es un criterio del proyecto, no un dato de fábrica.
- **Un solo paso de deshacer:** el mueble entra como un `Lote` con `CrearPiezas`, `CrearGrupos` (un grupo común con el nombre de la plantilla, con el marco en su esquina mínima), `CrearUniones` y `CrearTiradores`. Para saber hacia dónde abre cada frente, el lote se prueba en una copia del proyecto y se buscan los móviles ahí (`aperturas::lugar_del_tirador` pasó a ser una función libre).
- **Vista previa liviana:** el asistente arma el mueble en un proyecto vacío solo cuando cambia un valor, y lo dibuja en isométrica con el pintor de egui (aristas, los frentes en color de acento). No usa el renderer 3D: no hace falta una segunda superficie de wgpu y anda igual en las PCs viejas.
- **Criterio de cierre** (decidido por Camilo): «pasa la simulación» quiere decir sin avisos de uniones, todas las uniones que trabajan en verde con la carga del ensayo EN 16121 en el estante (150 kg/m²; la vajilla no tiene dato con fuente), que no vuelque (vacío y con las puertas abiertas y la carga) y que salgan los planos. La flexión del estante no entra: 764 mm de luz en melamina de 18 con 62,7 kg sostenidos da unos 29 mm con fluencia, rojo. Es un resultado honesto, y la app ya sugiere un apoyo al medio.

## 2026-12-08 · Plantillas de placa (Fase 7, entrega 2)
**Qué:** alacena, placard, cajonera, rack TV, escritorio y cama de una plaza, en `nucleo::plantillas::placa`, con el mismo motor y el mismo asistente que el bajo mesada.
- **Un cuerpo para los muebles de guardado:** bajo mesada, alacena, placard, rack y cajonera comparten `cuerpo`: laterales hasta abajo, piso y techo entre ellos, zócalo opcional al frente y el fondo atornillado (o en ranura). Cambia lo que va adentro: estantes, puertas o cajones.
- **Divisiones:** una puerta no puede pasar del ancho máximo ni de su alto (las bisagras de las puntas tienen que quedar más separadas que el ancho, como pide Blum). Si no entran una o dos puertas, el cuerpo se divide en huecos iguales con divisiones verticales (tarugos al piso y al techo), con una o dos puertas por hueco. Una puerta sobre una división cubre la mitad de su canto, y la bisagra sale semisuperpuesta. Por ejemplo, un rack de 1200 × 500 lleva una división y cuatro puertas, y un bajo mesada de 1500 también. Si con el margen de 100 las bisagras quedan más juntas que el ancho, se acercan a las puntas, como el arreglo del aviso.
- **Cajones:** frentes iguales con la luz entre ellos. Cada caja llena la franja de su frente dentro del cuerpo, menos la luz arriba y abajo (es una forma de repartir, no un dato). Costados y trasera de la placa del mueble, con tornillos (confirmat). El piso del cajón es del espesor del fondo (hardboard), atornillado abajo. Frente con tarugos. La corredera es la más larga que entra hasta el fondo (o la que se pida); el costado mide la corredera más su retiro desde el frente (3,2 mm, Accuride).
- **Alacena colgada:** su base va a la altura de la mesada más la separación (EN 1116). La altura de la mesada se copió del bajo mesada con su fuente. Lleva un anclaje en el fondo, arriba: no se apoya en el piso, y el vuelco la da por anclada.
- **Placard:** el maletero va parejo entre la altura del barral y el techo. El barral no se dibuja: no hay un herraje de barral en los datos (ver PENDIENTES).
- **Escritorio:** tapa sobre dos laterales y un faldón atrás, bajo la tapa, que lo traba (minifix, y tarugos a la tapa). Alto del faldón: 300.
- **Cama:** cabecera atrás y piecera adelante de todo el ancho, laterales entre ellas, base del colchón entre los laterales y un apoyo central a lo largo. El colchón entra con su juego. Los laterales y la piecera suben un borde de 100 sobre la base, y la cabecera llega a 900.
- **Medidas de diseño en el JSON:** el alto del faldón, el borde de la cama y el alto de la cabecera no son datos técnicos sino un punto de partida para editar, como la cantidad de estantes. Van en el JSON con su valor y una nota que lo dice, sin fuente. El largo de la corredera pasó a ser opcional (vacío: la más larga que entre, la regla de su nota).
- **Vuelco de la cajonera:** sola y con los cajones abiertos y la carga del ensayo, vuelca. Es el resultado esperable para un módulo bajo mesada suelto: va bajo la mesada o anclado, y el panel de simulación lo muestra.
- **Para probar:** `GARLOPA_PLANTILLA=todas` arma todas, una al lado de la otra, con valores de prueba en las medidas sin dato.

## 2026-12-11 · El desarrollo pasa a Windows
**Qué:** desde ahora la app se desarrolla en Windows 11, y Ubuntu se prueba solo en GitHub Actions (`ubuntu-latest`). Es al revés que antes. El CI no cambia: sigue corriendo en los dos sistemas.
- **Herramientas en la PC de desarrollo:** rustup con el Rust que fija `rust-toolchain.toml`, Visual Studio 2022 Build Tools (compilador de C++ de MSVC, también para Manifold) y CMake.
- **Qué cambia:** lo que antes se probaba a mano solo en Ubuntu (Wayland, el portal xdg de `rfd`, el `.deb`, el Flatpak) ahora depende del CI o de una prueba aparte en una Ubuntu. Lo que dependía del CI en Windows (el `.exe`, el respaldo GL, el cuadro de error al arrancar) ahora se puede probar a mano.
**Por qué:** Camilo trabaja en Windows.

## 2026-12-11 · Biblioteca de piezas y muebles propios (Fase 7, entrega 3)
**Qué:** Archivo → Guardar lo elegido en la biblioteca… y Archivo → Insertar de la biblioteca (con la lista de lo guardado y «Otro archivo…»). La lógica está en `nucleo::biblioteca`, el documento en `app/src/documento/biblioteca.rs` y el disco en `app/src/biblioteca.rs`.
- **Un elemento es un `.garlopa` común:** un proyecto chico con las piezas elegidas, las uniones entre ellas, sus tiradores y anclajes, los grupos que estén enteros y los materiales propios que usan, corrido para que su esquina mínima quede en el origen. No hace falta un formato nuevo: se abre como cualquier proyecto, se copia a otra PC (de un alumno a otro, por ejemplo) y migra con el resto.
- **Carpeta:** la de datos de la app (`eframe::storage_dir("garlopa")/biblioteca`; en Windows, dentro de `%APPDATA%`). Se guarda siempre ahí, sin diálogo (ver la entrada «Guardar en la biblioteca sin preguntar dónde»); «Otro archivo…» inserta cualquier `.garlopa`.
- **Lo que no viaja:** cargas (son del ensayo, como en Copiar), cotas, guías, etiquetas (son del proyecto), el bloqueo y el vínculo de componente: las copias insertadas son grupos comunes. Un componente compartido entre proyectos sería otra cosa (ver PENDIENTES).
- **Insertar:** ids nuevos para todo, al costado de lo que hay (como una plantilla), en un solo paso de deshacer. Si el elemento no trae grupos, sus piezas van en un grupo con su nombre. Un material propio que el proyecto ya tiene con el mismo id no se pisa.
- **Nombre:** el del archivo. Por defecto, el del grupo si lo elegido es un grupo entero (un mueble de plantilla, por ejemplo); si no, «Mueble».
- **Tests:** correr al origen y llevar solo las uniones internas; insertar dos veces con ids nuevos y deshacer; y el bajo mesada de plantilla guardado e insertado en otro proyecto, con las mismas piezas, uniones y tiradores y sin avisos.

## 2026-12-11 · Optimizador de cortes de placas (Fase 8, entrega 1)
**Qué:** `nucleo::optimizador` acomoda las piezas de placa en placas enteras con cortes de guillotina, y Archivo → Exportar → Diagramas de corte de placas (PDF)… dibuja una hoja A4 apaisada por placa (`exportar::cortes`, con las mismas láminas y el mismo PDF que los planos). El optimizador 1D de tablas va en la próxima entrega.
- **Heurística de guillotina:** huecos libres; cada pieza va al hueco (de cualquier placa abierta) donde sobra menos por el lado corto, y el hueco se parte con un corte de lado a lado, a lo largo del lado donde sobra menos. Se prueban tres órdenes (área, largo, ancho) y gana el que usa menos placas. Todo corte es de guillotina, así que se puede hacer en una escuadradora. No es el óptimo (el problema es NP-difícil), pero es instantáneo para un mueble y da acomodos razonables (el bajo mesada sale de una placa).
- **Hoja de sierra:** se trabaja en un espacio «agrandado»: cada pieza ocupa su medida más una hoja y la placa mide lo suyo más una hoja. Así el corte queda solo entre piezas y una pieza puede ir contra el borde de la placa. No se descuenta un refilado del borde: no hay dato con fuente (ver PENDIENTES).
- **Veta:** la de la pieza va a lo largo de la placa (como en compras). Gira solo si el tablero no tiene veta o la pieza es «sin veta».
- **Placa:** la primera medida comercial del tablero, y la medida de corte del despiece (con el tapacanto descontado), como en la lista de compras.
- **La lista de compras usa el mismo optimizador** (antes, franjas a lo largo de la placa): pide las mismas placas que dibuja el diagrama. Los tests de compras siguieron pasando sin cambios.
- **El diagrama:** placa a escala, cada pieza con su nombre y sus medidas a lo largo × a lo ancho de la placa; los rótulos se achican para entrar, se giran si la pieza es angosta y se omiten si quedarían ilegibles (< 1,2 mm). El subtítulo dice placa N de M, la medida, la hoja, el aprovechamiento y que es orientativo.
- **Tests:** cuatro cuartos llenan una placa; la hoja va solo entre piezas (498 + 4 + 498 entra en 1000, 499 no); veta y giro; el bajo mesada en una placa; 60 piezas variadas sin pisarse; la escala de la lámina; y el PDF del bajo mesada de punta a punta (para mirarlo: `GARLOPA_CORTES_PDF=ruta.pdf cargo test cortes_de_un_bajo_mesada`).

## 2026-12-11 · Optimizador de tablas de macizo (Fase 8, entrega 2)
**Qué:** `optimizador::lineal` reparte piezas a lo largo de tablas comerciales y `optimizador::cortes_de_tablas` arma, por madera y sección comercial, las tablas con sus piezas. Archivo → Exportar → Diagramas de corte (PDF)… ahora trae las placas y, después, una hoja por sección de tabla (o más, de a 7 tablas por hoja).
- **El mismo reparto que tenía la lista de compras**, movido al optimizador y ahora con la posición de cada pieza: de la más larga a la más corta, en la primera tabla donde entra con la hoja de sierra, probando cada largo comercial como tabla «de compra»; cada tabla se achica al largo comercial más corto que alcanza, y gana el reparto con menos metros (y, si empatan, menos tablas). Compras lo llama (`mejor_reparto`), así pide lo mismo que dibuja el diagrama, y sus tests pasaron sin cambios.
- **Sección:** cada pieza en bruto va en la sección comercial más angosta que la contiene (tablas o listones de su espesor), como en compras. Una pieza encolada a lo ancho cuenta como varias tablas angostas. No se aprovecha el ancho sobrante (sigue en PENDIENTES: haría falta un acomodo 2D por tabla).
- **Dibujo:** las tablas una debajo de la otra, a escala a lo largo (la más larga ocupa el ancho útil) y todas del mismo alto: a lo ancho no hay escala (lo dice el subtítulo; el ancho en bruto va en el rótulo de cada pieza).
- **Tests:** a igual metros gana menos tablas (tres de 900 en una de 3 m); la hoja entre piezas (1000 + 5 + 1000 no entra en 2 m); la pieza más larga que todas; diez tablas en dos hojas, a escala; y el PDF de punta a punta con un bajo mesada y una mesita de pino.

## 2026-12-11 · Guardar en la biblioteca sin preguntar dónde
**Qué:** «Guardar lo elegido en la biblioteca» ya no abre el diálogo de archivos: guarda directo en la carpeta de la biblioteca con el nombre del grupo (o «Mueble»), sumando « (2)», « (3)»… si ya hay uno igual, y avisa con un cartel verde arriba del visor y en la barra de estado (`TipoMensaje::Exito`, `Documento::avisar_exito`), diciendo dónde encontrarlo.
**Por qué** (lo pidió Camilo): el diálogo de guardar hacía pensar que se guardaba el proyecto entero, y si el usuario elegía otra carpeta, lo guardado no aparecía en «Insertar de la biblioteca». Renombrar o borrar sigue siendo en la carpeta (ver PENDIENTES); «Otro archivo…» sigue sirviendo para insertar un `.garlopa` de cualquier lado.

## 2026-12-11 · Instrucciones de armado (Fase 8, entrega 3)
**Qué:** panel Armado (pasos), `nucleo::instrucciones` (pasos, uniones de cada paso, explosión), `exportar::instrucciones` (una hoja A4 apaisada por paso) y Archivo → Exportar → Instrucciones de armado (PDF)… (también desde el panel).
- **Modelo:** `Proyecto::instrucciones: Vec<Paso>` (texto y piezas). Formato de archivo 10, sin migración (falta = sin pasos). Va dentro de `proyecto.json`, no en una carpeta `instrucciones/` del ZIP como decía la especificación 8: son pocos datos y así viajan con el resto del modelo (la especificación quedó así; si un día los pasos llevan imágenes propias, ahí sí convendría la carpeta).
- **Un comando:** `CambiarInstrucciones` reemplaza la lista entera (como `CambiarPlanos`): cada acción del panel es un paso de deshacer y el inverso es la lista anterior. Una pieza en dos pasos no vale (`InstruccionesInvalidas`). Si se borra una pieza, el paso la sigue nombrando y se ignora: así, al deshacer el borrado, vuelve a su paso.
- **Herrajes automáticos:** los de cada paso son las uniones que se completan en él (sus dos piezas ya están y una es nueva). La especificación dice «elegís qué piezas o herrajes»: elegir piezas alcanza, porque un herraje no se pone sin las dos piezas que une. Elegir herrajes sueltos queda en PENDIENTES.
- **Vista explosionada:** isométrica sin ocultas (la misma de los planos, con los agujeros cortados). Lo de los pasos anteriores, en línea fina; lo nuevo, en línea gruesa y corrido hacia afuera del centro de lo ya armado (o de lo nuevo, en el primer paso) por el eje en que más se aleja, el 40 % del lado mayor de lo armado (mínimo 100 mm), con una línea de trazo y punto hasta su lugar. Qué tramo es nuevo se decide comparando con el dibujo de las piezas nuevas solas (a 0,5 mm). Los herrajes no se dibujan (PENDIENTES).
- **Panel:** paso nuevo con lo elegido (se inserta después del que se mira), agregar o quitar lo elegido (si una pieza estaba en otro paso, se muda), subir, bajar y borrar; el texto se guarda al salir del cuadro; elegir un paso elige sus piezas en el visor; avisa cuántas piezas no están en ningún paso y las elige.
- **Tests:** uniones por paso, explosión resuelta a mano (el techo sube 400, el lateral se corre 400 a la derecha), validez, deshacer, el panel de punta a punta, la hoja de un paso (fino, grueso, recorrido, texto partido) y el PDF del bajo mesada en tres pasos (para mirarlo: `GARLOPA_ARMADO_PDF=ruta.pdf cargo test instrucciones_de_un_bajo_mesada`).

## 2026-12-11 · Historial de versiones (Fase 8, entrega 4)
**Qué:** Archivo → Historial de versiones…: guardar una versión con un comentario y ver o restaurar las guardadas (`exportar::historial`, `documento/versiones.rs`, `dialogo_versiones.rs`).
- **Dónde:** dentro del `.garlopa`, en `historial/`: `indice.json` (número, fecha, comentario, si es automática, formato y cantidad de piezas) y un `NNNN.json` por versión con el modelo completo (con los materiales propios). Así el historial viaja con el archivo (al profe, a otra PC). Es un agregado al ZIP: el formato sigue en 10 y un archivo sin `historial/` abre sin versiones. Si el índice está dañado, el proyecto abre igual, sin historial.
- **Automáticas:** cada vez que se guarda, si el modelo cambió desde la última versión, queda una automática; se conservan las últimas 10 (`MAX_AUTOMATICAS`). Las que tienen comentario no se borran nunca. Copias completas, no diferencias: más simple y robusto; comprimidas en el ZIP pesan poco (un proyecto típico, decenas de KB).
- **Guardar versión:** agrega la versión y guarda el archivo (si nunca se guardó, pregunta dónde, como Guardar).
- **Restaurar:** reemplaza el modelo entero, como abrir un archivo, y no se deshace con Ctrl+Z (el historial de deshacer es de un solo modelo). Para no perder nada, si lo de ahora no está ya como versión, antes se guarda como versión «Antes de restaurar la versión N». Pide confirmación y deja el proyecto con cambios sin guardar.
- **Migración:** cada versión anota su formato; al restaurar una vieja se migra con las mismas migraciones del archivo.
- **Fechas** en UTC, como el manifiesto (la app no conoce la zona horaria: PENDIENTES).

## 2026-12-11 · Entrega en ZIP, el «paquete enriquecido» (Fase 8, entrega 5)
**Qué:** Archivo → Exportar → Entrega (ZIP con todos los documentos)…: un ZIP común con una carpeta «<proyecto> - entrega» que tiene los documentos y el proyecto `.garlopa` (`exportar::entrega`, `app/src/paquete.rs`).
- **Por qué un ZIP y no un `.garlopa` con más cosas adentro** (la primera versión, cambiada el mismo día a pedido del usuario): lo que se entrega se tiene que poder mirar sin la app ni trucos. Un `.garlopa` con una carpeta `entrega/` obligaba a cambiarle la extensión para ver los PDF, y al volver a guardarlo en Garlopa la carpeta se perdía. El ZIP lo abre cualquier PC; el proyecto va al lado, como un archivo más, y abre en Garlopa como siempre (con su historial de versiones). El formato `.garlopa` no cambió.
- **Qué lleva:** `despiece.pdf` y `despiece.csv` (despiece y compras, el mismo informe del panel), `planos.pdf` (con la configuración de planos del proyecto, la misma que el diálogo de planos), `cortes.pdf` (si hay placas o tablas), `armado.pdf` (si hay pasos), `simulacion.pdf` y `simulacion.csv` (flexión, vuelco, uniones y choques, con el aviso de que son orientativos) y `<proyecto>.garlopa`. El `.garlopa` va sin miniatura (pide una captura del visor; PENDIENTES).
- **Simulación:** se usan los resultados del simulador de la app, que calcula solo en un hilo. Si todavía está calculando el modelo de ahora, no se exporta y se avisa que se espere unos segundos (así los resultados nunca son de un modelo viejo). El cálculo de una corrida quedó en una función (`simulador::calcular`) para poder probarlo sin hilo.
- **Los PDF se arman en un hilo** (planos y cortes con CSG tardan con muchas piezas); los textos que necesitan el documento (nombres, uniones) se arman antes, en la interfaz.
- **Test:** el bajo mesada con 20 kg en el estante: el ZIP lleva los seis documentos esperados (sin armado, porque no tiene pasos) más el proyecto, que abre, y cada letra de la simulación está en la fuente del PDF (para mirarlo: `GARLOPA_PAQUETE=ruta.zip cargo test paquete_de_un_bajo_mesada`).

## 2026-12-11 · Referencias OBJ y STL para calcar (Fase 8, entrega 6)
**Qué:** Archivo → Referencias para calcar (OBJ, STL)…: importar una malla que se ve en el visor y a cuyos vértices se pegan los snaps (`exportar::importar`, `nucleo::referencia`, `ventana_referencias.rs`).
- **Lector propio, sin dependencias:** OBJ (solo `v` y `f`, caras de más lados en abanico, índices negativos y con `/`) y STL binario y de texto. Son formatos simples y públicos; un crate más pesaría más que el código. Binario se reconoce por el tamaño (84 + 50 × triángulos), porque hay binarios que empiezan con «solid».
- **Unidades y orientación las confirma el usuario:** OBJ y STL no traen unidades. Se propone metros si el lado mayor es menor que 10 (ningún mueble mide 10 mm) y mm si no, con la medida que va a quedar a la vista. Y hacia arriba marcado de entrada en OBJ (Blender, Fusion) y no en STL (impresión 3D); Y pasa a Z y Z a −Y, como importa SketchUp.
- **Modelo:** `Proyecto::referencias` (nombre, esquina, visible) con la malla en un `Arc`: copiar el proyecto para deshacer o para un hilo no copia los triángulos. Un comando, `CambiarReferencias`, reemplaza la lista (agregar, ver u ocultar, mover, quitar); mover con los cuadros de X, Y y Z es un solo Ctrl+Z al soltar. La malla no va en `proyecto.json` sino en `referencias/NNN.stl` (STL binario en mm) dentro del `.garlopa`: es un agregado al ZIP, el formato sigue en 10. Una malla que falta o está dañada se deja afuera y el proyecto abre igual.
- **No es diseño:** no entra en el despiece, los planos, los cortes, la simulación ni la entrega, y no se elige con el mouse. Restaurar una versión deja las referencias de ahora (las versiones no guardan mallas).
- **Visor:** cada triángulo de las dos caras (el archivo no garantiza el sentido de los vértices), gris azulado, sin aristas. Por eso el tope es de 300.000 triángulos (unos 360 bytes por triángulo en el visor; la PC de referencia tiene 4 GB): más que eso pide simplificarla antes.
- **Snaps:** los vértices (sin repetir) cuentan como puntos finales, con la misma regla de que una pieza no los tape.

## 2026-12-11 · Flatpak (Fase 8, empaquetado) (descartada el mismo día: ver «Linux: `.deb` y AppImage»)
**Qué:** el manifiesto y el metainfo del Flatpak en `empaquetado/flatpak/` y dos trabajos más en `release.yml` (fuentes de Cargo y el `.flatpak`, que se suma a la Release junto al `.exe` y el `.deb`). El `.exe` y el `.deb` ya estaban desde la 0.1 (cargo-packager 0.11.8); se volvió a armar el `.exe` en Windows y anduvo.
- **Id provisorio:** `io.github.camilolamarque2014_maker.Garlopa` (la forma que pide Flathub para un repositorio de GitHub, con el guion del usuario pasado a guion bajo). Como el nombre todavía es provisorio, el id también: se fija antes de mandarlo a Flathub, donde no se puede cambiar.
- **Sin red al compilar:** Flathub compila sin internet, y manifold-csg-sys clona Manifold (y Manifold baja Clipper2) al compilar. En el manifiesto, Manifold v3.5.5 y Clipper2 (el commit que pide esa versión de Manifold) son fuentes `git` fijadas por commit y se compilan antes, con las mismas opciones del crate (estáticas, enlaces C, secciones 2D, sin TBB); el crate las toma de `/app/lib` con `MANIFOLD_CSG_LIB_DIR` y `MANIFOLD_CSG_LIB_KIND=static`, que el propio crate ofrece para builds sin red. Las dependencias de Rust van en `cargo-sources.json` (flatpak-cargo-generator); el CI lo genera en cada corrida en un trabajo aparte (el contenedor del Flatpak no trae pip).
- **Permisos mínimos:** Wayland (X11 solo de respaldo), `ipc` y la placa de video (`--device=dri`). Sin red ni carpetas: Abrir y Guardar van por el portal (rfd), y preferencias, biblioteca y recuperación quedan en `~/.var/app/<id>`.
- **Guardar dentro del Flatpak:** un archivo abierto por el portal da permiso solo para ese archivo, no para crear `<archivo>.guardando` al lado. `archivo::guardar` ahora prueba con el temporal y, si no puede crearlo o renombrarlo, escribe directo sobre el archivo (se pierde la protección contra un corte a mitad de guardado solo en ese caso). Se eligió esto en vez de pedir `--filesystem=home`, que Flathub revisa y da acceso de más.
- **Asociación de `.garlopa`:** el `.desktop`, el tipo MIME y los íconos se instalan renombrados con el id (en Flatpak todo lo exportado tiene que llevarlo), y la ventana usa `FLATPAK_ID` como id de Wayland/X11 para que el escritorio la asocie con su ícono.
- **Captura para la ficha:** `GARLOPA_CAPTURA` ahora guarda PNG si la ruta termina en `.png`; la de `empaquetado/flatpak/capturas/principal.png` es la escena de demostración.
- **No probado todavía:** acá no hay Linux; el Flatpak se compila por primera vez en el CI (PENDIENTES).

## 2026-12-11 · Linux: `.deb` y AppImage, sin Flatpak
**Qué:** Camilo decidió no distribuir por Flatpak ni Flathub: publicarlo y mantenerlo ahí suma trabajo que no hace falta (el id definitivo, compilar sin red, el pedido a Flathub, sus revisiones). Windows sigue con el `.exe`; Linux tiene el `.deb` (Ubuntu y derivadas) y un AppImage (cualquier distribución). Los tres salen de cargo-packager y se publican en las Releases de GitHub. Se borraron el manifiesto, el metainfo, la captura y los trabajos de CI del Flatpak, y la ventana volvió a usar el id fijo `garlopa`.
- **AppImage con cargo-packager** (`--formats appimage`): usa linuxdeploy y arma el AppImage con lo mismo que el `.deb` (el `.desktop` de `garlopa.desktop.hbs`, el tipo MIME y los íconos). No hace falta configuración extra. Las bibliotecas de la ventana y la placa de video (Vulkan, GL, X11, Wayland) no van adentro: winit y wgpu las abren en tiempo de ejecución y tienen que ser las del sistema, que conocen el hardware.
- **Se arma en Ubuntu 22.04:** un AppImage pide como mínima la glibc del sistema donde se compiló; con la 22.04 (glibc 2.35) anda en más distribuciones que con la 24.04. El `.deb` se sigue armando en la 24.04, la de la PC de referencia.
- **Lo que el AppImage no hace:** no se instala ni asocia los `.garlopa` (para eso está el `.deb`, o AppImageLauncher), y en las distribuciones recientes pide FUSE 2 (`libfuse2t64` en Ubuntu 24.04). Las instrucciones de la Release y el README lo dicen.
- **Se queda del trabajo del Flatpak:** guardar directo cuando no se puede crear el temporal al lado (sirve también en carpetas de red con permisos raros) y las capturas en PNG (`GARLOPA_CAPTURA=…png`).

## 2026-12-11 · Actualizaciones: aviso al abrir y actualización con un clic
**Qué (pedido de Camilo):** al abrir, la app se fija si hay una versión nueva y muestra un cartel con la versión, la fecha y la lista corta de cambios y arreglos. Con «Actualizar ahora» la baja, la verifica y la instala; también «Más tarde» y «No avisar de esta versión». Se puede buscar a mano (Ayuda → Buscar actualizaciones) y apagar el aviso (Preferencias → Más). Código: `actualizacion.rs` (búsqueda, descarga, instalación) y `ventana_actualizacion.rs` (el cartel).
- **De dónde sale:** cada Release trae `actualizacion.json` (versión, fecha, cambios, y de cada instalador su dirección, tamaño y SHA-256), que arma `empaquetado/datos_actualizacion.py` en el CI. La lista de cambios sale de `CAMBIOS.md`, que se escribe a mano para cada versión (el CI no publica si falta la sección, o si la etiqueta no coincide con `Cargo.toml`; un test lo revisa también). Las líneas que empiezan con `Arreglo:` se muestran aparte, como arreglos.
- **Se lee de `releases/latest/download/actualizacion.json`**, no de la API de GitHub: la API limita a 60 pedidos por hora por IP, y en una escuela todas las PCs salen por la misma. Por eso las Releases dejan de marcarse como «versión de prueba» (prerelease): `latest` no las ve.
- **Cómo instala, según cómo se instaló la app:** con el instalador de Windows (al lado del programa está `uninstall.exe`), corre el instalador nuevo con `/P` (pasivo: solo la barra de progreso) y `/R` (vuelve a abrir la app), opciones de la plantilla NSIS de cargo-packager, y la app se cierra. Con el AppImage (`APPIMAGE`), baja el nuevo al lado, lo renombra encima del actual y lo abre. Con el `.deb` (programa en `/usr`), lo baja a Descargas y explica cómo instalarlo (`sudo apt install`), porque pide la contraseña de administrador, que los alumnos no suelen tener. Compilada a mano, solo avisa y abre la página.
- **Nunca a la fuerza ni con cambios sin guardar:** el botón se desactiva hasta que se guarda, porque la app se cierra para instalar.
- **Verificación:** antes de instalar, el tamaño y el SHA-256 tienen que coincidir con los del JSON (protege de descargas cortadas o cambiadas en el camino). No hay firma propia todavía (PENDIENTES): el JSON y el instalador vienen de la misma Release.
- **Red:** `ureq` 3.6 (HTTP bloqueante y chico, en un hilo aparte) con rustls y `ring` (aws-lc, el que trae por defecto, pide NASM en Windows) y los certificados del sistema (`rustls-platform-verifier`): las redes de escuela que revisan el HTTPS con un certificado propio instalado en las PCs andan igual. Respeta `HTTPS_PROXY`. Sin conexión, la búsqueda automática falla en silencio.
- **Por qué no `cargo-packager-updater`:** usa reqwest (y con él tokio), bastante más pesado, y obliga a firmar con una clave desde el primer día; el formato propio es simple, lleva la lista de cambios que pidió Camilo y se puede sumar la firma después.

## 2026-12-11 · Render con Blender (Cycles) y «Exportar para Blender» (Fase 8, punto 5)
**Qué:** Ver → «Render con Blender (Cycles)…» y Archivo → Exportar → «Escena para Blender…», según la especificación 7.4.1 y la decisión del 2026-12-05 (usar el Blender instalado, no Cycles adentro).
- **Formato:** una carpeta con `escena.json`, `garlopa_blender.py` y `LEEME.txt` (`exportar::blender`). El JSON trae cada pieza con su malla (con los cortes de las uniones) en mm y **en los ejes de la pieza**, más su posición y rotación; los herrajes y tiradores, en coordenadas del modelo. Así las coordenadas de objeto de Blender son las mismas que usa el modo realista y la veta sale orientada igual. En Blender cada objeto lleva escala 0,001: la escena queda en metros.
- **Un solo script** para las dos cosas: Garlopa lo corre con `blender --background --factory-startup --python-exit-code 1 --python garlopa_blender.py -- escena.json render salida.png`, y a mano se abre en Scripting y se ejecuta (busca `escena.json` al lado). `--factory-startup` para que las preferencias o complementos del usuario no cambien el resultado.
- **Madera con nodos:** el mismo dibujo que el sombreador del modo realista (anillos de un tronco con eje paralelo a la veta, deformados con ruido según la figura, poros, variación lenta de tono), con `color_base`, `color_veta`, `escala_veta_mm` y `figura` del catálogo y la semilla de cada pieza. El ruido de Blender no es el mismo que el del sombreador: el dibujo se parece, no es idéntico. Se evita el nodo Mix (cambió entre versiones) y se usan solo nodos que existen igual desde la 3.6: la mezcla se hace con Vector Math.
- **Tableros, piezas sin veta o con color de identificación:** color parejo (el del visor). Herrajes metálicos con `Metallic`.
- **Escena:** piso claro (o solo sombras, con fondo transparente), sol de costado y cielo parejo, y la cámara del visor tal como está (perspectiva con el mismo ángulo vertical, u ortográfica con el mismo alto visible).
- **Placa de video:** el script prueba OptiX, CUDA, HIP, oneAPI y Metal, y si no hay ninguna usa el procesador. Garlopa muestra con qué renderiza, el avance (leyendo «Sample N/M» de Cycles) y el tiempo, y se puede cancelar (mata el proceso).
- **Opciones:** tamaño (HD, Full HD, cuadrada, 4K), calidad (32, 128 o 512 muestras, con eliminación de ruido) y fondo (blanco, gris, transparente). Se recuerdan mientras la app está abierta.
- **Dónde busca Blender:** `GARLOPA_BLENDER`, el PATH y las carpetas de los instaladores (Windows: «Blender Foundation» en Archivos de programa y en AppData, Steam; Linux: snap, Flatpak, /opt). En Linux la carpeta de trabajo va en `~/.cache/garlopa/render`, porque el Blender de Flatpak no ve el /tmp del sistema. Desde el AppImage se le sacan a Blender `LD_LIBRARY_PATH` y las variables de Python, para que no herede las del AppImage.
- **Probado con Blender 5.3.1 (Steam) en Windows 11 con placa NVIDIA:** la mesa de demostración, 1280 × 720 con 16 muestras, en 6 segundos con OptiX. Blender 5 ya no imprime el avance en segundo plano: el script lo pide con el manejador `render_stats` y lo imprime («GARLOPA ESTADO … Sample N/M»). También busca el Blender de Steam en todas sus bibliotecas (`libraryfolders.vdf`).

## 2026-12-11 · Render con Blender: más contraste en la madera
**Qué (pedido de Camilo):** la madera salía lavada (el algarrobo, que es marrón oscuro, se veía salmón) y la veta casi no se leía. Se probaron variantes con Blender 5.3 sobre la mesa de demostración, en algarrobo y en pino, y se eligió:
- **Colores fieles:** «Khronos PBR Neutral» en vez de AgX (el de Blender 4 y 5 por defecto, que aclara y apaga los colores), con el aspecto «Medium High Contrast». Sin Khronos (Blender anterior a la 4.2), «Standard».
- **Menos luz:** sol 2,2 (era 3,5) y cielo 0,45 (era 0,8); la escena estaba sobreexpuesta.
- **Veta más marcada:** la diferencia entre `color_base` y `color_veta` se multiplica por 1,6 (`CONTRASTE_VETA`), con el color sin bajar de 0.
- **Vetas largas:** franjas a lo largo de la fibra, de unos 12 mm de ancho, que el modo realista no tiene. Los anillos (de 2 a 8 mm) quedan más finos que un píxel en una imagen del mueble entero y se funden en un color parejo; las franjas le dan dibujo a la cara a cualquier distancia. También más variación lenta de tono (0,35, era 0,12).

## 2026-12-11 · Linux: íconos con fuente propia y GL antes que lavapipe
Al compilar y abrir la app por primera vez en Linux (WSL, Ubuntu 26.04) aparecieron dos cosas que en Windows no se ven:
- **Íconos como cuadrados.** egui 0.38 no trae fuentes de emojis por defecto: busca 👁, 🔒, 📦 y 🔗 en las del sistema. Windows tiene Segoe UI Emoji; una Ubuntu sin fuente de emojis muestra «▯». Se activa `monochrome_emoji_fonts` en egui (Noto Emoji y emoji-icon-font, unos 740 KB más): los íconos vienen con la app, se ven iguales en todos lados y toman el color que les pone la interfaz.
- **La grilla como bloques grises.** Sin placa de video accesible (WSL, máquina virtual, Linux sin driver) wgpu elige lavapipe, el Vulkan por software de Mesa, que dibuja mal las líneas. El GL por software de Mesa (llvmpipe) las dibuja bien. `crates/app/src/adaptador.rs` elige el adaptador como wgpu en alto rendimiento (dedicada, integrada, virtual) pero, entre los que dibujan con el procesador, deja Vulkan último. En la PC de desarrollo sigue eligiendo la RTX 2060 por Vulkan.

También en el CI (`release.yml`): el `.deb` se arma en ubuntu-24.04 y no en ubuntu-latest (que va a pasar a 26.04 y subiría la glibc mínima), y el AppRun que usa cargo-packager 0.11.8 se baja antes con permisos 0755, porque el appimagetool de noviembre de 2026 rechaza el 0744 que deja cargo-packager.

## 2026-12-11 · Plantillas de macizo (Fase 7)
**Qué:** las ocho plantillas de macizo (mesa, banco, taburete, silla simple, mesa de luz, biblioteca, escalera de tres peldaños y caja con tapa) se arman en `nucleo::plantillas::macizo`, con las uniones de `data/ensambles.json`:
- Patas con caja y espiga ciega a la tapa o al asiento, y faldones y travesaños con caja y espiga a las patas. La espiga tiene un tercio del espesor (Fairham). La caja llega a 7/8 del ancho de la pieza que la recibe, menos la holgura del fondo (Fairham, Caspar). Cuando dos faldones entran a la misma altura por caras vecinas de una pata, la espiga se acorta para que las cajas no se crucen (criterio del proyecto).
- El faldón baja 12,7 mm (½", el mínimo de Caspar entre la punta y el diente) de la punta de la pata, porque el diente no se dibuja. Decidido con Camilo. Por eso la tapa no apoya en los faldones sino en las patas, cada una con su espiga.
- Biblioteca: base y techo en rebaje, estantes en ranura, a un tercio del espesor (Rodriguez). El fondo va atornillado y lleva un anclaje arriba.
- Caja: uniones de dedos en las esquinas, el fondo en un rebaje y la tapa apoyada (no hay datos de bisagras para una caja así).
- Mesa de luz: cajones embutidos entre las patas, con correderas. Un taco pegado al faldón lleva la guía hasta la cara de adentro de la pata. El costado del cajón cubre la corredera desde la pata y no más, así la guía es la cara más grande y lo que se mueve es el cajón.
- Uniones a tope (travesaño central del banco, costados del cajón): tarugos si hay uno para ese espesor; si no, encolado. Los peldaños van atornillados, porque pegados la veta cruzaría la de la zanca en toda la pedada.
- Silla y escalera son versiones simplificadas (decidido con Camilo): asiento horizontal, y zancas de tres tablas paradas. Lo que falta está en PENDIENTES.

Los anclajes de las plantillas ahora se dan desde la esquina de la caja, en los ejes del mundo, y se pasan a los ejes de la pieza al armar. Antes se daban en los ejes de la pieza, que `Pieza::desde_caja` ordena por medida.

**Por qué:** las medidas que no tienen fuente (espesores, retiros, vuelos) quedan sin valor para que las escriba el usuario, como en las de placa. Las que son una forma de armar y no un dato (alto y altura de los travesaños, altura del estante) llevan un valor con la nota «No es un dato técnico: es un punto de partida…».

## 2026-12-11 · El nombre queda: Garlopa
**Qué:** «Garlopa» deja de ser un nombre provisorio. El identificador del paquete sigue siendo `io.github.garlopa` (`crates/app/Cargo.toml`).

**Por qué:** lo decidió Camilo. El identificador no se cambia porque las instalaciones de la 0.1.0 lo usan para actualizarse y para abrir los `.garlopa`. Como no se publica en Flathub, no hace falta que coincida con la cuenta de GitHub.

## 2026-12-11 · Ícono: el logo de Garlopa
**Qué:** el ícono provisorio (dibujado con Pillow) se reemplaza por el logo que diseñó Camilo: un cepillo de carpintero blanco sobre un cuadrado redondeado negro. El original venía de un calco automático de Illustrator (Image Trace), con un cuadrado blanco en el borde del lienzo y contornos blancos que se veían en fondos oscuros. Se guarda limpio, solo con las formas negras y blancas, en `empaquetado/icono/garlopa.svg`. `generar_icono.py` arma desde ahí los PNG (16 a 512 px) y el ICO (16 a 256 px).

**Por qué:** el SVG lo dibuja Chrome o Edge sin ventana, cada tamaño por separado, y el script escribe los PNG y el ICO con la biblioteca estándar de Python. Así no hace falta instalar Pillow ni un conversor de SVG, y a 16 px queda más nítido que achicar una imagen grande. En el ICO, el de 256 px va en PNG y los demás en BMP de 32 bits, como los guarda Windows.
