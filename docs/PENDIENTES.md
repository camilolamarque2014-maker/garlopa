# Pendientes

Cosas vistas mientras se trabajaba en otra fase. Cada una dice de dónde salió y a qué fase corresponde.

## Para la primera versión usable

Lo que falta para repartirla en la escuela (anotado el 2026-12-11, con las fases 0 a 8 hechas). En orden:

1. ~~**Plantillas de macizo.**~~ Hecho el 2026-12-11: las ocho se arman (`nucleo::plantillas::macizo`) y entran sin avisos. Quedan versiones simplificadas (ver «Plantillas de macizo: lo que falta», más abajo).
2. ~~**Compilar para Linux**~~ Hecho el 2026-12-11 en WSL (Ubuntu 26.04): clippy y los tests pasan, y el `.deb` y el AppImage se arman, se instalan y abren (con WSLg, por software). Ese `.deb` pide la glibc de la 26.04, así que no sirve para repartir: el de las PCs de la escuela lo arma el CI en ubuntu-24.04. Falta abrirlos en una Ubuntu 24.04 de verdad (punto 4).
3. **Publicar la 0.2.0 y probar la actualización de punta a punta.** Instalar la 0.1.0 (`version_vieja\garlopa_0.1.0_x64-setup.exe`), publicar main y la etiqueta `v0.2.0`, y ver que avise, baje, instale y vuelva a abrir (ver «Actualizaciones: lo que falta»).
4. **Probarla en las PCs de la escuela.** Una PC vieja con Windows 11 y una con Ubuntu 24.04: instalar, abrir un `.garlopa` con doble clic, desinstalar, medir los FPS con muchas piezas (F12) y probar el respaldo GL en una placa vieja (ver «Instaladores: probarlos en las PCs de la escuela» y «Medir con ~500 piezas en una PC de referencia real»).
5. **Nombre y logo definitivos.** «Garlopa» es provisorio, y también el id `io.github.garlopa`. Conviene decidirlos antes de repartirla mucho: cambiarlos después complica las actualizaciones y la asociación de los `.garlopa`. El logo lo diseña Camilo (ver «Logo definitivo»).
6. **Firmar el instalador (opcional).** Sin firma, Windows muestra «editor desconocido» la primera vez. Cuesta un certificado. Mientras tanto, el README explica cómo pasar el aviso («Más información» → «Ejecutar de todas formas»); falta decirlo también en `docs/MANUAL.md`.
7. **Probar el render con Blender en otras versiones** (3.6 y 4.x) y desde el AppImage (ver «Render con Blender: probarlo»).

El resto de esta lista son mejoras: no impiden usarla.

- **Tamaño de la ventana en Linux** (Fase 8). En WSLg la ventana abre en 640 × 480 aunque la app pide 1280 × 800. Ver si pasa también en una Ubuntu de verdad (GNOME en Wayland y en X11).
- **Primer arranque en WSLg** (Fase 8). La primera vez que se abrió la app en esa Ubuntu, se cerró con «Broken pipe» antes de dibujar; las seis veces siguientes anduvo. Parece el compositor de WSLg arrancando; anotarlo si aparece en otro lado.

## Interfaz
- **Mensaje de error al arrancar con GL** (Fase 0 → más adelante). El cuadro de error ya existe (también en Windows), pero si el que falló ya era GL, el mensaje no debería sugerir `WGPU_BACKEND=gl`. El cuadro no se probó en Windows (no hubo cómo hacer fallar la placa).
- **Íconos en la barra de herramientas** (Fase 0 → Fase 1). Por ahora las vistas usan rótulos cortos (Iso, Su, Fr…) con tooltip.

