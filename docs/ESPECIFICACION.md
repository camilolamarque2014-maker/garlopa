# Especificación funcional: Garlopa (nombre provisorio)

App de escritorio para diseñar muebles de madera maciza y de placa, probarlos con simulación y sacar despiece y planos listos para el taller.

- **Público:** alumnos y profesores de escuela técnica (Argentina), y cualquiera que la quiera usar. Gratis y open source.
- **Plataformas:** Windows 11 y Ubuntu (24.04 o más nuevo). Tiene que andar fluida en PCs viejas.
- **Idioma:** español (textos centralizados para poder traducir más adelante).
- **Conexión:** 100% offline.

---

## 1. Primer uso: perfil de taller
Al abrir la app por primera vez (y después desde Preferencias), se le pregunta al usuario qué herramientas tiene, con casillas agrupadas:
- **Manuales:** serrucho, serrucho de costilla, formones, cepillo, escofina, prensas, escuadra, gramil, taladro manual.
- **Eléctricas portátiles:** taladro/atornillador, sierra circular, caladora, ingletadora, router/fresadora de mano, galletera, lijadora, tupí de mano.
- **Fijas:** sierra de mesa, sierra sin fin, garlopa/cepilladora, regruesadora, escopleadora, torno, agujereadora de banco.
- **Accesorios:** mechas Forstner (15 y 35 mm), plantilla de tarugos, plantilla de tornillo oculto (tipo pocket), plantilla de colas de milano.
- **CNC:** router CNC, láser.

`data/herramientas.json` define, para cada ensamble y herraje, qué herramientas lo hacen posible, con alternativas (por ejemplo, cola de milano: "serrucho de costilla + formones" O "router + plantilla").

**En la app:**
- Cada ensamble u herraje se muestra como **"Lo podés hacer"** (verde) o **"Necesitás: …"** (gris, con la herramienta que falta).
- Al unir dos piezas, la app **recomienda** las uniones posibles con ese taller, ordenadas por resistencia y facilidad.
- Se pueden guardar varios perfiles (por ejemplo "Mi casa" y "Taller de la escuela").

---

## 2. Interfaz

### 2.1 Distribución (parecida a SketchUp)
- **Arriba:** barra de menús y barra de herramientas grande con íconos y tooltips en español.
- **Centro:** visor 3D.
- **Derecha:** paneles acoplables con pestañas (egui_dock): Propiedades, Árbol de piezas (outliner), Materiales, Herrajes y ensambles, Simulación, Etiquetas/capas.
- **Abajo:** barra de estado con la herramienta activa e instrucciones del próximo paso, y la **caja de medidas** (como el VCB de SketchUp): mientras movés o creás algo, escribís un número y Enter para dar el valor exacto.
- **Opcional, abajo:** línea de comandos estilo AutoCAD (se muestra con el perfil "Clásico").

### 2.2 Temas
La interfaz tiene que ser **elegante**: sobria, con buen contraste y sin recargar. Se elige en Ver → Tema (y más adelante también en Preferencias), y la elección se recuerda entre sesiones:
1. **Oscuro** (por defecto): grafito neutro, bordes sutiles y un único color de acento cálido (miel).
2. **Claro tipo SketchUp**, para quien prefiera un entorno parecido al de SketchUp.
3. **Oscuro tipo Blender** (Fase 6).

Todo el color sale de una paleta central; no hay colores sueltos en el código. El texto cumple contraste WCAG AA como mínimo (hay tests).

### 2.3 Cámara (como SketchUp)
- Botón del medio: orbitar. Shift + botón del medio: paneo. Rueda: zoom hacia el cursor.
- Vistas rápidas: frontal, posterior, izquierda, derecha, superior, inferior, isométrica.
- Perspectiva u ortográfica con un botón.
- Zoom a todo / zoom a la selección.

### 2.4 Atajos: dos perfiles, editables
**Perfil "Moderno (SketchUp)":**

