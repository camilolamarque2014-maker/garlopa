# Plan por fases

Cada fase termina con algo que se puede abrir y probar. Pegale a Claude Code el prompt de la fase que toca, de a una. Cuando una fase está cerrada (criterios cumplidos + probaste la app vos), pasás a la siguiente.

**Las fases 0 a 4 forman la primera versión usable (MVP):** piezas, maderas, tarugos/tornillos/bisagras, despiece, planos, carga en estantes y vuelco.

---

## Fase 0: Fundaciones

**Prompt para Claude Code:**
> Leé CLAUDE.md y docs/ESPECIFICACION.md. Hacé la Fase 0 de docs/FASES.md:
> 1. Creá el workspace de Cargo con los crates de CLAUDE.md (vacíos pero compilando). Fijá versiones de egui, eframe, egui_dock, wgpu y rapier3d, y anotá en docs/DECISIONES.md cuáles y por qué.
> 2. Abrí una ventana con eframe: barra de menús, barra de herramientas vacía, paneles acoplables con egui_dock (Propiedades, Árbol, Materiales) y un panel central con un visor 3D en wgpu.
> 3. En el visor: grilla en el piso, ejes rojo/verde/azul, un cubo de prueba, y cámara estilo SketchUp (botón del medio orbita, Shift+medio paneo, rueda con zoom hacia el cursor), vistas rápidas y perspectiva/ortográfica.
> 4. Overlay de FPS con F12. Forzá el backend GL con una variable de entorno y verificá que funcione.
> 5. Hacé un spike corto de CSG: restale un cilindro y una caja a una caja con csgrs y con bindings de Manifold (si existen y compilan en Ubuntu y Windows). Elegí uno y documentalo.
> 6. GitHub Actions: compilar y testear en ubuntu-latest y windows-latest.
> 7. Paleta central con dos temas: Oscuro elegante (por defecto) y Claro tipo SketchUp, elegibles en Ver → Tema y recordados entre sesiones.

**Terminado cuando:** la app abre en Ubuntu, la cámara se siente como SketchUp, el CI pasa en Windows y Linux, y DECISIONES.md tiene la elección de CSG.

---

## Fase 1: Piezas, materiales y archivo

**Prompt:**
> Hacé la Fase 1 de docs/FASES.md. Secciones relevantes de la especificación: 3.1, 3.2, 3.3, 5, 8, 9.
> 1. Generá `data/maderas.json` y `data/tableros.json` desde docs/MADERAS.md. Completá Janka, MOE, MOR y contracciones buscando fuentes confiables (Wood Handbook USDA, INTI, bibliografía forestal argentina). Cada número lleva su campo `fuente`; si no encontrás un dato confiable, dejalo `null` y marcá la madera como "datos incompletos". No inventes valores.
> 2. Modelo de datos en `nucleo`: proyecto, pieza, material, transformaciones, etiquetas, grupos y componentes, con patrón command para deshacer/rehacer. Tests.
> 3. Herramientas: Pieza nueva (dibujar rectángulo + espesor, con caja de medidas), Seleccionar (clic, Ctrl, ventana/cruce), Mover/Copiar con arreglo x4 o /4, Rotar, Borrar, Ocultar/Aislar.
> 4. Snaps e inferencias con tooltip; encastre magnético cara contra cara.
> 5. Panel de Propiedades (medidas editables, material, veta, tapacantos), Árbol de piezas y panel de Materiales con ficha y comparación.
> 6. Aviso de medida no comercial.
> 7. Modo técnico de render con aristas negras.
> 8. Guardar y abrir `.garlopa` (ZIP con esquema versionado), guardado automático y recuperación.

**Terminado cuando:** podés modelar una mesa simple de 5 piezas con medidas exactas, guardarla, cerrarla, abrirla, y deshacer/rehacer anda en todo.

---

## Fase 2: Ensambles, herrajes y perfil de taller

**Prompt:**
> Hacé la Fase 2 de docs/FASES.md. Secciones relevantes: 1 y 4.
> 1. `data/herramientas.json`, `data/herrajes.json` y `data/ensambles.json`, con medidas genéricas comunes y fuente.
> 2. Asistente de primer uso con el perfil de taller (varios perfiles guardables).
> 3. Panel "Unir": detecta el tipo de contacto, lista uniones compatibles con "Lo podés hacer / Necesitás…" y propone cantidades y posiciones editables.
> 4. Primero estas uniones, con corte real por CSG y caché por pieza: tarugos de madera, tornillos, tornillo oculto, minifix, bisagras de cazoleta, correderas, soportes de estante sistema 32, ranura para fondo, rebaje, caja y espiga, media madera. El resto de los ensambles de 4.2 en un segundo paso de esta misma fase.
> 5. Modo rayos X para ver tarugos y tornillos internos.
> 6. Validaciones en vivo de 4.4.

**Terminado cuando:** un módulo de placa con minifix, tarugos, puertas con bisagras y un cajón con correderas muestra todos los agujeros en la geometría, y un tornillo mal puesto genera un aviso con explicación.

---

## Fase 3: Despiece, lista de materiales y planos

**Prompt:**
> Hacé la Fase 3 de docs/FASES.md. Secciones relevantes: 7.1, 7.2, 7.3 y 7.4.
> 1. Despiece agrupado, exportado a PDF y CSV.
> 2. Lista de materiales y compras (pies tablares, placas, herrajes, tapacanto, cola), sin precios.
> 3. Planos PDF con láminas A4/A3/A2 y rótulo IRAM editable; vistas ISO-E (sistema europeo); cotas automáticas y del usuario; tipos de línea según norma; una lámina por pieza (opcional).
> 4. Herramientas Cinta métrica y Acotar.
> 5. Exportación DXF por pieza y de vistas, STL y OBJ.