- **Plano de sección: lo que falta** (Fase 6, entrega 5 → más adelante). Solo perpendicular a los ejes del modelo, uno a la vez, y no se guarda en el archivo. La parte rayada de una pieza cortada no se puede elegir con el mouse (se elige por sus caras visibles), y los snaps pueden engancharse en lo sacado. No se dibuja el contorno del plano. Los planos PDF no tienen cortes (vista en corte con rayado normalizado: ver junto con IRAM).
- **Espejo con un plano cualquiera** (Fase 6, entrega 5 → más adelante). Hoy el plano es perpendicular a un eje, por el centro de lo elegido o pegado al lado. AutoCAD pide dos puntos de la línea de simetría; SketchUp escala por −1 desde un punto. También falta espejar un componente entero (haría falta un marco con reflejo).
- **Línea de comandos: coordenadas absolutas y polares** (Fase 6, entrega 1 → más adelante). Solo está `@x,y,z` relativa. AutoCAD también acepta `x,y,z` absoluta (con la entrada dinámica apagada) y `@100<45` polar.
- **Orbitar (O) y Paneo (H) como herramientas** (Fase 6, entrega 1 → más adelante). ESPECIFICACION 2.4 los lista en el perfil Moderno, pero hoy la órbita y el paneo son con el botón del medio y no hay herramienta para hacerlo con el botón izquierdo. Cuando existan, sumarlas a `atajos::Accion`.
- **Íconos para Seleccionar y Pieza nueva** (Fase 1 → Fase 6). Por ahora son botones con texto.
- **Color de identificación libre** (Fase 6, entrega 3 → más adelante). Hoy se elige entre 8 colores fijos (un clic, un paso de deshacer). Un selector libre necesita juntar el arrastre en un solo comando.
- **Etiquetas en el despiece y los planos** (Fase 6, entrega 3 → más adelante). Las piezas de una etiqueta apagada no se ven ni se exportan a STL/OBJ (como las ocultas), pero el despiece las sigue contando. Ver si conviene filtrar el despiece o los planos por etiqueta.
- **Preferencias: precisión de las medidas** (Fase 6, entrega 3 → más adelante). La caja de medidas y las cotas muestran hasta décimas de mm, fijo. Ver si hace falta elegirlo.

- **Editor completo de materiales propios** (Fase 1 → Fase 6). Hoy se cambian nombre, color, densidad y notas. Faltan los datos mecánicos, la veta para el shader, e importar y exportar un material suelto.
- **Instaladores: lo que falta** (0.1 → Fase 8). Firmar el `.exe` (sin firma, Windows avisa «editor desconocido» y SmartScreen lo frena la primera vez). Probar el `.deb` en una Ubuntu 24.04 limpia y el `.exe` en una PC vieja con Windows 11 (incluido el respaldo GL). El id provisorio `io.github.garlopa` se cambia con el nombre definitivo.
- **Logo definitivo** (Fase 1 → Fase 8). Camilo lo diseña. Formato pedido: **SVG cuadrado** (lienzo de 512 × 512 o 1024 × 1024), con los textos pasados a curvas, sin imágenes incrustadas y con fondo transparente donde no haya dibujo. Si el diseño tiene detalles finos, conviene una versión simplificada para 16 a 32 px. De ahí se generan los PNG (Linux y Flathub) y el ICO (Windows) con los mismos nombres de `empaquetado/icono`.
- **Miniatura del proyecto en el explorador de archivos** (Fase 1 → Fase 8). El `.garlopa` ya trae `miniatura.png`; un "thumbnailer" de GNOME (y un manejador de vistas previas en Windows) podría mostrarla en lugar del ícono.