| Acción | Tecla |
|---|---|
| Seleccionar | Espacio |
| Mover | M |
| Rotar | Q |
| Escala (deshabilitado para piezas de madera; ver 3.3) | S |
| Cinta métrica | T |
| Acotar | D |
| Orbitar | O |
| Paneo | H |
| Zoom a todo | Shift+Z |
| Pieza nueva | P |
| Ocultar | Ctrl+H |
| Aislar | Alt+H |
| Borrar | Supr |
| Deshacer / rehacer | Ctrl+Z / Ctrl+Y |

**Perfil "Clásico (AutoCAD)":**
- Línea de comandos con alias: `M`/`MOVE`, `CO`/`COPY`, `RO`/`ROTATE`, `DI`/`DIST`, `DIM`, `Z`/`ZOOM` (`E` = todo), `LA`/`LAYER`, `E`/`ERASE`, `MI`/`MIRROR`, `AR`/`ARRAY`.
- Enter repite el último comando y Esc lo cancela.
- Las coordenadas se escriben como `@100,0,0` (relativa).

Además:
- Editor de atajos: se puede reasignar cualquier tecla, con detección de conflictos.
- Importar y exportar perfiles.

### 2.5 Modos de vista
Un botón alterna entre dos modos, como en Blender (también con el atajo Z).
- **Técnico:** colores planos por material, aristas negras, sin sombras. Liviano.
- **Realista:** veta procedural por shader según la especie (color base, color de veta, escala y figura salen del JSON de la madera) y orientada según la dirección de veta de la pieza. Iluminación PBR simple, sombra direccional y oclusión ambiental opcional.

Opciones extra:
- Rayos X (transparencia), para ver tarugos y tornillos internos.
- Solo aristas.
- Mostrar dirección de veta (flechas sobre las caras).

---

## 3. Modelado

### 3.1 Piezas (el núcleo)
Una pieza es un sólido de madera con:
- Tipo: tabla, listón, placa, tarugo/espiga redonda, pieza torneada simple (cilindro), más adelante perfiles.
- Medidas: largo × ancho × espesor (mm).
- Material: madera o tablero de la base de datos.
- Dirección de veta: a lo largo del largo (por defecto), del ancho o "sin veta" (MDF/aglomerado).
- Tapacanto por canto (para placas): ninguno, PVC 0,45, PVC 2 mm, chapa de madera.
- Nombre, notas, etiqueta/capa, color de identificación opcional.
- Posición y rotación.
- Lista de **operaciones** (cortes y agujeros) que generan los ensambles y herrajes (ver 4).

