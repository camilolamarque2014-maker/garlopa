# Manual de Garlopa

Este manual cuenta cómo se usa cada parte de la app, tal como funciona en la versión actual (0.2). Si venís de SketchUp, la mayoría de las cosas funcionan igual.

> Los resultados de la simulación son **orientativos**. Sirven para comparar y aprender, no para certificar un mueble.

## Índice

1. [Primer uso](#1-primer-uso)
2. [La ventana](#2-la-ventana)
3. [Mover la vista](#3-mover-la-vista)
4. [La caja de medidas](#4-la-caja-de-medidas)
5. [Herramientas](#5-herramientas)
6. [Selección, grupos y componentes](#6-selección-grupos-y-componentes)
7. [Paneles](#7-paneles)
8. [Uniones, herrajes y tiradores](#8-uniones-herrajes-y-tiradores)
9. [Simulación](#9-simulación)
10. [Despiece, compras y planos](#10-despiece-compras-y-planos)
11. [Archivos y exportación](#11-archivos-y-exportación)
12. [Todos los atajos](#12-todos-los-atajos)

---

## 1. Primer uso

### Instalar

Los instaladores están en la página de [Releases](https://github.com/camilolamarque2014-maker/garlopa/releases) del proyecto.

- **Windows 10 u 11:** bajá el `.exe` y ejecutalo. Se instala para tu usuario, sin pedir permiso de administrador. El instalador no está firmado, así que Windows puede mostrar el cartel azul «Windows protegió su PC» con «Editor: desconocido». Es esperable: tocá **Más información** y después **Ejecutar de todas formas**. Pasa solo la primera vez.
- **Ubuntu 24.04:** bajá el `.deb` e instalalo con `sudo apt install ./garlopa_*.deb`.
- **Cualquier otro Linux:** bajá el `.AppImage`, dale permiso de ejecución (clic derecho → Propiedades → «Permitir ejecutar», o `chmod +x`) y abrilo. En Ubuntu 22.04 o más nueva puede pedir el paquete `libfuse2` (`libfuse2t64` en la 24.04).

Cuando sale una versión nueva, Garlopa avisa al abrir y se actualiza con un clic. También se puede buscar a mano en **Ayuda → Buscar actualizaciones**.

### La primera vez

La primera vez que abrís Garlopa aparecen dos cosas:

1. **Perfil de taller:** marcás las herramientas que tenés (sierra, router, taladro, etc.). Con eso la app te dice qué uniones podés hacer y cuáles necesitan algo más. Podés guardar varios perfiles, por ejemplo «Mi casa» y «Taller de la escuela», y cambiarlos cuando quieras en **Herramientas → Perfil de taller…**
2. **Tour de la app:** un recorrido corto por el visor, las herramientas, los paneles y los menús. Lo podés volver a ver en **Ayuda → Tour de la app**.

Un consejo para empezar: dibujá dos piezas que se toquen, seleccionalas con Ctrl + clic y abrí el panel **Herrajes y ensambles**. Ahí te propone las uniones que podés hacer.

## 2. La ventana

- **Menús** (arriba): Archivo, Editar, Herramientas, Ver y Ayuda.
- **Barra de herramientas** (debajo de los menús): las herramientas, las vistas, Perspectiva, Zoom a todo, Rayos X, Ver simulación, Sección y el material para las piezas nuevas. Si la ventana es angosta, la barra sigue en una segunda fila.
- **Visor 3D** (en el centro): el mueble.
- **Paneles** (a los costados): Propiedades, Árbol de piezas, Etiquetas, Materiales, Herrajes y ensambles, Despiece y Simulación. Las pestañas se pueden arrastrar para acomodarlas a tu gusto, y se cierran con la cruz (o con clic derecho). Las cerradas vuelven desde **Ver → Paneles**, y **Ver → Paneles → Restablecer disposición** deja todo como al principio. La app recuerda cómo las dejaste.
- **Barra de estado** (abajo): a la izquierda, qué hacer con la herramienta que estás usando; a la derecha, la **caja de medidas**.
- **Línea de comandos** (arriba de la barra de estado, solo con el perfil de atajos Clásico): como en AutoCAD. Ver [Todos los atajos](#12-todos-los-atajos).

**Temas:** en **Ver → Tema** (o en **Editar → Preferencias…**) elegís entre Oscuro, Claro (tipo SketchUp) y Oscuro (tipo Blender).

**Guardado automático:** la app guarda una copia de tu trabajo cada 5 minutos (se cambia en **Editar → Preferencias…**). Si se cierra de golpe, la próxima vez te ofrece recuperar el proyecto.

**Preferencias:** en **Editar → Preferencias…** están el tema, la calidad del modo realista, cada cuánto se hace la copia de recuperación, el autor, la escuela y el profesor que se proponen en los proyectos nuevos, y accesos al perfil de taller y a los atajos.

## 3. Mover la vista

| Acción | Cómo |
|---|---|
| Girar la vista (órbita) | Botón del medio (la rueda) apretado y mover el mouse |
| Desplazar | Shift + botón del medio |
| Acercar y alejar | Girar la rueda |
| Encuadrar todo | Shift + Z, o el botón Zoom a todo |
| Encuadrar lo seleccionado | Ver → Zoom a la selección |
| Vistas estándar | Botones Iso, Su, Fr, De, Po, Iz, In de la barra (o Ver → Vistas) |
| Perspectiva u ortográfica | Botón Perspectiva de la barra (o Ver → Perspectiva) |

Los ejes son como en SketchUp: **X rojo**, **Y verde** y **Z azul**, hacia arriba.

**Rayos X** vuelve transparentes las piezas, para ver los agujeros, las espigas y los herrajes que quedan adentro.

**Sección** (botón de la barra, o Ver → Sección): corta el mueble en vivo con un plano, para ver el interior. Lo que el plano corta se ve **rayado en rojo**. Al prenderla aparecen sus controles en la barra: **X**, **Y** o **Z** eligen el eje (corte de costado, de frente o de planta), la medida dice dónde corta (arrastrala para recorrer el mueble o escribila) y **⇄** da vuelta el corte para ver el otro lado. Lo que queda del lado sacado no se puede elegir con el mouse. La sección es solo de la vista: no cambia el modelo ni se guarda en el archivo.

**Modo realista** (botón **Realista** de la barra, tecla **Z** en el perfil Moderno o comando `VS` en el Clásico): dibuja la veta de cada madera, orientada según la veta de la pieza, con luz de sol y la sombra del mueble en el piso. Los tableros (melamina, MDF, etc.) se ven lisos, con su color. El modo **técnico** (colores planos) es el más liviano: si la PC anda lenta, volvé a él o bajá la calidad.

En **Ver** también están:

- **Calidad del modo realista:** baja (sin sombras), media o alta (sombras más definidas y de bordes suaves).
- **Solo aristas:** esconde las caras y deja las líneas.
- **Flechas de veta:** una flecha sobre cada pieza de madera, hacia donde corre la veta.

La app recuerda el modo y la calidad para la próxima vez.

**Rendimiento (F12)** muestra los cuadros por segundo, los tiempos de cada parte del dibujo y la placa de video que se está usando.

## 4. La caja de medidas

Como en SketchUp: mientras dibujás, movés o girás, **escribí un valor sin hacer clic en ningún lado** y apretá Enter. El número aparece en la caja de medidas, abajo a la derecha.

- Varios valores van separados con punto y coma: `600;400`.
- Se aceptan mm (si no ponés unidad), cm, m y pulgadas (`"`).
- Al copiar (Mover o Rotar con Ctrl), justo después de la copia podés escribir `x4` (cuatro copias seguidas, cada una a la misma distancia de la anterior) o `/4` (cuatro copias repartidas entre el original y el lugar de la copia).

## 5. Herramientas

### Seleccionar (Espacio)

- Clic en una pieza para seleccionarla. **Ctrl o Shift + clic** suma o saca piezas.
- Arrastrar **hacia la derecha** dibuja una **ventana**: se seleccionan las piezas que queden enteras adentro.
- Arrastrar **hacia la izquierda** dibuja un **cruce**: se selecciona todo lo que toque el rectángulo.
- **Esc** deselecciona. **Ctrl + A** selecciona todo. **Supr** borra.
- **Doble clic** en un grupo o un componente entra a editarlo por dentro (Esc para salir).

### Pieza nueva (P)

1. Clic en la primera esquina, sobre el piso o sobre la cara de otra pieza.
2. Clic en la esquina opuesta, o escribí `largo;ancho` y Enter.
3. Mové el mouse para darle espesor y hacé clic, o escribí el espesor y Enter.

La pieza nueva lleva el material elegido en la barra de herramientas. Esc cancela.

**Herramientas → Pieza con medidas…** abre un cuadro para crear una pieza escribiendo sus medidas; se crea acostada en el piso, al lado de las que ya hay.

### Mover / copiar (M)

1. Clic en el punto base. Se mueve la selección o, si no hay nada seleccionado, lo que está bajo el mouse.
2. Clic en el destino, o escribí la distancia y Enter.

- **Ctrl** alterna entre mover y copiar.
- **Flechas** bloquean el movimiento a un eje: → rojo, ← verde, ↑ azul.

### Rotar (Q)

1. Clic en el centro de giro. Gira sobre la cara apuntada o sobre el piso; las flechas eligen el eje (→ rojo, ← verde, ↑ azul).
2. Clic en un punto que marque desde dónde se mide el ángulo.
3. Clic para girar (salta cada 15°), o escribí el ángulo en grados y Enter.

**Ctrl** hace una copia girada.

### Cinta métrica (T)

- **Clic en una arista** y después donde va la guía (o escribí la distancia y Enter): deja una **guía** paralela, una línea punteada que sirve para ubicar cosas.
- **Clic en un punto** y después en otro: **mide** la distancia, que aparece abajo.
- **Ctrl** alterna entre dejar guías y solo medir. Las flechas bloquean la medición a un eje.
- **Editar → Borrar guías** las saca todas.

### Acotar (D)

1. Clic en el primer punto de la cota.
2. Clic en el segundo punto (las flechas bloquean a un eje).
3. Mové el mouse para correr la cota y hacé clic, o escribí cuánto se corre y Enter.

Las cotas se eligen con Seleccionar y se borran con Supr. Las que dibujás entran en los planos, en la vista donde se ven.

### Cargas (K)

- **Clic** en una pieza la carga en toda su superficie (por ejemplo, libros en un estante).
- **Ctrl + clic** pone una carga en un punto.
- Escribí el peso en kg y Enter.

La carga que se propone (los presets con su fuente) se elige en el panel **Simulación**. Ver [Simulación](#9-simulación).

### Probar (A)

Abre y cierra puertas y cajones con el mouse. **No cambia el proyecto**: es como abrir el mueble para mirarlo.

- **Arrastrar** un cajón lo saca o lo mete sobre su corredera; arrastrar una puerta la gira sobre sus bisagras, hasta lo que da la bisagra.
- **Clic** en un cajón o una puerta lo abre del todo, o lo cierra si estaba abierto.
- Si al abrirse **choca** con otra pieza o con un tirador, se frena ahí: lo que choca se pinta de rojo y un cartel dice con qué choca y a cuántos grados o milímetros.
- Con Probar activo, la barra muestra **Abrir todo** y **Cerrar todo**.

Solo se abren las puertas que tienen bisagras y los cajones que tienen correderas (ver [Uniones](#8-uniones-herrajes-y-tiradores)).

### Snaps (inferencia)

Mientras dibujás o movés, el mouse se engancha en puntos y direcciones, y un cartelito dice cuál: punto final, punto medio, centro de cara, en arista, en guía, cruce, en cara, en el piso, sobre los ejes rojo, verde o azul, y paralelo a una arista. Al apoyar una pieza contra otra aparece «Encastre: cara contra cara».

## 6. Selección, grupos y componentes

Desde el menú **Editar**:

| Acción | Atajo | Qué hace |
|---|---|---|
| Ocultar | Ctrl + H | Oculta lo seleccionado |
| Aislar | Alt + H | Deja ver solo lo seleccionado |
| Mostrar todo | Ctrl + Shift + H | Vuelve a mostrar lo oculto |
| Crear grupo | Ctrl + G | Junta lo seleccionado en un grupo |
| Crear componente | G | Como un grupo, pero sus copias cambian juntas: si editás una, cambian todas |
| Desagrupar | Ctrl + Shift + G | Deshace el grupo o el componente |
| Hacer única | | La copia elegida de un componente pasa a ser independiente: editarla ya no cambia las otras |
| Editar grupo | Doble clic | Entra al grupo para cambiar sus piezas (Esc para salir) |
| Bloquear / Desbloquear | | Una pieza bloqueada no se mueve, no se gira, no cambia de medidas ni se borra. Se puede elegir, ocultar, copiar y cambiarle el material. En el Árbol lleva un 🔒 |

### Espejo, alinear y distribuir

También en **Editar**, con algo seleccionado. Un grupo cerrado cuenta como una sola cosa.

- **Espejo → Dar vuelta en el lugar:** refleja lo elegido en el plano que pasa por su centro (de izquierda a derecha en X, de adelante hacia atrás en Y, de abajo hacia arriba en Z). Los tiradores, los anclajes y las cargas en un punto se dan vuelta con su pieza.
- **Espejo → Copia en espejo al costado:** hace la copia reflejada pegada a lo elegido, del lado positivo del eje (a la derecha en X, atrás en Y, arriba en Z). Por ejemplo, el lateral derecho a partir del izquierdo, o la otra mitad de un mueble simétrico. La copia trae sus tiradores y las uniones entre sus piezas, y queda elegida.
- Las uniones ubicadas a mano vuelven a repartirse parejo al espejarlas (sus medidas se cuentan desde una punta que el espejo da vuelta): revisalas. Un componente no se puede espejar: hacelo único y desagrupalo, o espejá las piezas sueltas.
- **Alinear:** lleva todo contra un lado (o al centro) de la caja que envuelve lo elegido: izquierda, centro o derecha (X), adelante, centro o atrás (Y), abajo, centro o arriba (Z).
- **Distribuir:** iguala las separaciones a lo ancho, a lo profundo o a lo alto. Las dos cosas de las puntas no se mueven. Por ejemplo, para repartir parejos los estantes de un módulo, elegí la base, los estantes y el techo, y Distribuir → A lo alto. La barra de estado dice cuántos mm quedaron entre uno y otro.

### Muebles ya hechos (plantillas)

En **Archivo → Nuevo desde plantilla…** (proyecto nuevo; si hay cambios sin guardar, pregunta antes) o **Archivo → Insertar plantilla…** (al costado de lo que ya hay):

1. Elegí la plantilla. De placa: módulo bajo mesada, alacena, cajonera, placard, rack de TV, escritorio o cama de una plaza. De madera maciza: mesa, silla simple, banco, taburete, mesa de luz, biblioteca, escalera de tres peldaños o caja con tapa.
2. Revisá las medidas. Al pasar el mouse por cada una se ve su rango y **de dónde sale** (la fuente). Las que tienen un * no traen valor: no encontramos una fuente confiable y las tenés que escribir con la medida de tu taller. Las «(opcional)» se pueden dejar vacías: por ejemplo, en los muebles de placa el fondo va atornillado atrás, y si escribís la profundidad de la ranura y el retiro, va en ranura.
3. Elegí el material. La vista previa de la derecha muestra el mueble (los frentes, en color) y abajo aparece en rojo lo que no cierra (una medida fuera de rango, un zócalo más alto que el mueble…).
4. **Crear.** El mueble queda elegido, en un grupo con el nombre de la plantilla, con sus uniones, sus herrajes y sus tiradores ya puestos.

Las piezas son normales: se editan, se mueven y se borran como cualquier otra. Un solo **Ctrl + Z** saca el mueble entero.

Algunas cosas que hace solo:
- Si las puertas no entran (más anchas que el máximo o que su alto), divide el mueble en huecos con divisiones y pone una o dos puertas en cada uno.
- La alacena queda colgada a la altura de la mesada más la separación, con un anclaje a la pared.
- La cajonera elige la corredera más larga que entra, si no escribís el largo.
- Muchas medidas dependen del lugar o del objeto (el alto del placard, el televisor, el colchón): esas no traen valor y las tenés que medir.
- En los muebles de macizo, las patas van con caja y espiga a la tapa o al asiento, y los faldones y travesaños con caja y espiga a las patas. La espiga tiene un tercio del espesor y entra hasta 7/8 del ancho de la pieza; si dos faldones entran en la misma pata, se acorta para que las cajas no se crucen. El faldón queda 12,7 mm por debajo de la punta de la pata.
- En macizo, los espesores, retiros y vuelos no traen valor (dependen de la madera y del diseño). Los altos de los travesaños y la altura del estante traen un valor para empezar, que no sale de una fuente: cambialo a gusto.
- La silla y la escalera son versiones simples: el asiento va derecho (sin inclinación) y cada zanca de la escalera son tres tablas paradas, una por escalón. La caja trae la tapa apoyada, sin bisagras.

Todo se puede deshacer con **Ctrl + Z** y rehacer con **Ctrl + Y**. El menú dice qué se va a deshacer.

## 7. Paneles

### Propiedades

Muestra lo que seleccionaste: nombre, tipo, etiqueta, color de identificación, medidas, material, dirección de la veta, tapacantos, notas, volumen y peso aproximado. El **color** pinta la pieza en el visor para reconocerla (no cambia el material); «Material» vuelve al color de la madera. Las medidas se cambian escribiendo. Si la madera es maciza, te avisa qué espesores comerciales hay y qué tabla hace falta para llegar al espesor cepillado. Con varias piezas seleccionadas, los cambios se aplican a todas. En un componente, los cambios se aplican a todas sus copias.

### Árbol de piezas

La lista de piezas, grupos y componentes del proyecto. Clic para seleccionar (Ctrl suma), doble clic para renombrar. Desde ahí también se ocultan y se muestran las piezas.

### Etiquetas

Las etiquetas son como las capas de AutoCAD o las etiquetas de SketchUp: agrupan piezas para ocultarlas o mostrarlas juntas (por ejemplo, «Frentes» para ver el mueble sin puertas). **Nueva etiqueta** crea una; doble clic en el nombre lo cambia. El ojo la apaga o la prende. **Poner** les pone esa etiqueta a las piezas seleccionadas y **Elegir** selecciona sus piezas. El tacho la borra (las piezas quedan, sin etiqueta). Cada pieza tiene una etiqueta como mucho, que también se elige en Propiedades. Con el perfil Clásico, el comando `LA` abre este panel.

Las piezas de una etiqueta apagada no se ven, no se pueden seleccionar y no se exportan, como las ocultas.

### Materiales

El catálogo de maderas macizas y tableros, con filtros por categoría, uso (interior o exterior) y para qué es apta. La ficha de cada uno muestra la densidad, la dureza Janka, el módulo de elasticidad (MOE), la resistencia a la flexión (MOR), las contracciones, la trabajabilidad, el encolado, el origen y los usos, con consejos de cuándo usarla y cuándo evitarla. Con **Comparar** podés marcar hasta 3 materiales y verlos lado a lado.

Cuando un dato no tiene una fuente confiable, dice «sin dato» en lugar de inventarlo.

### Herrajes y ensambles

Ver [la sección siguiente](#8-uniones-herrajes-y-tiradores).

### Despiece y Simulación

Ver [Despiece, compras y planos](#10-despiece-compras-y-planos) y [Simulación](#9-simulación).

## 8. Uniones, herrajes y tiradores

### Unir dos piezas

1. Ubicá las dos piezas como van en el mueble (que se toquen, o que una se meta en la otra si la unión lo pide: ranura, rebaje, caja y espiga, etc.).
2. Seleccionalas con Ctrl + clic.
3. En **Herrajes y ensambles** aparece la lista de uniones posibles. Primero van las que podés hacer con tu taller; después, de la más resistente a la menos, y a igual resistencia, la más fácil. Si te falta una herramienta, dice cuál.
4. Elegí una, ajustá sus medidas (cantidad, separación, diámetro, etc.) mirando la vista previa y apretá **Aplicar**.

Si una unión no sirve para cómo se tocan las piezas, aparece aparte, con la explicación de qué hay que cambiar.

Los agujeros, ranuras y cortes **se ven en la pieza** y entran en el despiece y en los planos. Con **Rayos X** se ven los herrajes por dentro. Cada elemento (un tarugo, un tornillo) se puede correr a mano desde el panel o arrastrándolo en el visor.

Para editar o borrar una unión, seleccioná las dos piezas que une. Con una sola pieza seleccionada, el panel muestra sus uniones.

### Uniones disponibles

- **Con herrajes:** tarugos de madera, tornillos, tornillo oculto (pocket hole), minifix (excéntrica y perno), bisagras de cazoleta, correderas telescópicas y soportes de estante (sistema 32).
- **Ensambles de carpintería:** ranura para fondo, rebaje, caja y espiga (ciega, pasante y pasante acuñada), media madera (en esquina, en T y en cruz), cola de milano (pasante, ciega de cajón y deslizante), horquilla, ranura y lengüeta, lengüeta suelta, ranura para estante, unión de dedos, ingletes (simple, con lengüeta y con estaquillas), galletas, a tope encolado y a tope con tornillo.

Las medidas de los herrajes (tarugos, tornillos, minifix, bisagras, correderas, soportes, tiradores) salen de catálogos de fabricantes y normas, citados en [FUENTES_HERRAJES.md](FUENTES_HERRAJES.md).

### Puertas y cajones

- Una **puerta** es la pieza que tiene una unión de **bisagras de cazoleta** con el lateral. La app sabe para qué lado abre y cuánto gira.
- Un **cajón** son las piezas unidas a un costado que tiene **correderas** con el lateral. Al sacarlo sale todo junto, frente incluido.

Se abren con la herramienta [Probar (A)](#probar-a).

### Tiradores

Con **una pieza** seleccionada (un frente de cajón o una puerta), el panel Herrajes y ensambles tiene una sección de **tiradores**:

1. Elegí el modelo (manijas de barra de 96, 128 o 160 mm, o pomo) y apretá **Agregar tirador**. Se ubica solo: centrado en un cajón, y a 50 mm del canto del lado que abre en una puerta.
2. Ajustá la posición escribiendo, **Girar 90°**, **Pasar a la otra cara** o **Borrar**.

Los tiradores entran en la lista de compras y se tienen en cuenta en los choques.

## 9. Simulación

Todo se calcula en un hilo aparte: la app no se traba mientras calcula. El panel **Simulación** muestra los resultados, y el botón **Ver simulación** de la barra los muestra en el visor.

### Flexión

1. Con la herramienta **Cargas (K)** poné cargas en los estantes, tapas o lo que quieras (en el panel elegís un preset con fuente o escribís los kg).
2. Marcá **Sostenida** si la carga queda puesta mucho tiempo (libros en un estante): la madera se sigue deformando con el tiempo.
3. El panel dice para cada pieza cargada cuánto se flexiona y si aguanta, con un semáforo:
   - **Verde:** aguanta bien.
   - **Amarillo:** aguanta, pero se nota.
   - **Rojo:** no aguanta. Te sugiere qué cambiar: subir el espesor o agregar un apoyo en el medio.
4. Con **Ver simulación**, las piezas se dibujan deformadas (exagerado, con un deslizador ×1 a ×100 o automático) y pintadas según cuánto trabajan respecto de la rotura.

Si a un material le falta un dato (por ejemplo el MOR), la app avisa qué no pudo calcular.

### Uniones

La sección **Uniones** dice cuánto peso le llega a cada unión y cuánto aguanta. El peso sale de las cargas de los estantes (repartido entre las uniones donde se apoyan), del peso de cada cajón en sus correderas y del peso de cada puerta en sus bisagras.

- **Verde:** no pasa de lo que declara el fabricante. **Rojo:** lo pasa. No hay amarillo porque lo declarado ya trae su margen.
- Hoy hay datos para los **soportes de estante** (Häfele), las **correderas** (Accuride) y las **bisagras** (Blum).
- Para las demás uniones (tarugos, tornillos, minifix, ensambles) la app calcula el peso que sostienen, pero dice **sin dato**: todavía no hay un dato con fuente de cuánto aguantan de costado.
- Si un estante se apoya *encima* de otra pieza, o en una ranura, el peso pasa por contacto y la unión casi no trabaja.

Las uniones también muestran su semáforo en **Herrajes y ensambles**, debajo de cada una, y con **Ver simulación** (y Rayos X) los herrajes se pintan de su color. El botón **Ver** selecciona las dos piezas de la unión.

### Vuelco

El panel calcula si el mueble se cae hacia adelante en distintos escenarios, que podés marcar:

- **Cajones y puertas abiertos:** los cajones, todo lo que da su corredera; las puertas, a 90°.
- **Carga en el cajón abierto:** el peso del ensayo ASTM F2057-23 (27,2 kg).
- **Fuerza horizontal arriba:** alguien que se apoya o tira (44,5 N, del mismo ensayo).
- **Con las cargas de uso:** las que pusiste con Cargas.

Muestra si vuelca o no, el peso, el margen hasta el borde, la fuerza que lo vuelca y el ángulo crítico. Con **Agregar anclaje a la pared** se pone un anclaje atrás y arriba, y el mueble deja de volcar. Si hay habitación, el panel dice si el anclaje tiene una pared detrás y avisa si el mueble queda a más de 5 cm de la pared. En el visor, con Ver simulación, se ven el centro de masa, la base de apoyo y el borde por donde volcaría.

Si vuelca, **Ver cómo vuelca** muestra una animación del mueble cayendo (hecha con rapier, como un solo cuerpo rígido). Es solo para mirar: el resultado es el del cálculo. Mientras cae no se ven los herrajes, y un cajón abierto puede atravesar el piso.

### Choques al abrir

La sección **Choques al abrir** abre cada puerta y cada cajón por separado, con el resto cerrado, y busca si choca con otra pieza, con un tirador o, si hay habitación, con una pared o el zócalo. Para cada choque dice qué choca con qué y a cuántos grados o milímetros. El botón **Ver** abre esa puerta o ese cajón hasta el choque.

### La habitación

En **Ver → Habitación…** se arma una habitación simple alrededor del mueble: paredes, piso, zócalo, puertas y ventanas. Sirve para ver cómo queda el mueble, para que **Probar** y los choques avisen si una puerta o un cajón da contra la pared, y para saber si el anclaje antivuelco tiene una pared detrás.

- **Crear alrededor del mueble** propone una habitación de ejemplo con el mueble contra la pared del fondo (las medidas se cambian). Arranca con el fondo y la pared derecha, que desde la vista isométrica quedan detrás del mueble.
- Las medidas son **interiores**, de pared a pared. Cada pared se prende o se apaga, y con alto 0 no hay zócalo.
- En cada puerta o ventana, **Desde** es la distancia a la esquina que queda a la izquierda mirando esa pared desde adentro. Las ventanas tienen **antepecho** (la altura desde el piso).
- **Mueble contra el fondo** corre la habitación para que la parte de atrás del mueble quede contra la pared (o contra su zócalo).
- Los cambios se pasan al modelo al soltar el campo, y se deshacen con Ctrl + Z.
- **Ver → Mostrar la habitación** la apaga sin borrarla. Apagada, no se dibuja ni choca.

La habitación se guarda con el proyecto, pero no va al despiece, a los planos ni al STL/OBJ.

## 10. Despiece, compras y planos

### Despiece y compras

La pestaña **Despiece** tiene dos vistas:

- **Despiece:** la lista de corte, pieza por pieza, con la medida terminada y la de corte, el material, la veta, los tapacantos y los mecanizados.
- **Compras:** lo que hay que comprar: madera maciza, placas, herrajes, tiradores, tapacanto y cola.

En **Opciones** se ajustan las sobremedidas del macizo, el espesor de las hojas de sierra y si las placas se cortan descontando el tapacanto. Se exporta con **Exportar CSV…** (para abrir en una planilla) o **Exportar PDF…**

### Planos

**Archivo → Exportar → Planos (PDF o DXF)…** abre el cuadro de los planos:

- Frente, planta y lateral izquierda en **método E (ISO-E)**, con las líneas ocultas y las cotas generales. Las cotas que dibujaste con Acotar entran en la vista donde se ven.
- Opcionalmente, la vista **isométrica**.
- **Formato** de la hoja y **escala** (automática o elegida). Si las vistas no entran, te avisa.
- **Rótulo** según IRAM: título, escuela, curso, alumno, profesor, fecha y tolerancia.
- **Una lámina por pieza:** suma una lámina por cada pieza distinta, con la cara A, los cantos y la cara B, con sus agujeros, ranuras y cortes acotados.

Se exporta en **PDF**, o las vistas de la primera lámina en **DXF**, a tamaño real (1:1) y con una capa por tipo de línea.

## 11. Archivos y exportación

| Menú | Qué hace |
|---|---|
| Archivo → Nuevo (Ctrl + N) | Proyecto vacío. Si hay cambios sin guardar, pregunta. |
| Archivo → Abrir… (Ctrl + O) | Abre un proyecto `.garlopa`. Los de versiones anteriores se actualizan al guardarlos. |
| Archivo → Guardar (Ctrl + S) | Guarda el proyecto. |
| Archivo → Guardar como… (Ctrl + Shift + S) | Guarda con otro nombre. |
| Archivo → Abrir reciente | Los últimos 8 proyectos que abriste o guardaste. |
| Archivo → Datos del proyecto… | El autor y la escuela, que viajan dentro del archivo. |
| Archivo → Exportar → Planos (PDF o DXF)… | Ver [Planos](#planos). |
| Archivo → Exportar → Piezas en DXF… | Un DXF por pieza, en una carpeta, para cortar en CNC o pasar a otro CAD. |
| Archivo → Exportar → Modelo en STL… | El modelo en milímetros con Z hacia arriba (impresión 3D). |
| Archivo → Exportar → Modelo en OBJ… | El modelo en metros con Y hacia arriba (Blender y otros programas de render). |

Solo se exportan las piezas visibles.

## 12. Todos los atajos

### Perfiles de atajos

Hay dos perfiles, y se elige en **Editar → Perfil de atajos**:

- **Moderno (SketchUp)**, el de siempre: herramientas con una letra (M, Q, T…). Es el de la tabla de abajo.
- **Clásico (AutoCAD)**: las herramientas se piden escribiendo en la **línea de comandos**, como en AutoCAD. Los atajos con Ctrl, Supr y F12 son los mismos.

En **Editar → Atajos de teclado…** podés cambiar cualquier tecla:

- **+** agrega una tecla a una acción: apretá la combinación (Esc cancela). Clic sobre una tecla la quita.
- Si dos acciones tienen la misma tecla, las dos se ven **en rojo** y solo anda la primera.
- Los perfiles de fábrica se pueden cambiar y volver a como estaban con **Restaurar**. Con **Duplicar** hacés uno propio, con su nombre (por ejemplo, «Taller de la escuela»).
- **Exportar…** guarda el perfil en un archivo `.json`, para llevarlo a otra PC, e **Importar…** lo carga.
- La casilla **Mostrar la línea de comandos** la prende o la apaga en cualquier perfil. Con la línea visible, las teclas sin Ctrl ni Alt se escriben en la línea, así que no sirven como atajos (el editor las marca en amarillo).
- Esc, Enter, Retroceso y las flechas son fijas.

Los perfiles se guardan solos y se recuerdan la próxima vez que abrís la app.

### Línea de comandos (perfil Clásico)

Escribí el comando sin hacer clic en ningún lado y apretá Enter o la barra espaciadora. Andan los alias de AutoCAD en inglés (también con `_` adelante, como `_MOVE`) y los nombres de AutoCAD en español:

| Comando | Qué hace |
|---|---|
| `M`, `MOVE`, `DESPLAZA` | Mover. Termina después de mover una vez. |
| `CO`, `CP`, `COPY`, `COPIA` | Copiar, tantas veces como quieras, hasta Enter o Esc. |
| `RO`, `ROTATE`, `GIRA` | Rotar |
| `DI`, `DIST` | Cinta métrica |
| `DIM` | Acotar |
| `Z`, `ZOOM` | Zoom: `E` encuadra todo (también con Enter) y `S`, lo seleccionado. Se puede escribir junto: `Z E`. |
| `E`, `ERASE`, `BORRA` | Borra lo seleccionado. Si no hay nada, elegí las piezas y apretá Enter. |
| `AR`, `ARRAY`, `MATRIZ` | Copiar en serie: hacé una copia y después escribí `x4` (cuatro seguidas) o `/4` (cuatro repartidas). |
| `BOX` | Pieza nueva |
| `U`, `UNDO` / `REDO` | Deshacer / Rehacer |
| `VS`, `VSCURRENT` | Modo realista (prender y apagar) |
| `LA`, `LAYER`, `CAPA` | Abre el panel Etiquetas (las capas). |
| `MI`, `MIRROR`, `SIMETRIA` | Espejo de lo seleccionado: pregunta el eje (`X`, `Y` o `Z`; Enter = X) y si se deja el original (`S` = copia en espejo al costado, `N` = dar vuelta en el lugar; Enter = S). |

Con un comando andando:

- **`@x,y,z`** y Enter da el desplazamiento: `@100,0,0` mueve (o copia) 100 mm en X lo que esté seleccionado, sin marcar el punto base. Si ya marcaste el punto base, se mide desde ahí. Como en AutoCAD, después de la `@` la coma separa las coordenadas y los decimales van con punto: `@12.5,0,0`. `@x,y` (dos valores) deja z en 0, y `@300` es la distancia en la dirección del mouse.
- Un número solo es la distancia en la dirección del mouse, como en la caja de medidas.
- **Enter** sin nada termina el comando. Sin comando, Enter (o la barra espaciadora) **repite el último**.
- **Esc** cancela el comando entero.

Los clics en el visor funcionan igual que siempre: también podés marcar el punto base y el destino con el mouse.

### Teclas del perfil Moderno

| Atajo | Acción |
|---|---|
| **Espacio** | Seleccionar |
| **P** | Pieza nueva |
| **M** | Mover / copiar |
| **Q** | Rotar |
| **T** | Cinta métrica |
| **D** | Acotar |
| **K** | Cargas |
| **A** | Probar |
| **Esc** | Cancelar, deseleccionar o salir del grupo |
| **Supr** | Borrar |
| **Ctrl + A** | Seleccionar todo |
| **Ctrl + Z** / **Ctrl + Y** | Deshacer / Rehacer |
| **Ctrl + N** | Nuevo |
| **Ctrl + O** | Abrir |
| **Ctrl + S** | Guardar |
| **Ctrl + Shift + S** | Guardar como |
| **Ctrl + H** | Ocultar |
| **Alt + H** | Aislar |
| **Ctrl + Shift + H** | Mostrar todo |
| **Ctrl + G** | Crear grupo |
| **G** | Crear componente |
| **Ctrl + Shift + G** | Desagrupar |
| **Doble clic** | Entrar al grupo o componente |
| **Shift + Z** | Zoom a todo |
| **Z** | Modo realista (prender y apagar) |
| **F12** | Rendimiento |
| **Botón del medio** | Girar la vista |
| **Shift + botón del medio** | Desplazar la vista |
| **Rueda** | Acercar y alejar |
| **Flechas** (mientras movés, girás o medís) | Bloquear a un eje: → rojo, ← verde, ↑ azul |
| **Ctrl** (mientras movés o girás) | Copiar |