## Modelado
- **Habitación: lo que falta** (Fase 6, entrega 4 → más adelante). Solo rectangular y alineada con los ejes. Las puertas y ventanas son huecos (sin marco, hoja ni vidrio). No hay snaps a las paredes. No va al STL/OBJ (para Blender estaría bueno). Las paredes pueden tapar la vista (por ejemplo, el fondo desde la vista posterior): ver si conviene esconder sola la pared que queda entre la cámara y el mueble, como en otros programas.
- **Inferencia perpendicular a una arista** (Fase 1 → Fase 6). Ya están las de eje y paralela. La perpendicular en 3D es un plano, no una recta: hace falta decidir sobre qué plano se infiere.
- **Inferencias desde puntos** (Fase 1 → Fase 6). En SketchUp, al pasar por una esquina queda "recordada" y aparece una línea punteada cuando el mouse se alinea con ella en un eje. Hoy solo se infiere desde el punto de partida.
- **Grupos adentro de grupos** (Fase 1 → Fase 6). Por ahora los grupos son planos: no se puede agrupar algo que ya está en un grupo.
- **Copiar adentro de un componente** (Fase 1 → Fase 6). Hoy se bloquea con un aviso. Crear, borrar, mover y rotar adentro de un componente sí se propagan a todas las copias.
- **Encastre con piezas giradas** (Fase 1 → Fase 6). El encastre magnético usa las cajas alineadas a los ejes: es exacto para piezas derechas y aproximado para piezas giradas en ángulos raros.
- **Ctrl alterna copiar aunque sea parte de otro atajo** (Fase 1 → Fase 6). Con Mover activo, Ctrl+Z también cambia mover/copiar. Mejor alternar solo si se suelta Ctrl sin haber tocado otra tecla.
- **Marco del grupo abierto** (Fase 1 → Fase 6). SketchUp dibuja una caja punteada alrededor del grupo que se edita; acá solo se atenúa lo de afuera.
- **Índice espacial para snaps y picking** (Fase 1 → Fase 6). Hoy se recorren todas las piezas: 0,44 ms por búsqueda con 500 piezas en la PC de desarrollo. Medir en la PC de referencia antes de agregar un BVH.
- **Selección por rectángulo con piezas que cruzan la cámara** (Fase 1, sin fase asignada). Hoy una pieza con alguna esquina detrás de la cámara no se selecciona por rectángulo. Haría falta recortar las aristas contra el plano cercano.
- **Fracciones de pulgada en la caja de medidas** (Fase 1 → Fase 6). Hoy `3/4"` no se entiende (se confunde con `/4`). Hace falta para escribir espesores de tabla.
- **Precisión del redondeo del mouse configurable** (Fase 1 → Fase 6). Hoy es 1 mm fijo.

## Visor y cámara
- **Orbitar alrededor del punto bajo el cursor** (Fase 0 → Fase 1). Como SketchUp. Necesita picking contra las piezas; `Camara::orbitar` ya admite cualquier centro.
- **Doble clic con el botón del medio para centrar la vista en ese punto** (Fase 0 → Fase 1). Como SketchUp; también necesita picking.
- **Luz del modo técnico** (Fase 1 → Fase 6). Las caras de arriba de las piezas quedan algo oscuras con la luz actual; revisar junto con el modo realista.
- **Líneas más gruesas para ejes y selección** (Fase 0 → Fase 6). wgpu solo dibuja líneas de 1 píxel; en pantallas de alta densidad se ven finas. Haría falta dibujarlas como rectángulos.