Crear una pieza:
- Herramienta "Pieza nueva": dibujás un rectángulo sobre una cara o el piso y le das espesor, escribiendo los valores en la caja de medidas.
- Diálogo con medidas exactas y material.
- **Medidas comerciales:** cuando elegís el material, se sugieren espesores estándar (por ejemplo, melamina 18 mm; tabla de 1" cepillada ≈ 19–22 mm). Si una pieza **no sale de una tabla o placa comercial** (por largo, ancho o espesor), aparece un aviso amarillo con el motivo.

### 3.2 Herramientas de edición
- **Selección:** clic, Ctrl+clic, ventana (de izquierda a derecha = dentro; de derecha a izquierda = cruce, como AutoCAD), doble clic entra en un grupo.
- **Mover y copiar:** como SketchUp. Ctrl copia, y después de copiar se escribe `x4` o `/4` para hacer un arreglo.
- **Rotar:** con transportador, más un gizmo de rotación.
- **Espejo, alinear y distribuir:** igualar separaciones, por ejemplo de estantes.
- **Cinta métrica y acotar:** cotas lineales que quedan en el modelo y en los planos.
- **Snaps / inferencias** al estilo SketchUp: punto final, punto medio, centro de cara, en arista, en cara, paralelo o perpendicular, sobre eje (rojo/verde/azul), con tooltip ("Punto medio", "En cara"…).
- **Encastre magnético:** al acercar una pieza a otra, se apoya cara contra cara y se alinea a los cantos.
- **Cotas editables:** clic en una medida de la pieza seleccionada para cambiarla directo.
- **Plano de sección:** corte en vivo para ver el interior.
- **Ocultar, aislar y bloquear.**
- **Deshacer/rehacer** ilimitado durante la sesión.

### 3.3 Grupos y componentes
- **Grupo:** varias piezas que se mueven juntas.
- **Componente:** las instancias comparten definición; editar una cambia todas (por ejemplo, 4 puertas iguales). Se puede "hacer única" una instancia.
- Las piezas no se escalan libremente: escalar a una pieza de madera = cambiar sus medidas (para no deformar los ensambles).

### 3.4 Modelos ya hechos (plantillas)
Un asistente pide las medidas generales y genera piezas normales y editables (no paramétricas en vivo).
- **Macizo:** mesa, banco, taburete, silla simple, mesa de luz, biblioteca, escalera de 3 peldaños, caja con tapa.
- **Placa:** módulo bajo mesada, alacena, placard, cajonera, rack TV, escritorio, cama de una plaza.

Cada plantilla vive en `data/plantillas/` como archivo de proyecto, más un script de parámetros simple.

Más adelante (opcional): modo paramétrico real, donde cambiar el ancho total reajusta todo.

### 3.5 Habitación
- Paredes (largo, alto, espesor), piso, zócalo, puerta y ventana simples.
- Se usa para ver cómo queda el mueble, para las colisiones de apertura de puertas y cajones contra la pared, y para anclar a la pared (antivuelco).

---

## 4. Ensambles y herrajes

### 4.1 Cómo se unen las piezas
1. Seleccionás dos piezas que se tocan.
2. Panel "Unir": la app detecta la geometría (a tope, en T, en L, en esquina, en cruz, cara contra cara).
3. Lista las uniones compatibles, marcadas con "Lo podés hacer / Necesitás…" (sección 1), con su resistencia relativa.
4. Elegís una, y la app **propone** cantidades, medidas y posiciones según el espesor y el ancho (por ejemplo, 3 tarugos de 8×35 a 32 mm del canto). Se puede editar todo.
5. La unión **corta la geometría de verdad** (CSG) en las dos piezas.

### 4.2 Ensambles tradicionales (todos se ven en la geometría)
- Caja y espiga: ciega, pasante, pasante acuñada, con hombros.
- Cola de milano: pasante, ciega (media), deslizante.
- Media madera: en esquina, en T, en cruz.
- Horquilla (bridle).
- Ranura y lengüeta; lengüeta suelta (spline).
- Ranura (dado) para estantes; ranura para fondo.
- Rebaje (rabbet).
- Unión de dedos (finger joint / peine).
- Inglete: simple, con lengüeta, con estaquillas.
- Galletas.
- **Tarugos de madera** (espigas redondas encoladas): 6×30, 8×30, 8×35, 8×40, 10×40, 10×50.
- Tornillo oculto (pocket hole).
- A tope encolado / a tope con tornillo.

### 4.3 Herrajes (genéricos, medidas comunes)
- **Bisagras de cazoleta 35 mm:** codo 0 (superpuesta), codo 9 (semisuperpuesta), codo 18 (interior). Apertura 95°/110°/165°, con o sin cierre suave. Agujero Ø35 × 12–13 mm. La app sugiere la cantidad según el alto de la puerta (2 hasta ~900 mm, 3 hasta ~1600 mm, 4 hasta ~2000 mm). Verificar contra catálogos.
- **Otras bisagras:** libro (de mariposa), piano, de embutir, de taza para vidrio (opcional).
- **Correderas:** telescópicas (250–600 mm de largo, de 50 en 50; luz de 12,7 mm por lado), de cierre suave, comunes con ruedita.
- **Tornillos:** para madera, autorroscantes de cabeza fresada (3,5×16/25/30/40; 4×40/50), tornillo "fix"/confirmat 7×50, tirafondos, tornillo para pocket.
- **Clavos:** punta París, sin cabeza (brad), clavos de tapicería (para fondos).
- **Unión desmontable:** minifix (excéntrica Ø15 + perno), tuerca de inserto + bulón, escuadras metálicas, placa de unión.
- **Soportes de estante:** pernos de 5 mm en sistema 32 (agujeros cada 32 mm, a 37 mm del frente), escuadras de estante, cremallera.
- **Otros:** tiradores y manijas (con distancia entre agujeros 96/128/160 mm), patas (madera, metálicas, regulables), ruedas, pistones a gas, imanes y retenes, cerraduras simples.
- **Anclaje a la pared:** tarugo plástico (tipo Fischer) + tornillo, más escuadra o fleje antivuelco. Se conecta con la simulación de vuelco.

### 4.4 Validaciones automáticas (avisos en vivo)
- Un tornillo o tarugo atraviesa la pieza o queda demasiado cerca de una cara.
- Tarugo más largo que la suma de las profundidades posibles.
- Espiga de más de 1/3 del espesor o caja demasiado cerca del extremo (riesgo de rajar).
- Tornillo en el canto de MDF/aglomerado sin pre-agujero o demasiado cerca del borde.
- Cazoleta que choca con otra perforación.
- Clavos o tornillos en el canto de melamina (desaconsejado). Salvo que la pieza que se atornilla sea más fina que el cuerpo del confirmat (por ejemplo, un fondo de 3 mm): no hay mejor arreglo.
- Veta cruzada encolada en piezas macizas anchas (movimiento de la madera).

Cada aviso explica el porqué en una línea y, si se puede, ofrece "Arreglar".

---

## 5. Materiales
- La base de datos sale de `docs/MADERAS.md` → `data/maderas.json` y `data/tableros.json`.
- Cada material tiene: categoría (dura/semidura/blanda/tablero), densidad, Janka, MOE, MOR, contracciones (tangencial y radial), exterior sí/no, trabajabilidad, encolado, color y veta (para el shader), usos, cuándo usar, cuándo no usar, notas de trabajo y **fuente** de cada dato numérico.
- **Ficha del material:** panel con toda la información y comparación lado a lado de 2 o 3 materiales.
- **Materiales propios:** el usuario puede crear, editar, importar y exportar. Los que usa un proyecto viajan dentro del archivo del proyecto.
- **Filtros:** por categoría, interior/exterior y "apta para…" (mesa, estante, exterior, tornería, cajón, etc.).

---

## 6. Simulación (resultados orientativos)
Corre en un hilo aparte y se recalcula con debounce al cambiar el modelo. Resultados en todos los formatos:
- **Semáforo** verde/amarillo/rojo por pieza y por unión.
- **Números:** flecha en mm, factor de seguridad, ángulo de vuelco, carga máxima estimada.
- **Deformación exagerada en 3D**, con un deslizador de exageración.
- **Mapa de colores** de tensión estimada por pieza.
- **Explicación en texto:** "El estante flexa 4,2 mm con 25 kg: se va a notar. Subí el espesor a 25 mm o agregá un soporte en el medio."

### 6.1 Carga y flexión (a)
- **Cargas:** el usuario aplica cargas distribuidas (kg sobre una cara, con presets: "libros 25 kg/m", "vajilla", "persona sentada 100 kg") o puntuales.
- **Modelo:** cada pieza cargada como viga (teoría de vigas). Las condiciones de apoyo se deducen de las uniones: soportes/tarugos = simplemente apoyada; ranura encolada = semiempotrada, con cálculo conservador. Flecha máxima y tensión de flexión con MOE/MOR del material, en la dirección de la veta.
- **Fluencia (creep):** para carga sostenida, flecha a largo plazo = flecha inicial × factor (≈1,5–2, documentar en DECISIONES.md con fuente).
- **Criterio de flecha** (tipo "Sagulator"): verde ≤ L/600 (no se nota), amarillo ≤ L/300, rojo > L/300.
- **Rotura:** factor de seguridad sobre MOR ≥ 3 verde, entre 2 y 3 amarillo, < 2 rojo.
- **Tableros sin veta:** MOE/MOR de la ficha del tablero.
- **Tests:** casos resueltos a mano (estante de pino de 800 × 250 × 20 mm con 25 kg distribuidos, etc.).

### 6.2 Estabilidad y vuelco (b)
- Centro de masa del mueble: densidad × volumen de cada pieza + herrajes + cargas.
- Polígono de apoyo de patas o base.
- **Escenarios** (seleccionables y combinables):
  1. Mueble vacío.
  2. Todos los cajones abiertos y puertas abiertas a 90°.
  3. Carga en un cajón abierto (≈22,7 kg, inspirado en el ensayo de la norma ASTM F2057; verificar).
  4. Fuerza horizontal en el borde superior (alguien que se apoya o tira).
  5. Con cargas de uso.
- **Resultado:** "vuelca / no vuelca", margen, fuerza que lo vuelca y ángulo crítico. Si vuelca, recomienda anclar a la pared y deja agregar el anclaje con un clic.
- **Animación opcional del vuelco** con rapier (cuerpo rígido), solo visual.

### 6.3 Movimiento y colisiones (c)
- Puertas giran sobre el eje de sus bisagras hasta el ángulo de apertura del herraje; cajones y bandejas se deslizan según la extensión de la corredera.
- **Modo "Probar":** arrastrás puertas y cajones con el mouse, o el botón "Abrir todo".
- **Detección de choques** contra: otras puertas, cajones, manijas, paredes de la habitación, otro mueble. Lo que choca se pinta de rojo, con un mensaje claro ("La puerta izquierda choca con la manija del cajón 2 a los 78°").
- **Barrido completo automático:** prueba toda la apertura de cada parte móvil y lista los conflictos.

### 6.4 Resistencia de uniones (f)
- **Capacidad estimada por unión:** extracción, corte o momento, según su tipo.
- **Tornillos y clavos:** fórmulas de extracción del Wood Handbook (USDA, capítulo de fijaciones). Por ejemplo, para tornillo para madera, en unidades SI: p = 108,25 · G² · D · L (N; G = densidad relativa, D y L en mm). Verificar fórmula y unidades contra el original antes de implementar y citarlo.
- **Encoladas:** área encolada × resistencia al corte paralelo a la veta del material más débil, con un factor de reducción para veta cruzada o testa (testa ≈ no cuenta).
- **Tarugos, galletas, minifix, ensambles tradicionales:** tabla de valores empíricos orientativos en `data/ensambles.json`, con fuente o marcados como "estimado".
- Se compara contra las fuerzas que salen de 6.1 y 6.2, y el resultado va al semáforo de cada unión.

### 6.5 A futuro (opcional)
Elementos finitos (FEA) para piezas complejas. Movimiento estacional de la madera por humedad (no lo pidió el usuario: queda en PENDIENTES).

---

## 7. Salidas

### 7.1 Despiece / lista de corte (imprescindible)
- Tabla con: nombre de pieza, cantidad, material, largo × ancho × espesor (terminado y en bruto con sobremedida configurable), dirección de veta, tapacantos por canto y operaciones (agujeros, ranuras, ensambles).
- Agrupa piezas idénticas.
- Exporta a PDF y CSV.

### 7.2 Lista de materiales y compras (sin precios)
- **Macizo:** pies tablares, más tablas comerciales sugeridas (por ejemplo "2 tablas de 1"×6"×3,05 m").
- **Placas:** cantidad de placas por material y espesor.
- **Herrajes:** cantidades por tipo y medida.
- **Insumos:** tapacanto en metros por tipo, cola (estimada por área encolada), tornillos y tarugos.

### 7.3 Planos 2D acotados en PDF (imprescindible)
- **Láminas A4/A3/A2** con rótulo según IRAM (formatos IRAM 4504, rótulo IRAM 4508, verificar normas vigentes). Campos editables: escuela, alumno, curso, profesor, fecha, escala, lámina N°.
- **Vistas:** frontal, lateral, superior (sistema ISO-E, el usado en Argentina) e isométrica, más una vista explosionada opcional.
- Cotas automáticas generales, más las que el usuario agregó.
- Una lámina por pieza (opcional), con sus agujeros y ensambles acotados.
- Escala automática o elegida (1:1, 1:2, 1:5, 1:10, 1:20).
- Líneas según norma: visibles, ocultas (trazos), ejes (trazo-punto).

### 7.4 Exportación para fabricar o renderizar (necesario)
- **DXF por pieza** (contorno + agujeros + ranuras en capas separadas, con profundidad en el nombre de capa) para CNC; DXF de las vistas.
- **STL** (impresión 3D de maquetas) y **OBJ** (con materiales).

### 7.4.1 Render fotorrealista con Blender (Cycles) (opcional)
Para quien tenga una PC potente y Blender instalado: "Render con Blender (Cycles)" genera una imagen fotorrealista del mueble.
- Garlopa exporta la escena y le pasa a Blender un script que arma los materiales de madera con nodos, con los mismos datos de veta que el modo realista (`color_base`, `color_veta`, `escala_veta_mm`, `figura`) y orientados según la veta de cada pieza.
- Blender renderiza en segundo plano, con la placa de video si la tiene (CUDA, OptiX, HIP…), y Garlopa muestra y guarda la imagen.
- Opciones: tamaño de la imagen, calidad (muestras), fondo y cámara actual del visor.
- Si Blender no está instalado, la opción lo dice y explica cómo conseguirlo. También se puede "Exportar para Blender" y abrir la escena a mano para retocarla.
- Garlopa no incluye Cycles: la app sigue liviana para las PCs que no lo usan.

### 7.5 Optimizador de cortes ("estaría bueno")
- **Placas:** cortes en guillotina, con espesor de hoja de sierra, respetando la veta si la placa tiene dirección, y con piezas rotables si el material lo permite.
- **Tablas y listones:** optimización 1D.
- **Salida:** diagramas en PDF con el porcentaje de aprovechamiento.

### 7.6 Instrucciones de armado (creadas por el usuario)
- Editor de pasos: en cada paso elegís qué piezas o herrajes se agregan, escribís el texto y la app genera la imagen (vista explosionada, con las piezas nuevas resaltadas).
- Exporta a PDF.

---

## 8. Formato de proyecto `.garlopa`
Es un ZIP con:
- `manifiesto.json`: versión del formato, versión de la app, autor, escuela, fechas.
- `proyecto.json`: modelo completo (piezas, operaciones, uniones, herrajes, cargas, escenarios, cotas, componentes, etiquetas, habitación).
- `materiales/`: materiales propios usados.
- `instrucciones`: pasos de armado (dentro de `proyecto.json`; ver DECISIONES.md, 2026-12-11).
- `miniatura.png`.
- `historial/`: versiones guardadas (ver 9).

Características:
- **Esquema versionado** con migraciones (un archivo viejo siempre abre en una versión nueva).
- **"Exportar paquete enriquecido":** el mismo archivo, más despiece, planos PDF y resultados de simulación adentro, para entregar a un profe o compartir.

---

## 9. Guardado
- Guardado automático cada N minutos (configurable) en una carpeta de recuperación. Al abrir después de un cierre inesperado, ofrece recuperar.
- **Historial de versiones:** "Guardar versión" con un comentario; las últimas automáticas se conservan. Se puede ver y restaurar cualquier versión.

---

## 10. Importar
OBJ y STL como referencia (malla no editable, para calcar). El SketchUp .skp queda fuera porque es un formato cerrado.

---

## 11. Rendimiento y compatibilidad
- Ver la sección "Rendimiento" de CLAUDE.md.
- Si la placa no soporta Vulkan/DX12, usa GL automáticamente; si nada funciona, muestra un mensaje claro.
- Las preferencias "Calidad gráfica: baja / media / alta" afectan el modo realista, el antialiasing y las sombras.

---

## 12. Fuera de alcance por ahora
Precios, nube y colaboración en línea, móvil, paramétrico en vivo, push/pull libre estilo SketchUp, FEA, movimiento por humedad, render fotorrealista con trazado de rayos dentro de la app (sí se puede renderizar con el Blender instalado, ver 7.4.1).