**Terminado cuando:** de la mesa y del módulo de placa salen un despiece y planos que un profe de taller aceptaría, y el DXF abre bien en LibreCAD.

---

## Fase 4: Simulación I, carga y vuelco (cierra el MVP)

**Prompt:**
> Hacé la Fase 4 de docs/FASES.md. Secciones relevantes: 6.1 y 6.2.
> 1. Herramienta de cargas: distribuidas y puntuales, con presets.
> 2. Flexión por teoría de vigas con apoyos deducidos de las uniones, fluencia, criterio de flecha y factor de seguridad. Tests con casos resueltos a mano y comentados.
> 3. Vuelco con los 5 escenarios, y recomendación más botón de anclaje a la pared.
> 4. Resultados: semáforo, números, deformación exagerada con deslizador, mapa de colores y explicación en texto.
> 5. Todo en un hilo aparte, con debounce.
> 6. Aviso visible de "resultados orientativos".

**Terminado cuando:** un estante largo y fino da rojo con una explicación útil, y un mueble alto y angosto con cajones abiertos da "vuelca" y sugiere anclarlo.

**Hasta acá: versión 0.1 (MVP).** Conviene empaquetarla (paso 3 de la Fase 8) y probarla en una PC vieja de la escuela.

---

## Fase 5: Simulación II, movimiento, colisiones y uniones

**Prompt:**
> Hacé la Fase 5 de docs/FASES.md. Secciones relevantes: 6.3 y 6.4.
> 1. Cinemática de puertas y cajones según herraje; modo "Probar" arrastrando con el mouse y "Abrir todo".
> 2. Colisiones con rapier contra puertas, cajones, manijas, habitación y otros muebles, con mensajes claros.
> 3. Barrido automático de aperturas.
> 4. Resistencia de uniones (verificá las fórmulas del Wood Handbook contra el original y citá) y conexión con las fuerzas de la Fase 4.
> 5. Animación del vuelco.

**Terminado cuando:** una puerta que choca con un tirador vecino se pinta de roja con el ángulo exacto, y cada unión tiene su semáforo.

---

## Fase 6: Interfaz completa

**Prompt:**
> Hacé la Fase 6 de docs/FASES.md. Secciones relevantes: 2 y 3.5.
> 1. Tema Oscuro tipo Blender (el Oscuro elegante y el Claro tipo SketchUp ya están desde la Fase 0).
> 2. Perfiles de atajos Moderno (SketchUp) y Clásico (AutoCAD), con línea de comandos y alias; editor de atajos con conflictos; importar y exportar perfiles.
> 3. Modo realista con veta procedural por shader según la madera y orientada por la veta de la pieza, PBR simple, sombra, preferencias de calidad. Medí FPS en modo técnico y realista con 500 piezas.
> 4. Habitación (paredes, piso, puerta, ventana).
> 5. Plano de sección, espejo, alinear/distribuir, componentes "hacer única".

**Terminado cuando:** un profe que usa AutoCAD puede mover y copiar con comandos sin explicación, y el modo realista se alterna con un botón sin trabarse.

---

## Fase 7: Modelos ya hechos y biblioteca

**Prompt:**
> Hacé la Fase 7 de docs/FASES.md. Sección relevante: 3.4.
> 1. Asistentes de plantillas (macizo y placa) que generan piezas editables con uniones y herrajes ya puestos y razonables.
> 2. Biblioteca de piezas y muebles propios (guardar selección como componente reutilizable).

**Terminado cuando:** con el asistente "Bajo mesada 80 cm" se obtiene un módulo completo que pasa la simulación y saca planos sin tocar nada.

---

## Fase 8: Extras y distribución

**Prompt:**
> Hacé la Fase 8 de docs/FASES.md. Secciones relevantes: 7.4.1, 7.5, 7.6, 8, 9 y 10.
> 1. Optimizador de cortes (guillotina para placas, 1D para tablas) con diagramas PDF.
> 2. Editor de instrucciones de armado con vistas explosionadas y PDF.
> 3. Historial de versiones; "exportar paquete enriquecido"; importar OBJ/STL como referencia.
> 4. Empaquetado (ver "Distribución" en docs/PENDIENTES.md):
>    - instalador `.exe` para Windows y `.deb` para Ubuntu, con cargo-packager;
>    - Flatpak publicado en Flathub, con sus dos archivos: el manifiesto (`<id>.yml`, que compila sin red usando las fuentes de Cargo generadas con flatpak-cargo-generator) y el metainfo de AppStream (`<id>.metainfo.xml`: descripción, capturas, licencia y versiones);
>    - en los tres, `.garlopa` asociado con su ícono, y doble clic que abre la app;
>    - releases automáticos en GitHub.
> 5. Render opcional con el Blender instalado (Cycles), según 7.4.1: exportar la escena, script de materiales de madera, render en segundo plano y "Exportar para Blender". Probarlo también dentro del Flatpak.
> 6. Manual de usuario corto en español (docs/MANUAL.md) y licencia open source (consultar cuál antes de elegir).

---

## Fase 9 (opcional, a futuro)
Paramétrico en vivo, push/pull libre, FEA, movimiento de la madera por humedad, traducción al inglés.