## Rendimiento y compatibilidad
- **Medir el modo realista en la PC de referencia** (Fase 6, entrega 2). En la PC de desarrollo (RTX 2060, release, calidad alta) los dos modos llegan al tope del monitor (180 FPS) con 500 piezas lisas y con 550 piezas con agujeros (346.400 triángulos); el render tarda lo mismo en CPU (0,1 a 0,4 ms). Falta medir el costo en la placa de una Intel UHD 620: si no llega a 60 FPS en realista, bajar la calidad por defecto a «baja» o simplificar el ruido de la veta.
- **Veta de lejos** (Fase 6, entrega 2). La veta se calcula en cada píxel sin filtrar: de muy lejos, los anillos finos pueden hacer un poco de muaré. Si molesta, atenuarla con la distancia (con `fwidth` del anillo).
- **Oclusión ambiental** (Fase 6, entrega 2 → más adelante). ESPECIFICACION 2.5 la pone como opcional; no está.
- **La calidad no cambia el antialiasing** (Fase 6, entrega 2 → entrega 3, Preferencias). ESPECIFICACION 10 dice que la calidad afecta el modo realista, el antialiasing y las sombras; hoy cambia solo las sombras. El MSAA se elige al crear el renderer.
- **Rearmar la geometría más rápido cuando cambia el modelo** (Fase 2 → cuando se mida en la PC de referencia). Elegir y resaltar ya no rearman nada (tabla de colores en la GPU), pero cualquier cambio del modelo rearma y sube toda la geometría: con 500 piezas agujereadas tarda 27 ms en release en la PC de desarrollo. Se nota una vez por comando, no al mover el mouse. Si en la PC de referencia molesta: guardar en la caché los vértices con sus normales ya calculadas, y rearmar solo las piezas que cambiaron (un buffer por grupo de piezas).
- **Probar el respaldo GL en una máquina que lo abra** (Fase 2 → Fase 8). En la PC de desarrollo (Wayland) wgpu no ofrece GL para la ventana, ni con XWayland. El sombreador nuevo (tabla de colores leída en el sombreador de vértices) se tradujo con naga a GLSL ES 3.0 sin errores, pero no se vio andando. Probarlo en Windows con `WGPU_BACKEND=gl` o en una PC vieja.
- **Validaciones en un hilo aparte si crecen** (Fase 2 → Fase 6). Hoy se recalculan en el hilo de la interfaz cuando cambia el modelo: 4,9 ms con 1400 uniones en la PC de desarrollo. Medir en la PC de referencia.
- **Medir con ~500 piezas en una PC de referencia real** (Fase 0 → Fase 6). La PC de desarrollo tiene una RTX 2060, así que sus números no representan una Intel UHD 620.
- **GL con el driver de NVIDIA** (Fase 0, sin fase asignada). wgpu en modo GL no encuentra una superficie compatible con el EGL de NVIDIA (ver DECISIONES.md). No afecta a las placas Intel/AMD con Mesa. Revisar cuando se actualice wgpu.

## Geometría
- **Probar la feature `parallel` de Manifold (TBB)** (Fase 0 → Fase 6). Hoy está apagada para no compilar ni empaquetar TBB. Medir si acelera los ensambles de piezas con muchos agujeros antes de prenderla.
- **Uniones con piezas giradas en ángulos raros** (Fase 2 → Fase 6). La detección de contacto pide caras enfrentadas y bordes paralelos o perpendiculares.
- **Datos que faltan en herrajes.json** (Fase 2 → cuando aparezca la fuente). Diámetro de raíz y pre-agujero en mm de los tornillos fresados, diámetro de la cabeza para el avellanado, profundidad del agujero de sistema 32 (hoy, lo que entra el perno: 8 mm), distancia mínima de un tarugo al canto, separación máxima entre tarugos, diámetro del piloto del tornillo oculto (hoy no se dibuja) y largo del agujero del canto del minifix (hoy, hasta el centro de la excéntrica). El detalle está en `docs/FUENTES_HERRAJES.md`.
- **Datos que faltan para bisagras y correderas** (Fase 2 → cuando aparezca la fuente):
  - profundidad de los agujeros de fijación de la cazoleta (no se dibujan);
  - retiro de la base en puertas interiores (hoy, los 37 mm de la superpuesta, con aviso en el panel);
  - distancia de las bisagras de las puntas a los extremos de la puerta (hoy, 100 mm, criterio del proyecto);
  - posición de los agujeros de la corredera en el costado del cajón (no se dibujan);
  - altura de la corredera en el costado (hoy, al medio).
- **Ancho máximo de un encolado a veta cruzada** (Fase 2 → cuando aparezca la fuente). Hoy es un criterio del proyecto (150 mm). Se podría calcular con la contracción del catálogo y un cambio de humedad, si hay una fuente para ese cambio.
- **Distancia mínima de la caja al extremo** (Fase 2 → cuando aparezca la fuente). `ensambles.json` la tiene en `null`: hoy solo se avisa si la caja llega a la punta.
- **Placas de bisagra de otra altura** (Fase 2 → Fase 6). El codo y la cota C se calculan con la placa 0; Blum también tiene placas de 3 y 9 mm.
- **Rebaje desde un contacto a tope en L** (Fase 2 → Fase 6). `ensambles.json` dice que el rebaje también sirve en L; hoy hay que meter una pieza en la otra. Se podría ofrecer correr la pieza y cortar el rebaje en un paso.
- **Caja y espiga acuñada y con hombros** (Fase 2 → Fase 6). La especificación las lista; `ensambles.json` tiene la acuñada (`caja_espiga_acunada`), pero no hay unión que la corte. Falta modelar las cuñas y los hombros de la espiga.
- **Ranura de la galleta en arco** (Fase 2 → Fase 6). Hoy se corta como una caja; la galletera deja un arco. Hace falta el diámetro de la fresa con fuente (Lamello).
- **Cola de milano con colas desparejas o a mano** (Fase 2 → Fase 6). Hoy se reparten parejas; en el taller a veces se hacen más angostas o con los pines de las puntas más anchos.
- **Inglete en ángulos que no son rectos** (Fase 2 → Fase 6). El corte va en la diagonal del cruce, así que solo sale a 45° cuando las piezas son del mismo espesor y forman 90°.
- **Los herrajes no acompañan el arrastre** (Fase 2 → Fase 6). Mientras se mueve una pieza con Mover, sus agujeros la siguen pero sus herrajes se ocultan hasta soltarla.

## Despiece y planos
- **Tornillos de fijación de bisagras, correderas y placas** (Fase 3 → Fase 6). La lista de compras no los cuenta (las uniones no los modelan); la nota lo dice.
- **Aprovechar el ancho sobrante del macizo** (Fase 3 → Fase 8, optimizador). Hoy cada pieza va en la tabla más angosta que la contiene; dos listones angostos podrían salir de una tabla ancha.
- **Ranura ciega con nombre propio** (Fase 3 → Fase 6). Una ranura que no llega de punta a punta (el fondo en el techo, por ejemplo) sale en el despiece como «caja».
- **Cotas al copiar piezas** (Fase 3 → más adelante). Copiar piezas no copia sus cotas, y el desplazamiento de una cota no gira con la pieza.
- **Puntos guía de la Cinta** (Fase 3 → más adelante). En SketchUp, la Cinta desde un punto deja un punto guía; acá desde un punto solo mide.
- **Cotas angulares, radiales y de texto libre** (Fase 3 → más adelante). Por ahora solo hay cotas lineales alineadas.
- **Herrajes en los planos** (Fase 3 → Fase 6). Las vistas dibujan las piezas con sus agujeros, pero no los tarugos, minifix, bisagras ni correderas.
- **Cotas en las otras vistas** (Fase 3 → más adelante). Las automáticas van solo en el frente y la lateral, y las del usuario en frente, planta o lateral; no hay cotas en la isométrica.
- **Planos más rápidos con muchas piezas** (Fase 3 → Fase 8). Con 550 piezas tardan 4,7 s en la PC de desarrollo (en un hilo aparte). Se podrían calcular las vistas en paralelo y reusar las mallas cortadas de la caché del visor.
- **Coordenadas muy juntas en la lámina de pieza** (Fase 3 → más adelante). Con agujeros a pocos milímetros (los de una bisagra al lado de los de una corredera) las cifras se corren con un quiebre y quedan apretadas. Se podría pasar a una lámina más grande o a una tabla de coordenadas.
- **Pieza en espejo en la lámina** (Fase 3 → más adelante). Se dibuja la primera pieza de la fila y la nota dice cuántas van en espejo; no hay una lámina de la otra mano.
- **Probar los DXF en otros programas** (Fase 3). Se probaron volviéndolos a leer con el mismo crate; falta abrirlos en LibreCAD y en el CAD de la escuela.

- **Elegir una carga en el visor** (Fase 4 → Fase 6). Las cargas se cambian y se borran desde el panel Simulación; en el visor solo se dibujan, encima de todo (no se esconden detrás de las puertas).
- **Presets sin dato** (Fase 4 → más adelante). Vajilla, ropa doblada y televisor quedaron en `null` en `data/simulacion.json` (no hubo una fuente seria); el panel los muestra «sin dato» y la herramienta pide los kg a mano. Tampoco hay fuente para el empotramiento de una ranura encolada: se calcula como apoyo simple.
- **Teñido del resto de las piezas con el semáforo** (Fase 4, entrega 2). El plan decía pintar apenas el resto de las piezas con el color del semáforo; no se hizo. Ahora, con el vuelco, «Ver simulación» muestra el modelo en rayos X. Preguntarle a Camilo si lo quiere.
- **Vuelco: lo que no se simula** (Fase 4 → Fase 5 o más adelante). La masa de los herrajes (no hay datos con fuente), el taco de 10,9 mm bajo las patas de atrás del ensayo ASTM, la carga de ropa de los cajones (136 kg/m³ de volumen, el ensayo 9.2.1), las puertas rebatibles y la extracción parcial de correderas que no son de extracción total. El frente del mueble se supone hacia −Y (la vista Frontal).
- **Anclajes en el visor** (Fase 4 → Fase 6). Se dibujan solo con «Ver simulación»; no se pueden elegir ni mover con el mouse (se sacan desde el panel).
- **Escenarios de vuelco en el archivo** (más adelante). Hoy son un ajuste del panel y no se guardan con el proyecto.
- **Bisagras y correderas, forma** (Fase 5 → más adelante). El dibujo es esquemático, con proporciones del proyecto y no del fabricante. Con la puerta abierta, el brazo se estira de la cazoleta a la base en vez de seguir el mecanismo real. En la vista de vuelco (fantasmas), los herrajes de lo abierto no se dibujan.
- **Agujeros de los tiradores** (Fase 5 → Fase 6). El tirador se dibuja y se compra, pero sus agujeros no se cortan en la pieza ni salen en los planos.
- **Tiradores sobre la cara** (Fase 5 → más adelante). No se avisa si un tirador queda fuera de la cara de su pieza.
- **Choques: lo que falta** (Fase 5 → Fase 6). Otros muebles como objetos aparte (las paredes y el zócalo de la habitación ya chocan). Los herrajes no chocan (bisagras y correderas quedan dentro del mueble). Las formas son cajas: un tirador de barra choca como su caja entera, no como la barra y las patas.
- **Uniones: capacidades de corte** (Fase 5 → datos). Tarugos, minifix, confirmat, tornillo oculto, galletas y ensambles no tienen un dato con fuente de cuánto aguantan al corte (el peso de un estante): dicen «sin dato». Para los tornillos en madera maciza alcanza con sumar al catálogo si cada madera es latifoliada o conífera (Wood Handbook, tabla 8-4) y usar `fijaciones.tornillo_lateral`. Para tableros, buscar ensayos de corte.
- **Uniones: momento y extracción** (más adelante). Hay datos de extracción y de momento de tarugos, minifix y confirmat, pero ninguna fuerza los pide todavía: harían falta las fuerzas de un mueble que se deforma de costado (racking) o de una pieza colgada.
- **Uniones: peso de los tiradores y las bisagras de Blum por alto** (más adelante). Los tiradores no se pesan (sin dato de masa). La tabla de Blum también limita el alto de la puerta para cada cantidad de bisagras; hoy solo se mira el peso.
- **Animación del vuelco** (Fase 5 → más adelante). Mientras cae no se dibujan los herrajes, y un cajón abierto puede atravesar el piso (no choca con él, a propósito: ver DECISIONES). No se ve el piso ni el taco del ensayo ASTM.
- **Probar en el menú Herramientas** (Fase 5). Está en la barra y con la tecla A, pero falta en el menú Herramientas, al lado de las demás.
- **Probar con una medida** (Fase 5). La caja de medidas no sirve en Probar (por ejemplo, escribir «45» para abrir una puerta a 45°).

## Plantillas
- **Vista previa en 3D** (Fase 7 → más adelante). La del asistente es un dibujo de aristas en isométrica, fijo. Se podría girar con el mouse, o mostrar el mueble con el renderer.
- **Estante del bajo mesada** (Fase 7). Con la carga del ensayo EN 16121 el estante de 764 mm en melamina de 18 da rojo. Se podría proponer en la plantilla un estante más grueso o un apoyo al medio cuando la luz pasa de cierto largo, si se encuentra una fuente para ese largo.
- **Ranura del fondo** (Fase 7 → datos). Sin fuente para la profundidad de la ranura ni para el retiro desde atrás (también en `ensambles.json` → `ranura_fondo`). Si aparece una, pasarla como valor por defecto (el fondo seguiría atornillado si se dejan vacías).
- **Barral del placard** (Fase 7 → datos). No hay un herraje de barral (tubo y soportes) en `herrajes.json`: el placard no lo dibuja, solo usa su altura para ubicar el maletero.
- **Rack TV abierto o con puertas rebatibles** (más adelante). La descripción habla de «puertas o hueco abierto»; hoy siempre lleva puertas de abrir (con divisiones si hacen falta).
- **Clavos para fondos** (más adelante). La especificación menciona clavos de tapicería para fondos; no hay un tipo de unión de clavos. Hoy el fondo va con tornillos.

## Distribución
- **Actualizaciones: lo que falta** (Fase 8). El aviso y la instalación ya están (ver DECISIONES, «Actualizaciones»). Falta: (1) probarlo de punta a punta con dos versiones publicadas (instalar la 0.1.0 con el `.exe`, publicar una 0.1.1 y ver que avise, baje, instale y vuelva a abrir), y lo mismo con el AppImage y el `.deb` en Ubuntu; (2) firmar las descargas (por ejemplo con minisign: la clave privada como secreto de GitHub y la pública dentro de la app), para que ni siquiera alguien que entre a la cuenta de GitHub pueda publicar un instalador falso; hoy se verifica con SHA-256, que protege de descargas cortadas o cambiadas en el camino pero viene de la misma Release; (3) que el `.deb` se actualice solo (un repositorio apt propio). Para probar el cartel sin publicar: `GARLOPA_ACTUALIZACION=ruta/actualizacion.json` (ver `actualizacion.rs`).
- **Biblioteca: lo que falta** (Fase 7, entrega 3 → más adelante). Hoy es un submenú con los nombres. Un panel con miniaturas (el `.garlopa` ya puede llevar `miniatura.png`; se guarda sin), carpetas o categorías, y renombrar o borrar desde la app (hoy se hace en la carpeta). Tampoco hay componentes vinculados entre proyectos: lo insertado es una copia.
- **Optimizador de placas: lo que falta** (Fase 8, entrega 1 → más adelante). Refilado del borde de la placa (sin dato con fuente), elegir la medida de placa cuando el tablero viene en varias (hoy, la primera), retazos propios para aprovechar, y el orden de los cortes numerado. También se podría mostrar el diagrama en la app, no solo en PDF.
- **Instrucciones de armado: lo que falta** (Fase 8, entrega 3 → más adelante). Dibujar los herrajes en la vista explosionada (tarugos, minifix, bisagras) y elegirlos sueltos en un paso; vista previa de la imagen dentro de la app (hoy solo en el PDF); elegir el ángulo de la vista por paso; numerar las piezas en la imagen. Las medidas de los tornillos en la descripción de las uniones salen con punto decimal (3.5 × 30): pasar a coma junto con el panel Herrajes.
- **Historial de versiones: lo que falta** (Fase 8, entrega 4 → más adelante). Mostrar las fechas en hora local (hoy en UTC, como en Datos del proyecto); comparar dos versiones (qué piezas cambiaron); miniatura por versión; que la cantidad de automáticas sea una preferencia; abrir una versión como proyecto aparte sin reemplazar el actual.
- **Entrega en ZIP: lo que falta** (Fase 8, entrega 5 → más adelante). Miniatura en el `.garlopa` de la entrega (hoy solo al guardar); elegir qué documentos van; las láminas de la habitación si las hay.
- **Referencias OBJ/STL: lo que falta** (Fase 8, entrega 6 → más adelante). Snaps a las aristas y las caras de la referencia (hoy solo a sus vértices); moverla y rotarla con las herramientas Mover y Rotar en el visor; transparencia o modo rayos X propio; leer los grupos y materiales del OBJ; importar en un hilo los archivos grandes (hoy se leen en la interfaz).
- **Instaladores: probarlos en las PCs de la escuela** (Fase 8). El `.exe` se armó en Windows 11 (`cargo packager --release --formats nsis -p garlopa`, 10,5 MB) pero no se instaló; el `.deb` y el AppImage salen del CI (Actions → Release → Run workflow) y nunca se armaron todavía. Probar instalar, abrir un `.garlopa` con doble clic, desinstalar, y en una PC vieja con GL. Del AppImage: que abra en Ubuntu 24.04 (con `libfuse2t64`) y en alguna otra distribución, y que use la placa de video del sistema (Vulkan o GL) y no caiga en el renderizado por software.
- **Render con Blender: probarlo** (Fase 8). Ya anduvo con Blender 5.3.1 y placa NVIDIA (OptiX). Falta con 3.6 y 4.x, y revisar: que arme la escena, que la veta salga orientada como en el modo realista, la cámara igual al visor (perspectiva y ortográfica), fondo transparente con sombras, cancelar, y con placa de video (NVIDIA, AMD) y sin ella. En Linux: con el Blender de snap y el de Flatpak, y desde el AppImage. Para probar sin la app: `GARLOPA_ESCENA_BLENDER=carpeta cargo test -p garlopa escena_de_una_mesa` deja una escena lista para abrir.
- **Render con Blender: lo que no exporta** (Fase 8 → más adelante). La habitación (paredes, piso, zócalo) y las referencias OBJ/STL no van a la escena; tampoco las cotas. La luz es fija (sol de costado): se podría ofrecer elegir la hora o usar la del modo realista.
- **Plantillas de macizo: lo que falta** (Fase 7, hechas el 2026-12-11 en versión simplificada).
  - *Silla:* el asiento va horizontal; `inclinacion_asiento` quedó opcional y no se usa. Inclinarlo pide piezas inclinadas que se unan solas.
  - *Escalera:* cada zanca son tres tablas paradas, una por escalón, y no una tabla recortada en escalones. Falta una pieza con contorno (o un recorte) para la zanca de una sola tabla.
  - *Caja con tapa:* la tapa va apoyada, sin bisagras: `data/herrajes.json` no tiene bisagras de libro (pomelas) ni bisagras chicas para cajas. Buscar una fuente seria y sumarlas.
  - *Diente de la caja y espiga (haunch):* no se dibuja. Por eso los faldones bajan 12,7 mm de la punta de la pata y la tapa apoya en las patas, con su propia espiga.
  - *Mesa de luz:* con el cajón abierto y la carga del ensayo vuelca, como la cajonera suelta. Podría sumar un anclaje opcional a la pared.
  - Las medidas sin fuente (espesores, retiros, vuelos) las escribe el usuario. Las de diseño (alto de travesaños, altura del estante) dicen que son un punto de partida.
