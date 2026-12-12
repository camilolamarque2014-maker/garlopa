//! Todos los textos de la interfaz, en un único lugar.
//!
//! Nada de cadenas visibles sueltas en el resto del código: así, el día que se traduzca la
//! app, alcanza con reemplazar este módulo (o cargarlo desde un archivo).

pub const NOMBRE_APP: &str = "Garlopa";
pub const TITULO_VENTANA: &str = "Garlopa: diseño de muebles";

// --- Menús ---
pub const MENU_ARCHIVO: &str = "Archivo";
pub const MENU_EDITAR: &str = "Editar";
pub const MENU_HERRAMIENTAS: &str = "Herramientas";
pub const MENU_VER: &str = "Ver";
pub const MENU_AYUDA: &str = "Ayuda";

pub const ARCHIVO_NUEVO: &str = "Nuevo";
pub const ARCHIVO_ABRIR: &str = "Abrir…";
pub const ARCHIVO_GUARDAR: &str = "Guardar";
pub const ARCHIVO_GUARDAR_COMO: &str = "Guardar como…";
pub const ARCHIVO_NUEVO_PLANTILLA: &str = "Nuevo desde plantilla…";
pub const ARCHIVO_INSERTAR_PLANTILLA: &str = "Insertar plantilla…";
pub const ARCHIVO_GUARDAR_BIBLIOTECA: &str = "Guardar lo elegido en la biblioteca";
pub const ARCHIVO_INSERTAR_BIBLIOTECA: &str = "Insertar de la biblioteca";
pub const BIBLIOTECA_VACIA: &str = "Todavía no guardaste nada.";
pub const BIBLIOTECA_OTRO: &str = "Otro archivo…";
pub const BIBLIOTECA_AYUDA: &str =
    "Guarda las piezas elegidas, con sus uniones y herrajes, para usarlas en otros proyectos.";
pub const BIBLIOTECA_TITULO_INSERTAR: &str = "Insertar desde un archivo";
pub const BIBLIOTECA_NOMBRE_GENERICO: &str = "Mueble";
pub const ERROR_BIBLIOTECA_SIN_SELECCION: &str =
    "Elegí primero las piezas que querés guardar en la biblioteca.";
pub const ERROR_BIBLIOTECA_VACIO: &str = "Ese archivo no tiene piezas.";
pub const ERROR_BIBLIOTECA_CARPETA: &str =
    "No se encontró la carpeta de datos de la app para guardar la biblioteca.";
pub const ARCHIVO_SALIR: &str = "Salir";
pub const ARCHIVO_FILTRO: &str = "Proyecto de Garlopa";
pub const ARCHIVO_TITULO_ABRIR: &str = "Abrir proyecto";
pub const ARCHIVO_TITULO_GUARDAR: &str = "Guardar proyecto";
pub const SIN_TITULO: &str = "Sin título";
pub const PREGUNTA_GUARDAR_TITULO: &str = "¿Guardar los cambios?";
pub const BOTON_GUARDAR: &str = "Guardar";
pub const BOTON_NO_GUARDAR: &str = "No guardar";
pub const BOTON_ACEPTAR: &str = "Aceptar";
pub const BOTON_RECUPERAR: &str = "Recuperar";
pub const BOTON_DESCARTAR: &str = "Descartar";
pub const ERROR_TITULO_ARCHIVO: &str = "Problema con el archivo";
pub const ERROR_ABRIR: &str = "No se pudo abrir";
pub const ERROR_GUARDAR: &str = "No se pudo guardar";
pub const ERROR_AUTOGUARDADO: &str = "No se pudo hacer el guardado automático:";
pub const MENSAJE_GUARDADO: &str = "Guardado en";
pub const MENSAJE_ABIERTO: &str = "Abierto:";
pub const MENSAJE_MIGRADO: &str =
    "El archivo era de una versión anterior de Garlopa; al guardarlo queda actualizado.";
pub const MENSAJE_GUARDANDO: &str = "Guardando…";
pub const RECUPERAR_TITULO: &str = "Recuperar trabajo";
pub const MENSAJE_RECUPERADO: &str = "Proyecto recuperado. Guardalo para no perderlo.";

pub const EDITAR_DESHACER: &str = "Deshacer";
pub const EDITAR_REHACER: &str = "Rehacer";
pub const EDITAR_BORRAR: &str = "Borrar";
pub const EDITAR_SELECCIONAR_TODO: &str = "Seleccionar todo";
pub const EDITAR_DESELECCIONAR: &str = "Deseleccionar";
pub const EDITAR_OCULTAR: &str = "Ocultar";
pub const EDITAR_AISLAR: &str = "Aislar";
pub const EDITAR_MOSTRAR_TODO: &str = "Mostrar todo";
pub const EDITAR_CREAR_GRUPO: &str = "Crear grupo";
pub const EDITAR_CREAR_COMPONENTE: &str = "Crear componente";
pub const EDITAR_DESAGRUPAR: &str = "Desagrupar";
pub const EDITAR_ENTRAR_GRUPO: &str = "Editar grupo";
pub const EDITAR_SALIR_GRUPO: &str = "Salir del grupo";
pub const EDITAR_BORRAR_GUIAS: &str = "Borrar guías";
pub const EDITAR_BLOQUEAR: &str = "Bloquear";
pub const EDITAR_DESBLOQUEAR: &str = "Desbloquear";
pub const AYUDA_BLOQUEAR: &str =
    "Una pieza bloqueada no se mueve, no se gira, no cambia de medidas ni se borra";
pub const EDITAR_HACER_UNICA: &str = "Hacer única";
pub const AYUDA_HACER_UNICA: &str =
    "Esta copia del componente pasa a ser independiente: editarla ya no cambia las otras";
pub const EDITAR_ESPEJO: &str = "Espejo";
pub const ESPEJO_EN_EL_LUGAR: &str = "Dar vuelta en el lugar";
pub const ESPEJO_COPIA: &str = "Copia en espejo al costado";
pub const AYUDA_ESPEJO_COPIA: &str = "La copia queda pegada del lado positivo del eje \
     (a la derecha en X, atrás en Y, arriba en Z), como el otro lateral de un mueble";
pub const ESPEJO_X: &str = "De izquierda a derecha (eje X)";
pub const ESPEJO_Y: &str = "De adelante hacia atrás (eje Y)";
pub const ESPEJO_Z: &str = "De abajo hacia arriba (eje Z)";
pub const EDITAR_ALINEAR: &str = "Alinear";
pub const ALINEAR_IZQUIERDA: &str = "A la izquierda (X)";
pub const ALINEAR_CENTRO_X: &str = "Al centro en X";
pub const ALINEAR_DERECHA: &str = "A la derecha (X)";
pub const ALINEAR_ADELANTE: &str = "Adelante (Y)";
pub const ALINEAR_CENTRO_Y: &str = "Al centro en Y";
pub const ALINEAR_ATRAS: &str = "Atrás (Y)";
pub const ALINEAR_ABAJO: &str = "Abajo (Z)";
pub const ALINEAR_CENTRO_Z: &str = "Al centro en Z";
pub const ALINEAR_ARRIBA: &str = "Arriba (Z)";
pub const EDITAR_DISTRIBUIR: &str = "Distribuir";
pub const AYUDA_DISTRIBUIR: &str = "Iguala las separaciones entre lo elegido; las dos \
     puntas no se mueven (por ejemplo, base, estantes y techo: los estantes quedan parejos)";
pub const DISTRIBUIR_X: &str = "A lo ancho (X)";
pub const DISTRIBUIR_Y: &str = "A lo profundo (Y)";
pub const DISTRIBUIR_Z: &str = "A lo alto (Z)";

pub const VER_TEMA: &str = "Tema";
pub const VER_VISTAS: &str = "Vistas";
pub const VER_PERSPECTIVA: &str = "Perspectiva";
pub const VER_RAYOS_X: &str = "Rayos X";
pub const VER_SECCION: &str = "Sección";
pub const AYUDA_SECCION: &str = "Plano de sección: corta el mueble en vivo para ver el \
     interior (lo cortado se ve rayado). No cambia el modelo";
pub const SECCION_EJE_X: &str = "Corte de costado: plano perpendicular al eje X (rojo)";
pub const SECCION_EJE_Y: &str = "Corte de frente: plano perpendicular al eje Y (verde)";
pub const SECCION_EJE_Z: &str = "Corte de planta: plano perpendicular al eje Z (azul)";
pub const SECCION_POSICION_AYUDA: &str =
    "Dónde corta, sobre el eje. Arrastrá para recorrer el mueble o escribí la medida";
pub const SECCION_DAR_VUELTA: &str = "⇄";
pub const SECCION_DAR_VUELTA_AYUDA: &str = "Dar vuelta: ver el otro lado del corte";
pub const AYUDA_RAYOS_X: &str =
    "Piezas transparentes, para ver los agujeros y los herrajes que quedan adentro";
pub const VER_SIMULACION: &str = "Ver simulación";
pub const AYUDA_VER_SIMULACION: &str =
    "Las piezas cargadas, deformadas (exagerado) y pintadas según cuánto trabajan";
pub const SIM_EXAGERACION: &str = "Exageración";
pub const SIM_AUTOMATICA: &str = "Automática";
pub const AYUDA_SIM_AUTOMATICA: &str = "La flecha más grande se ve como un 5 % de su luz";
pub const SIM_LEYENDA: &str = "Tensión respecto de la rotura";
pub const SIM_LEYENDA_CERO: &str = "nada";
pub const SIM_LEYENDA_FS3: &str = "FS 3";
pub const SIM_LEYENDA_FS2: &str = "FS 2";
pub const SIM_LEYENDA_VUELCO: &str = "Vuelco: el cubito es el centro de masa, con su \
     vertical hasta el piso; lo verde es la base de apoyo y la franja, el borde por donde \
     volcaría. Los cajones y puertas abiertos se ven como fantasmas.";
pub const SIM_VISOR_ORIENTATIVO: &str = "Deformación exagerada. Resultados orientativos.";
pub const SIM_VISOR_SIN_RESULTADOS: &str =
    "No hay piezas cargadas para mostrar: poné una carga con la herramienta Cargas (K).";
pub const VER_ZOOM_TODO: &str = "Zoom a todo";
pub const VER_ZOOM_SELECCION: &str = "Zoom a la selección";
pub const VER_RENDIMIENTO: &str = "Rendimiento";
pub const VER_REALISTA: &str = "Modo realista";
pub const AYUDA_REALISTA: &str = "Alterna entre el modo técnico (colores planos, liviano) y el realista (veta de la madera, sol y sombra).";
pub const BOTON_REALISTA: &str = "Realista";
pub const VER_CALIDAD: &str = "Calidad del modo realista";
pub const CALIDAD_BAJA: &str = "Baja (sin sombras)";
pub const CALIDAD_MEDIA: &str = "Media";
pub const CALIDAD_ALTA: &str = "Alta (sombras suaves)";
pub const VER_SOLO_ARISTAS: &str = "Solo aristas";
pub const VER_FLECHAS_VETA: &str = "Flechas de veta";
pub const AYUDA_FLECHAS_VETA: &str = "Muestra hacia dónde corre la veta en cada pieza de madera.";

// --- Vistas de cámara ---
pub const VISTA_FRONTAL: &str = "Frontal";
pub const VISTA_POSTERIOR: &str = "Posterior";
pub const VISTA_IZQUIERDA: &str = "Izquierda";
pub const VISTA_DERECHA: &str = "Derecha";
pub const VISTA_SUPERIOR: &str = "Superior";
pub const VISTA_INFERIOR: &str = "Inferior";
pub const VISTA_ISOMETRICA: &str = "Isométrica";
// Rótulos cortos para la barra de herramientas (hasta que haya íconos).
pub const VISTA_CORTA_FRONTAL: &str = "Fr";
pub const VISTA_CORTA_POSTERIOR: &str = "Po";
pub const VISTA_CORTA_IZQUIERDA: &str = "Iz";
pub const VISTA_CORTA_DERECHA: &str = "De";
pub const VISTA_CORTA_SUPERIOR: &str = "Su";
pub const VISTA_CORTA_INFERIOR: &str = "In";
pub const VISTA_CORTA_ISOMETRICA: &str = "Iso";
pub const PROYECCION_PERSPECTIVA: &str = "Perspectiva";
pub const PROYECCION_ORTOGRAFICA: &str = "Ortográfica";
pub const AYUDA_PROYECCION: &str = "Alternar entre perspectiva y ortográfica";

// --- Panel de rendimiento (F12) ---
pub const REND_FPS: &str = "FPS";
pub const REND_CUADRO: &str = "Tiempo por cuadro";
pub const REND_RENDER_3D: &str = "Render 3D (CPU)";
pub const REND_ESCENA: &str = "Armar geometría (CPU)";
pub const REND_COLORES: &str = "Colores y piezas que se mueven";
pub const REND_CSG: &str = "Último corte CSG (hilo aparte)";
pub const REND_PIEZAS: &str = "Piezas";
pub const REND_RESOLUCION: &str = "Resolución del visor";
pub const REND_ANTIALIASING: &str = "Antialiasing";
pub const REND_PLACA: &str = "Placa de video";
pub const REND_BACKEND: &str = "Backend";

// --- Temas ---
pub const TEMA_OSCURO: &str = "Oscuro";
pub const TEMA_CLARO_SKETCHUP: &str = "Claro (tipo SketchUp)";
pub const TEMA_OSCURO_BLENDER: &str = "Oscuro (tipo Blender)";

pub const AYUDA_ACERCA_DE: &str = "Acerca de Garlopa";

// --- Teclas fijas que se muestran en los menús (las demás salen del perfil de atajos) ---
pub const ATAJO_ESC: &str = "Esc";
pub const ATAJO_ENTRAR_GRUPO: &str = "Doble clic";

// --- Perfiles de atajos y editor (Editar → Atajos de teclado…) ---
pub const PERFIL_MODERNO: &str = "Moderno (SketchUp)";
pub const PERFIL_CLASICO: &str = "Clásico (AutoCAD)";
pub const TECLA_CTRL: &str = "Ctrl";
pub const TECLA_SHIFT: &str = "Shift";
pub const TECLA_ALT: &str = "Alt";
pub const ATAJOS_ESCALAR: &str = "Escala (las piezas no se estiran)";
pub const ATAJOS_COPIA: &str = "(copia)";
pub const ATAJOS_SIN_NOMBRE: &str = "Perfil importado";
pub const ATAJOS_ERROR_FORMATO: &str = "El archivo no es un perfil de atajos de Garlopa.";
pub const ATAJOS_ERROR_VERSION: &str =
    "El perfil es de una versión más nueva de Garlopa. Actualizá la app para importarlo.";
pub const ATAJOS_ERROR_LEER: &str = "No se pudo leer el perfil de atajos:";
pub const ATAJOS_ERROR_PREFERENCIA: &str =
    "No se pudieron leer los atajos guardados; se usan los de fábrica.";
pub const MENU_PERFIL_ATAJOS: &str = "Perfil de atajos";
pub const EDITAR_ATAJOS: &str = "Atajos de teclado…";
pub const EDITAR_PREFERENCIAS: &str = "Preferencias…";

// --- Archivo: recientes y datos ---
pub const ARCHIVO_RECIENTES: &str = "Abrir reciente";
pub const ARCHIVO_SIN_RECIENTES: &str = "(todavía no hay)";
pub const ARCHIVO_DATOS: &str = "Datos del proyecto…";
pub const DATOS_TITULO: &str = "Datos del proyecto";
pub const DATOS_AYUDA: &str =
    "Quién hizo el proyecto y en qué escuela. Se guardan dentro del archivo .garlopa.";
pub const DATOS_AUTOR: &str = "Autor";
pub const DATOS_ESCUELA: &str = "Escuela";
pub const DATOS_CREADO: &str = "Creado:";
pub const DATOS_MODIFICADO: &str = "Guardado:";

// --- Preferencias ---
pub const PREF_TITULO: &str = "Preferencias";
pub const PREF_APARIENCIA: &str = "Apariencia";
pub const PREF_CALIDAD_AYUDA: &str =
    "Sombras y suavizado del modo realista. En una PC vieja, baja.";
pub const PREF_GUARDADO: &str = "Guardado";
pub const PREF_AUTOGUARDADO: &str = "Copia de recuperación cada";
pub const PREF_MINUTOS: &str = " min";
pub const PREF_AUTOGUARDADO_AYUDA: &str =
    "Cada cuánto se guarda una copia por si la app se cierra de golpe. No reemplaza a Guardar.";
pub const PREF_LIMPIAR_RECIENTES: &str = "Vaciar la lista de recientes";
pub const PREF_RECORDADOS: &str = "Para los proyectos nuevos";
pub const PREF_RECORDADOS_AYUDA: &str =
    "Se proponen en Datos del proyecto y en el rótulo de los planos.";
pub const PREF_PROFESOR: &str = "Profesor";
pub const PREF_OTRAS: &str = "Más";
pub const ATAJOS_TITULO: &str = "Atajos de teclado";
pub const ATAJOS_PERFIL: &str = "Perfil:";
pub const ATAJOS_DUPLICAR: &str = "Duplicar";
pub const ATAJOS_DUPLICAR_AYUDA: &str =
    "Hace una copia del perfil para cambiarla sin perder el original.";
pub const ATAJOS_RENOMBRAR: &str = "Nombre:";
pub const ATAJOS_RESTAURAR: &str = "Restaurar";
pub const ATAJOS_RESTAURAR_AYUDA: &str = "Vuelve las teclas a las de fábrica del perfil.";
pub const ATAJOS_BORRAR: &str = "Borrar perfil";
pub const ATAJOS_IMPORTAR: &str = "Importar…";
pub const ATAJOS_EXPORTAR: &str = "Exportar…";
pub const ATAJOS_LINEA: &str = "Mostrar la línea de comandos (estilo AutoCAD)";
pub const ATAJOS_LINEA_AYUDA: &str = "Con la línea visible, lo que escribís va a la línea: \
    las teclas sin Ctrl ni Alt no funcionan como atajos.";
pub const ATAJOS_AGREGAR: &str = "+";
pub const ATAJOS_AGREGAR_AYUDA: &str = "Agregar una tecla";
pub const ATAJOS_QUITAR_AYUDA: &str = "Clic para quitar esta tecla";
pub const ATAJOS_APRETA: &str = "Apretá la combinación… (Esc cancela)";
pub const ATAJOS_RESERVADA: &str =
    "Esa tecla la usa Garlopa (Esc, Enter, Retroceso y las flechas) y no se puede asignar.";
pub const ATAJOS_CONFLICTO: &str = "También la usa:";
pub const ATAJOS_TAPADA: &str =
    "Con la línea de comandos visible, esta tecla se escribe en la línea.";
pub const ATAJOS_HAY_CONFLICTOS: &str =
    "Hay teclas repetidas (en rojo): solo anda la primera acción.";
pub const ATAJOS_FIJOS: &str = "Fijos: Esc cancela, Enter aplica la medida, las flechas bloquean a un eje y el doble clic entra en un grupo.";
pub const ATAJOS_FILTRO: &str = "Perfil de atajos de Garlopa";
pub const ATAJOS_TITULO_IMPORTAR: &str = "Importar perfil de atajos";
pub const ATAJOS_TITULO_EXPORTAR: &str = "Exportar perfil de atajos";
pub const ATAJOS_IMPORTADO: &str = "Perfil importado:";
pub const ATAJOS_IGNORADAS: &str = "Se saltearon {} teclas o acciones que no se entendieron.";
pub const ATAJOS_EXPORTADO: &str = "Perfil exportado en";
pub const ATAJOS_ERROR_ESCRIBIR: &str = "No se pudo guardar el perfil:";

/// Nombre de una tecla para mostrar en la interfaz.
pub fn nombre_tecla(tecla: egui::Key) -> &'static str {
    use egui::Key;
    match tecla {
        Key::Space => "Espacio",
        Key::Delete => "Supr",
        Key::Escape => "Esc",
        Key::Insert => "Insert",
        Key::Home => "Inicio",
        Key::End => "Fin",
        Key::PageUp => "RePág",
        Key::PageDown => "AvPág",
        Key::Backspace => "Retroceso",
        Key::ArrowUp => "Flecha arriba",
        Key::ArrowDown => "Flecha abajo",
        Key::ArrowLeft => "Flecha izquierda",
        Key::ArrowRight => "Flecha derecha",
        otra => otra.symbol_or_name(),
    }
}

// --- Línea de comandos (perfil Clásico) ---
pub const LINEA_COMANDO: &str = "Comando:";
pub const LINEA_O_RELATIVA: &str = "(o escribí @x,y,z y Enter)";
pub const LINEA_ZOOM_OPCIONES: &str = "[Extensión (E) / Selección (S)] <E>:";
pub const LINEA_BORRAR_ELEGI: &str = "Elegí lo que querés borrar y apretá Enter.";
pub const LINEA_DESCONOCIDO: &str = "Comando desconocido:";
pub const LINEA_CANCELADO: &str = "*Cancelado*";
pub const LINEA_ESPEJO_EJE: &str = "MIRROR: ¿en qué eje? [X / Y / Z] <X>:";
pub const LINEA_ESPEJO_COPIA: &str = "¿Dejar el original? [Sí (S) / No (N)] <S>:";
pub const LINEA_ESPEJO_ELEGI: &str = "Primero elegí lo que querés espejar (clic sobre la pieza).";
pub const LINEA_CAPAS: &str = "LAYER: las capas se llaman etiquetas. Creálas, apagálas y ponéselas a las piezas en el panel Etiquetas.";
pub const LINEA_MATRIZ: &str = "ARRAY: hacé una copia (clic o @x,y,z) y después escribí la cantidad, por ejemplo x4 (4 copias seguidas) o /4 (4 repartidas).";
pub const LINEA_RELATIVA_ERROR: &str = "Escribí el desplazamiento como @x,y,z o @x,y (por ejemplo @100,0,0), con punto decimal. Escribiste:";
pub const LINEA_NADA_ELEGIDO: &str = "Primero elegí lo que querés mover (clic sobre la pieza).";
pub const LINEA_AYUDA: &str = "Línea de comandos: M mover, CO copiar, RO rotar, DI distancia, DIM acotar, Z zoom, E borrar, AR matriz, MI espejo, U deshacer. Enter o la barra espaciadora repite el último; Esc cancela.";

// --- Pestañas ---
pub const PESTANA_VISOR: &str = "Visor 3D";
pub const PESTANA_PROPIEDADES: &str = "Propiedades";
pub const PESTANA_ARBOL: &str = "Árbol de piezas";
pub const PESTANA_MATERIALES: &str = "Materiales";
pub const PESTANA_UNIONES: &str = "Herrajes y ensambles";
pub const PESTANA_ETIQUETAS: &str = "Etiquetas";

// --- Habitación ---
pub const VER_HABITACION: &str = "Habitación…";
pub const VER_MOSTRAR_HABITACION: &str = "Mostrar la habitación";
pub const HAB_TITULO: &str = "Habitación";
pub const HAB_SIN: &str = "Todavía no hay habitación. Sirve para ver cómo queda el mueble, para ver si las puertas y los cajones chocan contra la pared y para saber si el anclaje antivuelco tiene una pared detrás.";
pub const HAB_CREAR: &str = "Crear alrededor del mueble";
pub const HAB_VISIBLE: &str = "Mostrar (apagada no se dibuja ni choca)";
pub const HAB_ANCHO: &str = "Ancho (X)";
pub const HAB_PROFUNDIDAD: &str = "Profundidad (Y)";
pub const HAB_ALTO: &str = "Alto";
pub const HAB_ESPESOR: &str = "Espesor de pared";
pub const HAB_ESQUINA_X: &str = "Esquina X";
pub const HAB_ESQUINA_Y: &str = "Esquina Y";
pub const HAB_ESQUINA_AYUDA: &str = "Dónde está la esquina interior izquierda del frente. Las medidas son interiores, de pared a pared.";
pub const HAB_PAREDES: &str = "Paredes:";
pub const HAB_FONDO: &str = "Fondo";
pub const HAB_IZQUIERDA: &str = "Izquierda";
pub const HAB_DERECHA: &str = "Derecha";
pub const HAB_FRENTE: &str = "Frente";
pub const HAB_PISO: &str = "Piso";
pub const HAB_ZOCALO: &str = "Zócalo: alto";
pub const HAB_ZOCALO_AYUDA: &str =
    "Con alto 0 no hay zócalo. Un mueble contra la pared lo tiene que salvar.";
pub const HAB_ZOCALO_ESPESOR: &str = "espesor";
pub const HAB_ABERTURAS: &str = "Puertas y ventanas";
pub const HAB_ABERTURAS_AYUDA: &str =
    "«Desde» se mide desde la esquina que queda a la izquierda mirando la pared desde adentro.";
pub const HAB_PARED: &str = "Pared";
pub const HAB_DESDE: &str = "Desde";
pub const HAB_ANCHO_ABERTURA: &str = "Ancho";
pub const HAB_ALTO_ABERTURA: &str = "Alto";
pub const HAB_ANTEPECHO: &str = "Antepecho";
pub const HAB_PUERTA: &str = "Puerta";
pub const HAB_VENTANA: &str = "Ventana";
pub const HAB_BORRAR_ABERTURA: &str = "Sacar esta abertura";
pub const HAB_AGREGAR_PUERTA: &str = "Agregar puerta";
pub const HAB_AGREGAR_VENTANA: &str = "Agregar ventana";
pub const HAB_NO_ENTRA: &str =
    "No entra en ninguna pared: achicá otra abertura o agrandá la habitación.";
pub const HAB_INVALIDA: &str = "Así no se puede: revisá que las medidas no sean 0 y que cada puerta o ventana entre en su pared, sin pisarse con otra ni pasar del alto.";
pub const HAB_AL_FONDO: &str = "Mueble contra el fondo";
pub const HAB_AL_FONDO_AYUDA: &str =
    "Corre la habitación para que la pared del fondo quede pegada a la parte de atrás del mueble.";
pub const HAB_QUITAR: &str = "Quitar la habitación";
pub const ACCION_HABITACION: &str = "Cambiar la habitación";
pub const ACCION_HABITACION_CREAR: &str = "Crear la habitación";
pub const ACCION_HABITACION_QUITAR: &str = "Quitar la habitación";
pub const DOCK_CERRAR: &str = "Cerrar";
pub const DOCK_SOLTAR: &str = "Soltar en una ventana";
pub const DOCK_OCULTAR_BARRA: &str = "Ocultar la barra de pestañas";
pub const DOCK_MOSTRAR_BARRA: &str = "Mostrar la barra de pestañas";
pub const DOCK_NO_SE_CIERRA: &str = "Acá hay una pestaña que no se cierra.";
pub const DOCK_CERRAR_VENTANA: &str = "Cerrar la ventana";
pub const DOCK_CERRAR_VENTANA_AYUDA: &str = "Clic derecho para cerrar esta ventana.";
pub const DOCK_MINIMIZAR: &str = "Minimizar";
pub const DOCK_EXPANDIR: &str = "Expandir";
pub const DOCK_AGREGAR: &str = "Agregar";
pub const VER_PANELES: &str = "Paneles";
pub const VER_RESTABLECER_PANELES: &str = "Restablecer disposición";
pub const AYUDA_RESTABLECER_PANELES: &str =
    "Vuelve a acomodar los paneles como al instalar la app, con todos abiertos.";

// --- Etiquetas (capas) ---
pub const ETIQUETA_NUEVA: &str = "Etiqueta";
pub const ETIQUETAS_AYUDA: &str = "Las etiquetas agrupan piezas para ocultarlas o mostrarlas juntas, como las capas de AutoCAD. El ojo las apaga; doble clic en el nombre lo cambia.";
pub const ETIQUETAS_NUEVA: &str = "Nueva etiqueta";
pub const ETIQUETAS_TODAS: &str = "Mostrar todas";
pub const ETIQUETAS_VACIO: &str =
    "Todavía no hay etiquetas. Creá una y ponésela a las piezas seleccionadas.";
pub const ETIQUETAS_PONER: &str = "Poner";
pub const ETIQUETAS_PONER_AYUDA: &str = "Les pone esta etiqueta a las piezas seleccionadas.";
pub const ETIQUETAS_ELEGIR: &str = "Elegir";
pub const ETIQUETAS_ELEGIR_AYUDA: &str = "Selecciona las piezas visibles que tienen esta etiqueta.";
pub const ETIQUETAS_BORRAR: &str = "🗑";
pub const ETIQUETAS_BORRAR_AYUDA: &str = "Borra la etiqueta. Sus piezas quedan, sin etiqueta.";
pub const ETIQUETAS_RENOMBRAR_AYUDA: &str = "Doble clic para cambiar el nombre.";
pub const ACCION_ETIQUETA_NUEVA: &str = "Nueva etiqueta";
pub const ACCION_RENOMBRAR_ETIQUETA: &str = "Renombrar etiqueta";
pub const ACCION_MOSTRAR_ETIQUETA: &str = "Mostrar etiqueta";
pub const ACCION_OCULTAR_ETIQUETA: &str = "Ocultar etiqueta";
pub const ACCION_BORRAR_ETIQUETA: &str = "Borrar etiqueta";
pub const ACCION_PONER_ETIQUETA: &str = "Poner etiqueta";
pub const ACCION_COLOR: &str = "Cambiar color";
pub const PROP_ETIQUETA: &str = "Etiqueta";
pub const PROP_ETIQUETA_AYUDA: &str =
    "La etiqueta (capa) de la pieza. Se apagan y prenden en el panel Etiquetas.";
pub const PROP_SIN_ETIQUETA: &str = "Sin etiqueta";
pub const PROP_ETIQUETA_NUEVA: &str = "Nueva etiqueta…";
pub const PROP_COLOR: &str = "Color";
pub const PROP_COLOR_AYUDA: &str =
    "Color de identificación: pinta la pieza en el visor para reconocerla. No cambia el material.";
pub const PROP_COLOR_MATERIAL: &str = "Material";
pub const PROP_COLOR_MATERIAL_AYUDA: &str = "Sin color propio: se ve con el color del material.";
pub const PROP_COLOR_ELEGIR: &str = "Pintar la pieza con este color";

// --- Panel Herrajes y ensambles ---
pub const UNIONES_VACIO: &str =
    "Seleccioná dos piezas que se toquen (Ctrl + clic) para ver cómo se pueden unir.";
pub const UNIONES_CONTACTO: &str = "Contacto:";
pub const CONTACTO_NINGUNO: &str = "no se tocan";
pub const CONTACTO_NINGUNO_AYUDA: &str = "Para unirlas, una tiene que apoyar contra la otra \
     (con medio milímetro de tolerancia) o estar metida en ella (para una ranura o un \
     rebaje), y con los bordes paralelos.";
pub const CONTACTO_CARA_CARA: &str = "cara contra cara";
pub const CONTACTO_A_TOPE_T: &str = "a tope en T (el canto de una contra la cara de la otra)";
pub const CONTACTO_A_TOPE_L: &str = "a tope en L (esquina, al ras del borde)";
pub const CONTACTO_CANTO_CANTO: &str = "canto contra canto";
pub const CONTACTO_ENCASTRADA: &str = "metida en la otra (para una ranura)";
pub const CONTACTO_ENCASTRADA_AL_BORDE: &str =
    "metida en la otra, al ras de un borde (para un rebaje o una espiga)";
pub const CONTACTO_PASANTE: &str = "una atraviesa a la otra (para una espiga pasante)";
pub const CONTACTO_CON_LUZ: &str = "enfrentadas, con luz (cajón o puerta interior)";
pub const CONTACTO_CRUZADA_ESQUINA: &str = "cruzadas en esquina, al mismo nivel";
pub const CONTACTO_CRUZADA_T: &str = "cruzadas en T, al mismo nivel";
pub const CONTACTO_CRUZADA_CRUZ: &str = "cruzadas en cruz, al mismo nivel";
pub const CONTACTO_ESQUINA_CAJA: &str =
    "esquina de caja: se cruzan en la punta, una al ras de la otra";
pub const CONTACTO_LUZ: &str = "luz de";
pub const UNIONES_EXISTENTES: &str = "Uniones";
pub const UNIONES_AGREGAR: &str = "Agregar una unión";
pub const UNIONES_SIN_DATOS: &str = "No hay datos para estas piezas (por ejemplo, ningún tarugo de la tabla sirve para este espesor).";
pub const UNIONES_SIN_PRE_AGUJERO: &str = "Sin pre-agujero: ninguna fuente da el número para este tornillo. \
     El Wood Handbook recomienda cerca del 70 % del diámetro de la raíz de la rosca en maderas \
     blandas y del 90 % en duras: medí la raíz y cargalo.";
pub const UNIONES_SIN_AVELLANADO: &str = "Sin avellanado: falta el diámetro de la cabeza de este tornillo. Si es fresado, medilo y cargalo.";
pub const UNIONES_NO_SIRVE_A_TOPE: &str =
    "Esta unión es para piezas a tope: el canto de una contra la cara de la otra.";
pub const UNIONES_NO_SIRVE_RANURA: &str = "Para una ranura, meté una pieza en la otra lo que \
     tiene que entrar (por ejemplo, el fondo 8 mm en el lateral), lejos de los bordes.";
pub const UNIONES_NO_SIRVE_REBAJE: &str = "Para un rebaje, meté una pieza en la otra lo que \
     tiene que entrar, al ras de un borde (por ejemplo, el fondo en el borde de atrás del lateral).";
pub const UNIONES_NO_SIRVE_BISAGRAS: &str = "Las bisagras son para una puerta: delante del \
     lateral, apoyada en su canto (superpuesta), o entre los laterales con unos milímetros de luz \
     (interior).";
pub const UNIONES_NO_SIRVE_CORREDERAS: &str = "La corredera va entre el lateral y el costado del \
     cajón, paralelos y separados por la luz de la corredera (12,7 mm).";
pub const UNIONES_NO_SIRVE_CAJA_ESPIGA: &str = "Para caja y espiga, meté la pieza que lleva la \
     espiga en la otra lo que tiene que entrar, con todo su espesor adentro.";
pub const UNIONES_NO_SIRVE_CAJA_ESPIGA_PASANTE: &str = "Para una espiga pasante, la pieza que \
     lleva la espiga tiene que atravesar la otra de lado a lado.";
pub const UNIONES_NO_SIRVE_MEDIA_MADERA: &str = "Para una media madera, cruzá dos piezas del \
     mismo espesor al mismo nivel, una encima de la otra (en esquina, en T o en cruz, según \
     la que elijas).";
pub const UNIONES_NO_SIRVE_ENCOLADO: &str = "Para encolar, las piezas se tienen que tocar a \
     tope (el canto de una contra la cara de la otra) o cara contra cara.";
pub const UNIONES_NO_SIRVE_RANURA_ESTANTE: &str = "Meté el estante en el lateral lo que tiene \
     que entrar (por ejemplo, 6 mm), lejos de los bordes.";
pub const UNIONES_NO_SIRVE_RANURA_LENGUETA: &str = "Para ranura y lengüeta, meté una pieza en \
     la otra lo que tiene que entrar la lengüeta, con todo su espesor adentro.";
pub const UNIONES_NO_SIRVE_HORQUILLA: &str = "Para una horquilla, cruzá dos piezas del mismo \
     espesor al mismo nivel, en esquina o en T.";
pub const UNIONES_NO_SIRVE_ESQUINA_CAJA: &str = "Es para la esquina de una caja: las dos tablas \
     se cruzan en la punta, superpuestas en todo el espesor de cada una y al ras por fuera.";
pub const UNIONES_NO_SIRVE_INGLETE: &str = "Para un inglete, cruzá dos piezas en esquina, \
     superpuestas en la punta: el corte va en la diagonal del cruce.";
pub const UNIONES_OTRAS: &str = "Otras uniones (no sirven para cómo se tocan estas piezas)";
pub const UNIONES_CORREDERA_SIN_AGUJEROS_CAJON: &str = "Los agujeros del costado del cajón no \
     se dibujan: las hojas técnicas no dan su posición. Ubicalos con la corredera en la mano.";
pub const UNIONES_BISAGRA_INTERIOR_RETIRO: &str = "En una puerta interior, verificá el retiro de \
     la base con el catálogo de la bisagra: los datos son los de la puerta superpuesta.";
// --- Validaciones en vivo (avisos de las uniones) ---
// Cada `{}` se reemplaza, en orden, por un número.
pub const AVISOS_TITULO: &str = "Avisos";
pub const AVISOS_DEL_PROYECTO: &str = "Avisos del proyecto";
pub const AVISOS_ARREGLAR: &str = "Arreglar";
pub const AVISOS_ARREGLAR_AYUDA: &str = "Cambia las medidas de la unión a las recomendadas. Se \
     puede deshacer.";
pub const AVISOS_VER: &str = "Ver";
pub const AVISOS_VER_AYUDA: &str = "Selecciona las dos piezas de la unión.";
pub const AVISOS_UNO: &str = "1 aviso";
pub const AVISOS_VARIOS: &str = "{} avisos";
pub const AVISOS_BARRA_AYUDA: &str = "Hay uniones con problemas. Clic para ver el primero en el \
     panel Herrajes y ensambles.";
pub const AVISO_UNION_SUELTA: &str =
    "Las piezas ya no se tocan: la unión no corta nada. Volvé a juntarlas o borrala.";
pub const AVISO_UNION_NO_COMPATIBLE: &str =
    "Esta unión no sirve para cómo se tocan ahora las piezas:";
pub const AVISO_TARUGO_ATRAVIESA: &str =
    "El agujero del tarugo ({} mm) atraviesa la pieza de {} mm: se vería del otro lado.";
pub const AVISO_TARUGO_MUY_HONDO: &str = "El tarugo entra {} mm en la cara; con más de 2/3 del \
     espesor ({} mm) puede marcar o romper la otra cara.";
pub const AVISO_TARUGO_MUY_GRUESO: &str = "Un tarugo de Ø {} es grueso para este canto (hasta {} \
     mm, 0,6 del espesor): puede rajarlo.";
pub const AVISO_TARUGO_MUY_LARGO: &str =
    "El tarugo de {} mm no entra en las piezas: cabe hasta {} mm.";
pub const AVISO_TORNILLO_NO_LLEGA: &str =
    "El tornillo de {} mm no pasa de la pieza de {} mm: no agarra la otra.";
pub const AVISO_TORNILLO_POCA_ROSCA: &str = "El tornillo entra {} mm en la otra pieza; se \
     recomiendan 7 diámetros ({} mm) para que agarre.";
pub const AVISO_TORNILLO_CERCA_DEL_EXTREMO: &str = "Hay un tornillo a {} mm de la punta; a \
     menos de un espesor ({} mm) la pieza puede rajarse.";
pub const AVISO_TORNILLO_CERCA_DEL_CANTO: &str = "Los tornillos quedan a {} mm del canto de la \
     pieza que sujetan; a menos de medio espesor ({} mm) puede rajarse.";
pub const AVISO_TORNILLO_SIN_PRE_AGUJERO: &str = "Tornillo en el canto de MDF o aglomerado sin \
     pre-agujero: el tablero se abre. Cargá el pre-agujero.";
pub const AVISO_TORNILLO_EN_MELAMINA: &str = "Un tornillo común en el canto de melamina agarra \
     poco y abre el tablero: mejor confirmat, minifix o tarugos.";
pub const AVISO_MINIFIX_PLACA_FINA: &str =
    "La placa mide {} mm: el minifix pide al menos {} mm para la excéntrica.";
pub const AVISO_ESPIGA_GRUESA: &str = "La espiga mide {} mm, más de 1/3 del espesor ({} mm): \
     las paredes de la caja quedan finas y pueden rajarse.";
pub const AVISO_CAJA_AL_EXTREMO: &str = "La caja llega a la punta de la pieza: queda abierta y \
     la espiga no traba. Dejá madera de más en la punta (se corta después) o usá una horquilla.";
pub const AVISO_REBAJE_FUERA: &str =
    "El rebaje entra el {} % del espesor; lo recomendado es de {} a {} %.";
pub const AVISO_CAZOLETA_CHOCA: &str = "La cazoleta se cruza con otra perforación de la puerta: \
     corré la bisagra o la otra unión.";
pub const AVISO_BISAGRA_COTA_C: &str = "Cota C de {} mm: la bisagra admite de {} a {} mm.";
pub const AVISO_POCAS_BISAGRAS: &str =
    "Para una puerta de este alto, Blum pide {} bisagras (hay {}).";
pub const AVISO_BISAGRAS_JUNTAS: &str = "Las bisagras de las puntas quedan a {} mm; Blum pide \
     más que el ancho de la puerta ({} mm).";
pub const AVISO_CORREDERA_LUZ: &str =
    "Entre el costado y el lateral hay {} mm; la corredera pide de {} a {} mm.";
pub const AVISO_CORREDERA_LARGA: &str = "La corredera de {} mm no entra en el costado de {} mm.";
pub const AVISO_VETA_CRUZADA: &str = "Maderas macizas encoladas a veta cruzada en {} mm: la \
     madera se mueve y puede rajar o despegarse (criterio del proyecto: hasta {} mm).";
pub const AVISO_GALLETA_GRANDE: &str = "El canto mide {} mm y esta galleta pide al menos {} \
     mm (Lamello): la ranura lo debilita o sale por la cara. Usá una galleta más chica.";
pub const AVISO_COLA_PENDIENTE: &str = "La cola de milano tiene pendiente 1:{}; Fairham la da \
     entre 1:{} y 1:{}. Más abierta se rompe la punta; más cerrada no traba.";
pub const AVISO_COLAS_NO_ENTRAN: &str = "Las colas no entran en el cruce con esos pines: \
     probá con menos colas o con pines más angostos.";
pub const AVISO_CANALETA_HONDA: &str = "La canaleta entra {} mm en el lateral; más de {} mm \
     (la mitad del espesor) lo debilita (Fine Woodworking).";
pub const AVISO_LENGUETA_HONDA: &str = "La lengüeta entra {} mm en la cara; con más de 2/3 del \
     espesor ({} mm) la ranura puede salir del otro lado.";
pub const AVISO_ENCOLADO_TESTA: &str = "Encolada por la testa (la punta) de una madera maciza: \
     la cola casi no agarra ahí. Sumá tarugos, galletas o una espiga.";
pub const UNIONES_EDITAR: &str = "Editar";
pub const UNIONES_BORRAR: &str = "Borrar";
pub const UNIONES_NUEVA: &str = "Unión nueva";
pub const UNIONES_EDITANDO: &str = "Editando";
pub const UNIONES_VISTA_PREVIA: &str =
    "Vista previa en rayos X: los herrajes nuevos se ven resaltados.";
pub const UNIONES_MEDIDAS_INVALIDAS: &str =
    "Revisá las medidas: tienen que ser positivas y el tarugo tiene que entrar en las dos piezas.";
pub const UNIONES_APLICAR: &str = "Aplicar";
pub const UNIONES_CANCELAR: &str = "Cancelar";
pub const UNIONES_DE_LA_PIEZA: &str = "Uniones de esta pieza";
pub const UNIONES_PIEZA_SIN_UNIONES: &str = "Esta pieza no tiene uniones.";
pub const UNIONES_PARA_EDITAR: &str = "Para cambiar una unión, seleccioná las dos piezas que une.";
pub const TIRADORES_TITULO: &str = "Tiradores";
pub const TIRADORES_MODELO: &str = "Modelo";
pub const TIRADORES_AGREGAR: &str = "Agregar tirador";
pub const TIRADORES_AGREGAR_AYUDA: &str = "En un cajón va al centro del frente; en una puerta, vertical y cerca del canto libre. Después lo podés mover.";
pub const TIRADORES_SIN_DATOS: &str =
    "No hay modelos de tirador con medidas y fuente en los datos todavía.";
pub const TIRADORES_NINGUNO: &str = "Esta pieza no tiene tiradores.";
pub const TIRADORES_GIRAR: &str = "Girar 90°";
pub const TIRADORES_OTRA_CARA: &str = "Pasar a la otra cara";
pub const TIRADORES_BORRAR: &str = "Borrar";
pub const TIRADORES_POSICION_AYUDA: &str =
    "Posición del centro, medida desde la esquina de la pieza.";
pub const DESC_AGREGAR_TIRADOR: &str = "Agregar tirador";
pub const DESC_EDITAR_TIRADOR: &str = "Mover tirador";
pub const DESC_BORRAR_TIRADOR: &str = "Borrar tirador";

/// El nombre de un eje de la pieza para mover un tirador sobre su cara.
pub fn eje_de_pieza(eje: usize) -> &'static str {
    match eje {
        0 => "A lo largo",
        1 => "A lo ancho",
        _ => "En el espesor",
    }
}
pub const UBICACION: &str = "Ubicación:";
pub const UBICACION_PAREJO: &str = "Repartir parejo";
pub const UBICACION_A_MANO: &str = "A mano";
pub const UBICACION_A_MANO_AYUDA: &str = "Ubicás cada elemento: acá con su distancia, o en el visor \
     arrastrándolo. Un clic sobre la línea del contacto agrega uno y Supr saca el elegido.";
pub const UBICACION_SIN_CONTACTO: &str = "Las piezas no se tocan: no hay dónde ubicarlos.";
pub const UBICACION_DESDE: &str =
    "Distancia desde el extremo inicial del contacto (el del punto verde en el visor):";
pub const UBICACION_SACAR: &str = "Sacar este";
pub const UBICACION_AGREGAR: &str = "Agregar uno";
pub const UNIONES_FUERA_DEL_CONTACTO: &str = "quedaron fuera del contacto (¿se achicó una pieza?): no se agujerean hasta que los vuelvas a ubicar.";
pub const UNION_A_MANO_CORTO: &str = " (a mano)";
pub const ERROR_FUERA_DEL_CONTACTO: &str = "Esa distancia queda fuera del contacto, que mide";
pub const MENSAJE_QUEDA_UNO: &str =
    "Una unión necesita al menos un elemento: para sacarla entera, usá Borrar en el panel.";
pub const ERROR_MEDIDA_DISTANCIA: &str =
    "Escribí una sola distancia, en mm desde el extremo inicial del contacto (por ejemplo, 64).";
pub const UNION_TARUGOS: &str = "Tarugos";
pub const UNION_TORNILLOS: &str = "Tornillos";
pub const UNION_RANURA: &str = "Ranura";
pub const UNION_REBAJE: &str = "Rebaje";
pub const UNION_RANURA_AYUDA: &str = "Canaleta en la pieza que recibe, donde entra la otra: \
     típica para el fondo de un mueble. Su profundidad es lo que la pieza está metida.";
pub const UNION_REBAJE_AYUDA: &str = "Escalón en el borde de la pieza que recibe, donde apoya \
     la otra. Fine Woodworking recomienda entre 1/3 y 2/3 del espesor.";
pub const CANALETA_MEDIDAS: &str = "Corte:";
pub const CANALETA_PROFUNDIDAD: &str = "de";
pub const CANALETA_AYUDA: &str = "El largo, el ancho y la profundidad salen de cuánto está \
     metida una pieza en la otra: para cambiarlos, mové o cambiá la pieza.";
pub const PARAM_HOLGURA_CANALETA: &str = "Holgura";
pub const PARAM_HOLGURA_CANALETA_AYUDA: &str = "Cuánto más ancho que la pieza se corta \
     (en total, mitad a cada lado), para que entre sin forzar. 0 = justo.";
pub const UNION_MINIFIX: &str = "Minifix";
pub const UNION_TORNILLO_OCULTO: &str = "Tornillo oculto";
pub const UNION_SISTEMA_32: &str = "Soportes de estante (sistema 32)";
pub const UNION_MINIFIX_CORTO: &str = "minifix Ø";
pub const UNION_TORNILLO_OCULTO_CORTO: &str = "tornillos ocultos";
pub const UNION_SISTEMA_32_CORTO: &str = "soportes de estante (sistema 32)";
pub const UNION_MINIFIX_AYUDA: &str = "Excéntrica de Ø 15 en la cara de la pieza que apoya \
     el canto y perno en la cara de la otra: se arma y se desarma con un destornillador.";
pub const UNION_TORNILLO_OCULTO_AYUDA: &str = "Tornillo inclinado desde una cajera en la cara \
     de la pieza que topa (con plantilla tipo pocket). No se ve desde afuera.";
pub const UNION_SISTEMA_32_AYUDA: &str = "Agujeros de Ø 5 en el lateral, debajo del estante, \
     con un perno soporte en cada uno: el estante queda apoyado y se puede mover.";
pub const UNIONES_NO_SIRVE_SISTEMA_32: &str = "Los soportes son para un estante a tope entre \
     laterales (en T), apoyado en la cara del lateral.";
pub const UNION_BISAGRAS: &str = "Bisagras de cazoleta";
pub const UNION_BISAGRAS_CORTO: &str = "bisagras codo";
pub const UNION_BISAGRAS_AYUDA: &str = "Cazoleta de Ø 35 en la cara de atrás de la puerta y la \
     base en dos agujeros del lateral. El codo y la cota C salen de cuánto cubre la puerta el \
     canto del lateral; la cantidad, del alto de la puerta (Blum).";
pub const UNION_CORREDERAS: &str = "Corredera telescópica";
pub const UNION_CORREDERAS_CORTO: &str = "corredera de";
pub const UNION_CORREDERAS_AYUDA: &str = "Una corredera por costado: el largo comercial que \
     entra en el costado y los tornillos en agujeros del sistema 32 del lateral (Accuride 3832).";
pub const UNION_CAJA_ESPIGA_CIEGA: &str = "Caja y espiga ciega";
pub const UNION_CAJA_ESPIGA_PASANTE: &str = "Caja y espiga pasante";
pub const UNION_CAJA_ESPIGA_AYUDA: &str = "La parte de una pieza metida en la otra se \
     adelgaza a 1/3 de su espesor (la espiga) y entra en un hueco de la otra (la caja).";
pub const UNION_MEDIA_MADERA_ESQUINA: &str = "Media madera en esquina";
pub const UNION_MEDIA_MADERA_T: &str = "Media madera en T";
pub const UNION_MEDIA_MADERA_CRUZ: &str = "Media madera en cruz";
pub const UNION_MEDIA_MADERA_AYUDA: &str = "A cada pieza se le saca la mitad del espesor en el \
     cruce, y quedan al mismo nivel.";
pub const UNION_A_TOPE_ENCOLADO: &str = "A tope encolado";
pub const UNION_A_TOPE_ENCOLADO_AYUDA: &str = "Solo cola, sin cortes. Agarra bien cara contra \
     cara o canto contra canto; en la testa casi no agarra.";
pub const UNION_RANURA_ESTANTE: &str = "Ranura para estante";
pub const UNION_RANURA_ESTANTE_AYUDA: &str = "Canaleta en la cara del lateral donde entra el \
     estante entero. Fine Woodworking: 1/3 del espesor del lateral, nunca más de la mitad. Su \
     profundidad es lo que el estante está metido.";
pub const UNION_RANURA_LENGUETA: &str = "Ranura y lengüeta";
pub const UNION_RANURA_LENGUETA_AYUDA: &str = "La parte de una pieza metida en la otra se \
     adelgaza a 1/3 de su espesor, centrada (la lengüeta), y entra en una ranura de la otra a \
     todo lo largo (Popular Woodworking).";
pub const UNION_LENGUETA_SUELTA: &str = "Lengüeta suelta";
pub const UNION_LENGUETA_SUELTA_AYUDA: &str = "A tope: una ranura en cada pieza, a todo lo \
     largo, y una tira de madera encolada que entra la mitad en cada una.";
pub const UNION_GALLETAS: &str = "Galletas";
pub const UNION_GALLETAS_CORTO: &str = "galletas de";
pub const UNION_GALLETAS_AYUDA: &str = "A tope: ranuras de 4 mm hechas con la galletera en las \
     dos piezas, con una galleta de madera prensada en cada una. Se propone la más grande que \
     entra en el canto (Lamello) y una cada 152 a 254 mm (DeWalt).";
pub const UNION_HORQUILLA: &str = "Horquilla";
pub const UNION_HORQUILLA_AYUDA: &str = "En el cruce, una pieza queda con una espiga de 1/3 del \
     espesor en el medio y la otra con una horquilla que la abraza (Fairham).";
pub const UNION_DEDOS: &str = "Unión de dedos";
pub const UNION_DEDOS_AYUDA: &str = "La esquina se parte en dedos rectos alternados entre las \
     dos tablas, de la mitad del espesor cada uno (Fine Woodworking).";
pub const UNION_COLA_MILANO_PASANTE: &str = "Cola de milano pasante";
pub const UNION_COLA_MILANO_PASANTE_AYUDA: &str = "Colas en una tabla y pines en la otra, con \
     los costados inclinados: la esquina traba en un sentido. Se ven de los dos lados. \
     Pendiente de 1:8 a 1:6 (Fairham).";
pub const UNION_COLA_MILANO_CIEGA: &str = "Cola de milano ciega";
pub const UNION_COLA_MILANO_CIEGA_AYUDA: &str = "Como la pasante, pero la tabla de los pines \
     tapa las colas con un solape (6,35 mm, Fairham): desde el frente no se ven. La de los \
     frentes de cajón.";
pub const UNION_COLA_MILANO_DESLIZANTE: &str = "Cola de milano deslizante";
pub const UNION_COLA_MILANO_DESLIZANTE_AYUDA: &str = "Como la ranura para estante, pero con los \
     costados inclinados: el estante entra deslizando y no se separa. Entre 1/3 y 1/2 del \
     espesor del lateral (Canadian Woodworking).";
pub const UNION_INGLETE_SIMPLE: &str = "Inglete";
pub const UNION_INGLETE_SIMPLE_AYUDA: &str = "Las dos piezas cortadas en la diagonal del cruce \
     (a 45° en una esquina recta): no se ve la testa. Encolado solo es débil.";
pub const UNION_INGLETE_LENGUETA: &str = "Inglete con lengüeta";
pub const UNION_INGLETE_LENGUETA_AYUDA: &str = "Inglete con una tira de madera que atraviesa el \
     corte, a lo largo: lo refuerza y lo alinea al encolar.";
pub const UNION_INGLETE_ESTAQUILLAS: &str = "Inglete con estaquillas";
pub const UNION_INGLETE_ESTAQUILLAS_AYUDA: &str = "Inglete con cortes de sierra en la esquina de \
     afuera y una chapa encolada en cada uno (Woodsmith: 3,2 mm, el corte de la sierra).";
pub const UNION_INGLETE_CORTO: &str = "Inglete con";
pub const UNION_ESTAQUILLAS_CORTO: &str = "estaquillas";
pub const UNION_COLAS_CORTO: &str = "colas,";
pub const PARAM_CODO: &str = "Codo";
pub const PARAM_CODO_AYUDA: &str = "0: puerta superpuesta (cubre todo el canto); 9: \
     semisuperpuesta (dos puertas sobre un mismo lateral); 18: interior (entre los laterales).";
pub const PARAM_DISTANCIA_C: &str = "Cota C";
pub const PARAM_DISTANCIA_C_AYUDA: &str = "Del canto de la puerta al borde de la cazoleta \
     (Blum la llama «boring distance»). Con la placa 0: lo que cubre = distancia fija del codo + \
     C. Blum la da de 3 a 7 mm.";
pub const PARAM_DIAMETRO_CAZOLETA: &str = "Diámetro de la cazoleta";
pub const PARAM_PROFUNDIDAD_CAZOLETA: &str = "Profundidad de la cazoleta";
pub const PARAM_DIAMETRO_BASE: &str = "Agujeros de la base";
pub const PARAM_PROFUNDIDAD_BASE_BISAGRA: &str = "Profundidad de la base";
pub const PARAM_RETIRO_BASE: &str = "Base desde el frente";
pub const PARAM_RETIRO_BASE_AYUDA: &str = "Del frente del lateral a la línea de agujeros de la \
     base (Blum: 37 mm).";
pub const PARAM_SEPARACION_BASE: &str = "Entre agujeros de la base";
pub const PARAM_MARGEN_BISAGRAS_AYUDA: &str = "De la bisagra de cada punta al extremo de la \
     puerta. 100 mm es un criterio del proyecto: Blum no da un número, solo pide que entre las \
     de las puntas haya más que el ancho de la puerta.";
pub const PARAM_LARGO_CORREDERA: &str = "Largo de la corredera";
pub const PARAM_LARGO_CORREDERA_AYUDA: &str = "Largos comerciales de la Accuride 3832: de 250 a \
     700 mm cada 50. Se propone el más largo que entra en el costado.";
pub const PARAM_ALTO_CORREDERA: &str = "Alto de la corredera";
pub const PARAM_RETROCESO: &str = "Detrás del frente";
pub const PARAM_RETROCESO_AYUDA: &str = "Cuánto queda la corredera detrás del frente del \
     costado del cajón (Accuride: 3,2 mm).";
pub const PARAM_RETIRO_PRIMER: &str = "Primer agujero desde el frente";
pub const PARAM_ESPESOR_ESPIGA: &str = "Espesor de la espiga";
pub const PARAM_ESPESOR_ESPIGA_AYUDA: &str = "Se recomienda 1/3 del espesor de la pieza.";
pub const PARAM_HOLGURA_FONDO: &str = "Holgura del fondo";
pub const PARAM_HOLGURA_FONDO_AYUDA: &str = "Cuánto más honda que la espiga es la caja, para la \
     cola y la viruta (de 1,6 a 3,2 mm).";
pub const PARAM_FRACCION: &str = "Se le saca a la primera";
pub const PARAM_FRACCION_AYUDA: &str = "Qué parte del espesor se le saca a la primera pieza en \
     el cruce; a la otra, el resto. Lo común es la mitad.";
pub const PARAM_INVERTIR: &str = "Invertir (la otra queda arriba)";
pub const PARAM_SIN_MEDIDAS: &str = "Esta unión no tiene medidas que elegir.";
pub const PARAM_ESPESOR_LENGUETA: &str = "Espesor de la lengüeta";
pub const PARAM_ESPESOR_LENGUETA_AYUDA: &str = "Se recomienda 1/3 del espesor de la pieza.";
pub const PARAM_ANCHO_LENGUETA: &str = "Ancho de la lengüeta";
pub const PARAM_ANCHO_LENGUETA_AYUDA: &str = "Entra la mitad en cada pieza. Fairham la da de \
     22,2 mm; que no entre más de 2/3 del espesor en la cara.";
pub const PARAM_LARGO_GALLETA: &str = "Largo de la galleta";
pub const PARAM_GALLETA_AYUDA: &str = "Lamello: la 0 mide 47 × 15, la 10 mide 53 × 19 y la 20 \
     mide 56 × 23, todas de 4 mm.";
pub const PARAM_ANCHO_GALLETA: &str = "Ancho de la galleta";
pub const PARAM_ESPESOR_GALLETA: &str = "Espesor de la galleta";
pub const PARAM_PROFUNDIDAD_GALLETA_AYUDA: &str = "De cada ranura, en cada pieza.";
pub const PARAM_INVERTIR_HORQUILLA: &str = "Invertir (la espiga en la otra)";
pub const PARAM_ANCHO_DEDO: &str = "Ancho de los dedos";
pub const PARAM_ANCHO_DEDO_AYUDA: &str = "Se achica un poco para que entren dedos enteros en el \
     cruce. Fine Woodworking: la mitad del espesor.";
pub const PARAM_INVERTIR_DEDOS: &str = "Invertir (empieza la otra tabla)";
pub const PARAM_CANTIDAD_COLAS: &str = "Colas";
pub const PARAM_PENDIENTE: &str = "Pendiente";
pub const PARAM_PENDIENTE_AYUDA: &str = "Cuánto se abre la cola: 1:8 es un milímetro por cada \
     ocho. Fairham: 1:8, y nunca más que 1:6.";
pub const PARAM_ANCHO_PIN: &str = "Ancho de los pines";
pub const PARAM_ANCHO_PIN_AYUDA: &str = "En su lado angosto. En cada punta va medio pin; las \
     colas se reparten el resto.";
pub const PARAM_SOLAPE: &str = "Solape";
pub const PARAM_SOLAPE_AYUDA: &str = "Cuánto tapa las colas la tabla de los pines (Fairham: \
     6,35 mm).";
pub const PARAM_INVERTIR_COLAS: &str = "Invertir (las colas en la otra tabla)";
pub const PARAM_BOCA: &str = "Boca";
pub const PARAM_BOCA_AYUDA: &str = "Ancho de la canaleta en la cara del lateral; hacia el \
     fondo se abre según la pendiente.";
pub const PARAM_ESPESOR_ESTAQUILLA: &str = "Espesor de la estaquilla";
pub const PARAM_AL_INTERIOR: &str = "Antes de la esquina de adentro";
pub const PARAM_AL_INTERIOR_AYUDA: &str = "Hasta dónde llega el corte: se deja madera antes de \
     la esquina de adentro para no atravesarla (Woodcraft: 3,2 mm).";
pub const MEDIDAS_CORREDERA: &str = "Corredera de";
pub const MEDIDAS_AGUJEROS_LATERAL: &str = "agujeros en el lateral";
pub const MEDIDAS_ESPIGA: &str = "Espiga:";
pub const MEDIDAS_CAJA: &str = "Caja:";
pub const MEDIDAS_CRUCE: &str = "Cruce:";
pub const MEDIDAS_SE_SACA: &str = "se saca";
pub const MEDIDAS_A_CADA_UNA: &str = "a una y";
pub const MEDIDAS_A_LA_OTRA: &str = "a la otra";
pub const MEDIDAS_LENGUETA: &str = "Lengüeta:";
pub const MEDIDAS_RANURA: &str = "Ranura:";
pub const MEDIDAS_LENGUETA_SUELTA: &str = "Lengüeta suelta:";
pub const MEDIDAS_COLAS_EN: &str = "colas";
pub const MEDIDAS_UN_CRUCE_DE: &str = "en un cruce de";
pub const MEDIDAS_BOCA: &str = "Boca:";
pub const UNIONES_SIN_PILOTO_POCKET: &str = "Sin agujero piloto: ninguna fuente da su diámetro. \
     Se dibuja la cajera; el tornillo atraviesa el resto de la pieza sin agujero.";
pub const PARAM_DIAMETRO_EXCENTRICA: &str = "Diámetro de la excéntrica";
pub const PARAM_PROFUNDIDAD_EXCENTRICA: &str = "Profundidad de la excéntrica";
pub const PARAM_CENTRO_AL_CANTO: &str = "Del centro al canto";
pub const PARAM_CENTRO_AL_CANTO_AYUDA: &str =
    "Del centro de la excéntrica al canto que apoya (cota B: 24 o 34 mm según el perno).";
pub const PARAM_DIAMETRO_CANTO: &str = "Agujero del canto";
pub const PARAM_DIAMETRO_CANTO_AYUDA: &str = "Por donde pasa el perno, desde el canto hasta la \
     excéntrica (Häfele no le da largo: llega hasta el centro de la excéntrica).";
pub const PARAM_DIAMETRO_PERNO: &str = "Agujero del perno";
pub const PARAM_PROFUNDIDAD_PERNO: &str = "Profundidad del perno";
pub const PARAM_OTRO_LADO_EXCENTRICA: &str = "Excéntrica en la otra cara";
pub const PARAM_OTRO_LADO_CAJERA: &str = "Cajera en la otra cara";
pub const PARAM_ANGULO: &str = "Ángulo";
pub const PARAM_ANGULO_AYUDA: &str = "Ángulo del tornillo con la cara de la pieza (Kreg: 15°).";
pub const PARAM_PENETRACION: &str = "Entra en la otra pieza";
pub const PARAM_PENETRACION_AYUDA: &str = "Cuánto del tornillo entra en la pieza que recibe, \
     medido sobre el tornillo. Kreg pide por lo menos 1/2\" (12,7 mm).";
pub const PARAM_DIAMETRO_CAJERA: &str = "Diámetro de la cajera";
pub const PARAM_PROFUNDIDAD: &str = "Profundidad";
pub const PARAM_PROFUNDIDAD_SISTEMA_32_AYUDA: &str = "Ninguna fuente da la profundidad del \
     agujero: arranca con lo que entra el perno soporte (8 mm), lo mínimo que lo aloja.";
pub const PARAM_LARGO_SOPORTE: &str = "Largo del soporte";
pub const PARAM_HILERA: &str = "Agujeros extra";
pub const PARAM_HILERA_AYUDA: &str = "Cuántos agujeros más arriba y abajo de cada soporte, \
     para poder subir o bajar el estante.";
pub const PARAM_PASO: &str = "Cada";
pub const UNION_TARUGOS_CORTO: &str = "tarugos";
pub const UNION_TORNILLOS_CORTO: &str = "tornillos";
pub const UNION_TARUGOS_AYUDA: &str =
    "Tarugos de madera encolados: no se ven desde afuera. Hace falta agujerear justo.";
pub const UNION_TORNILLOS_AYUDA: &str = "Tornillos que atraviesan una pieza y muerden en el canto de la otra. La cabeza queda a la vista.";
pub const UNION_SUELTA: &str = "suelta";
pub const UNION_SUELTA_AYUDA: &str =
    "Las piezas ya no se tocan: la unión no agujerea nada hasta que vuelvan a apoyarse.";
pub const UNION_NO_COMPATIBLE: &str = "no sirve";
pub const UNION_NO_COMPATIBLE_AYUDA: &str = "Esta unión no sirve para este contacto:";
pub const PARAM_CANTIDAD: &str = "Cantidad";
pub const PARAM_DIAMETRO: &str = "Diámetro";
pub const PARAM_LARGO: &str = "Largo";
pub const PARAM_MARGEN: &str = "Distancia a los extremos";
pub const PARAM_MARGEN_AYUDA: &str = "Dónde va el primero y el último, medido desde cada punta del contacto. El resto se reparte parejo.";
pub const PARAM_PROFUNDIDAD_BASE: &str = "Entra en la cara";
pub const PARAM_PROFUNDIDAD_BASE_AYUDA: &str = "Cuánto del tarugo entra en la pieza que recibe por la cara. El resto entra por el canto de la otra.";
pub const PARAM_HOLGURA: &str = "Holgura del agujero";
pub const PARAM_HOLGURA_AYUDA: &str =
    "Lo que se agujerea de más en cada agujero, para que tenga lugar la cola.";
pub const PARAM_AGUJERO_PASO: &str = "Agujero de paso";
pub const PARAM_AGUJERO_PASO_AYUDA: &str =
    "Agujero en la pieza que el tornillo atraviesa: un poco más grande que el tornillo.";
pub const PARAM_AGUJERO_GUIA: &str = "Agujero guía";
pub const PARAM_AGUJERO_GUIA_AYUDA: &str =
    "Pre-agujero en la pieza donde muerde la rosca, para que no se raje.";
pub const PARAM_AVELLANADO: &str = "Avellanado";
pub const PARAM_AVELLANADO_AYUDA: &str =
    "Diámetro del cono para que la cabeza fresada quede al ras (0 = sin avellanar).";

pub const PROPIEDADES_VACIO: &str = "Seleccioná una pieza para ver y editar sus propiedades.";
pub const ARBOL_VACIO: &str = "Todavía no hay piezas en el proyecto.";

// --- Bienvenida y tour ---
pub const AYUDA_TOUR: &str = "Tour de la app";
pub const BIENVENIDA_TITULO: &str = "¡Te damos la bienvenida a Garlopa!";
pub const BIENVENIDA_TEXTO: &str = "Garlopa sirve para diseñar muebles como se hacen en el taller: \
     piezas de madera maciza y de placa, uniones que se ven en la geometría (tarugos, minifix, \
     ranuras…) y, más adelante, despiece y planos. Si venís de SketchUp, muchas cosas te van a \
     resultar conocidas.";
pub const BIENVENIDA_PASOS: &str = "Antes de empezar, en un minuto:";
pub const BIENVENIDA_PASO_TALLER: &str =
    "nos contás qué herramientas tenés, para saber qué uniones podés hacer;";
pub const BIENVENIDA_PASO_TOUR: &str = "te mostramos dónde está cada cosa.";
pub const BIENVENIDA_EMPEZAR: &str = "Empezar";
pub const BIENVENIDA_AHORA_NO: &str = "Ahora no";
pub const BIENVENIDA_DESPUES: &str = "Las dos cosas quedan para después en Herramientas → \
     Perfil de taller y en Ayuda → Tour de la app.";
pub const TOUR_PASO: &str = "Paso";
pub const TOUR_DE: &str = "de";
pub const TOUR_ANTERIOR: &str = "Anterior";
pub const TOUR_SIGUIENTE: &str = "Siguiente";
pub const TOUR_TERMINAR: &str = "Terminar";
pub const TOUR_SALTEAR: &str = "Saltear el tour";
pub const TOUR_VISOR: &str = "El visor 3D";
pub const TOUR_VISOR_TEXTO: &str = "Acá se ve tu mueble. Como en SketchUp: con el botón del \
     medio (la rueda) apretado girás la vista, con Shift + botón del medio la desplazás y con \
     la rueda acercás y alejás. Shift + Z encuadra todo.";
pub const TOUR_HERRAMIENTAS: &str = "Las herramientas";
pub const TOUR_HERRAMIENTAS_TEXTO: &str = "Seleccionar (Espacio), Pieza nueva (P), Mover (M) y \
     Rotar (Q). Con Pieza nueva marcás dos esquinas y le das espesor. Más a la derecha están \
     las vistas y Rayos X, para ver los agujeros y los herrajes por dentro.";
pub const TOUR_PANELES: &str = "Los paneles";
pub const TOUR_PANELES_TEXTO: &str = "Propiedades muestra las medidas y el material de lo que \
     seleccionaste. En Herrajes y ensambles se unen las piezas. También están el Árbol de \
     piezas y los Materiales. Las pestañas se pueden arrastrar para acomodarlas a tu gusto.";
pub const TOUR_ESTADO: &str = "Instrucciones y medidas";
pub const TOUR_ESTADO_TEXTO: &str = "Abajo, la app te dice qué hacer con la herramienta que \
     estás usando. Mientras dibujás o movés, escribí una medida y apretá Enter, como en \
     SketchUp: aparece en la caja de Medidas, a la derecha.";
pub const TOUR_MENU: &str = "Los menús";
pub const TOUR_MENU_TEXTO: &str = "En Archivo abrís y guardás, y en Editar deshacés (Ctrl + Z). \
     En Herramientas → Perfil de taller cambiás tus herramientas, y en Ayuda → Tour de la app \
     volvés a ver este recorrido.";
pub const TOUR_LISTO: &str = "¡Listo para arrancar!";
pub const TOUR_LISTO_TEXTO: &str = "Un consejo para la primera unión: seleccioná dos piezas \
     que se toquen con Ctrl + clic y abrí Herrajes y ensambles. Ahí te propone las uniones \
     que podés hacer con tu taller. ¡Que lo disfrutes!";

// --- Perfil de taller ---
pub const MENU_PERFIL_TALLER: &str = "Perfil de taller…";
pub const TALLER_TITULO: &str = "Tu taller";
pub const TALLER_INTRO_PRIMER_USO: &str = "Paso 1 de 2. Marcá las herramientas que tenés: con eso \
     la app te dice qué uniones podés hacer y cuáles necesitan algo más. Lo podés cambiar \
     cuando quieras en Herramientas → Perfil de taller.";
pub const TALLER_INTRO: &str = "Marcá las herramientas que tenés. Podés guardar varios perfiles, \
     por ejemplo «Mi casa» y «Taller de la escuela».";
pub const TALLER_PERFIL: &str = "Perfil:";
pub const TALLER_NOMBRE: &str = "Nombre:";
pub const TALLER_NOMBRE_INICIAL: &str = "Mi taller";
pub const TALLER_NOMBRE_NUEVO: &str = "Taller";
pub const TALLER_NUEVO_PERFIL: &str = "Nuevo perfil";
pub const TALLER_BORRAR_PERFIL: &str = "Borrar este perfil";
pub const TALLER_GUARDAR: &str = "Guardar";
pub const TALLER_MAS_TARDE: &str = "Más tarde";
pub const TALLER_SIN_DATOS: &str =
    "No se pudo leer la lista de herramientas (data/herramientas.json).";
pub const TALLER_LO_PODES_HACER: &str = "Lo podés hacer";
pub const TALLER_NECESITAS: &str = "Necesitás:";
pub const TALLER_NECESITAS_AYUDA: &str = "Es lo que le falta a tu perfil de taller para hacer esta unión de la forma más cercana a \
     lo que ya tenés. Igual la podés agregar al proyecto.";
pub const TALLER_Y: &str = " y ";
pub const TALLER_SIN_PERFIL: &str = "Sin perfil de taller: armalo en Herramientas → Perfil de \
     taller para ver qué uniones podés hacer.";
pub const TALLER_EN_PANEL: &str = "Taller:";
pub const TALLER_ORDEN_AYUDA: &str = "Primero las que podés hacer con tu taller; después, de la \
     más resistente a la menos, y a igual resistencia, la más fácil.";

// --- Barra de herramientas ---
pub const HERRAMIENTAS_VISTAS: &str = "Vistas:";
pub const HERRAMIENTAS_MATERIAL: &str = "Material:";

// --- Barra de estado ---
pub const ESTADO_HERRAMIENTA: &str = "Herramienta:";
pub const ESTADO_MEDIDAS: &str = "Medidas:";
pub const AYUDA_CAJA_MEDIDAS: &str = "Caja de medidas: escribí un valor (sin hacer clic acá) y apretá Enter. \
Varios valores van separados con punto y coma: 600;400. Se aceptan mm, cm, m y pulgadas (\").";

// --- Herramientas ---
pub const HERRAMIENTA_SELECCIONAR: &str = "Seleccionar";
pub const HERRAMIENTA_PIEZA_NUEVA: &str = "Pieza nueva";
pub const HERRAMIENTA_PIEZA_CON_MEDIDAS: &str = "Pieza con medidas…";
pub const INSTRUCCION_SELECCIONAR: &str = "Clic en una pieza para seleccionarla. Ctrl o Shift + clic suma o saca. \
Arrastrá a la derecha para una ventana o a la izquierda para un cruce.";
pub const INSTRUCCION_VENTANA: &str =
    "Ventana: se seleccionan las piezas que queden enteras adentro.";
pub const INSTRUCCION_CRUCE: &str = "Cruce: se selecciona todo lo que toque el rectángulo.";
pub const INSTRUCCION_PIEZA_ESQUINA: &str =
    "Clic en la primera esquina, sobre el piso o sobre la cara de otra pieza.";
pub const INSTRUCCION_PIEZA_OPUESTA: &str =
    "Clic en la esquina opuesta, o escribí largo;ancho y Enter. Esc cancela.";
pub const INSTRUCCION_PIEZA_ESPESOR: &str =
    "Mové el mouse para darle espesor y hacé clic, o escribí el espesor y Enter.";
pub const MEDIDAS_LARGO_ANCHO: &str = "Largo; ancho:";
pub const MEDIDAS_ESPESOR: &str = "Espesor:";
pub const NOMBRE_PIEZA: &str = "Pieza";
pub const NOMBRE_GRUPO: &str = "Grupo";
pub const NOMBRE_COMPONENTE: &str = "Componente";
pub const HERRAMIENTA_MOVER: &str = "Mover / copiar";
pub const HERRAMIENTA_ROTAR: &str = "Rotar";
pub const INSTRUCCION_MOVER_BASE: &str = "Clic en el punto base. Se mueve la selección o, si no hay, \
lo que está bajo el mouse.";
pub const INSTRUCCION_MOVER_DESTINO: &str = "Clic en el destino, o escribí la distancia y Enter. \
Ctrl: copiar. Flechas: bloquear a un eje (→ rojo, ← verde, ↑ azul).";
pub const INSTRUCCION_MOVER_COPIA: &str =
    "Copiando: clic en el destino, o escribí la distancia. Ctrl vuelve a mover.";
pub const INSTRUCCION_ROTAR_CENTRO: &str = "Clic en el centro de giro. Gira sobre la cara apuntada \
o el piso; las flechas eligen el eje (→ rojo, ← verde, ↑ azul).";
pub const INSTRUCCION_ROTAR_REFERENCIA: &str =
    "Clic en un punto que marque desde dónde se mide el ángulo.";
pub const INSTRUCCION_ROTAR_ANGULO: &str = "Clic para girar (salta cada 15°), o escribí el ángulo \
en grados y Enter. Ctrl: copiar.";
pub const MEDIDAS_DISTANCIA: &str = "Distancia:";
pub const MEDIDAS_ANGULO: &str = "Ángulo:";
pub const MEDIDAS_COPIAS: &str = "Copias (x4, /4):";
pub const MEDIDAS_DESPLAZAMIENTO: &str = "Desplazamiento:";

// --- Cinta métrica y Acotar ---
pub const HERRAMIENTA_CINTA: &str = "Cinta métrica";
pub const HERRAMIENTA_ACOTAR: &str = "Acotar";
pub const HERRAMIENTA_CARGAS: &str = "Cargas";
pub const HERRAMIENTA_PROBAR: &str = "Probar";
pub const DEMO_SEGUNDO_MODULO: &str = "(módulo 2)";
pub const CHOQUES_TITULO: &str = "Choques al abrir";
pub const CHOQUES_AYUDA: &str = "Cada puerta y cada cajón se abre solo, con el resto cerrado, hasta lo que da su herraje. Se buscan choques contra piezas y tiradores (las paredes, cuando exista la habitación).";
pub const CHOQUES_NINGUNO: &str = "Ninguna puerta ni cajón choca al abrirse.";
pub const CHOQUES_SIN_MOVILES: &str = "No hay puertas con bisagras ni cajones con correderas.";
pub const CHOQUES_VER: &str = "Ver";
pub const CHOQUES_VER_AYUDA: &str =
    "Abre la puerta o el cajón hasta el choque (herramienta Probar).";
pub const INSTRUCCION_PROBAR: &str =
    "Arrastrá un cajón o una puerta para abrirlo. Clic: abrir o cerrar del todo.";
pub const INSTRUCCION_PROBAR_ARRASTRANDO: &str = "Soltá para dejarlo así.";
pub const PROBAR_ABRIR_TODO: &str = "Abrir todo";
pub const PROBAR_CERRAR_TODO: &str = "Cerrar todo";
pub const PROBAR_AYUDA: &str = "Abrir y cerrar cajones y puertas. No cambia el proyecto.";
pub const INSTRUCCION_CINTA_INICIO: &str = "Clic en una arista para dejar una guía paralela, o en \
un punto para medir. Ctrl: solo medir.";
pub const INSTRUCCION_CINTA_INICIO_MEDIR: &str =
    "Midiendo (sin guías): clic en el primer punto. Ctrl vuelve a dejar guías.";
pub const INSTRUCCION_CINTA_GUIA: &str = "Clic donde va la guía, o escribí la distancia y Enter. \
Ctrl: solo medir.";
pub const INSTRUCCION_CINTA_MEDIR: &str =
    "Clic en el segundo punto. Flechas: bloquear a un eje (→ rojo, ← verde, ↑ azul).";
pub const INSTRUCCION_ACOTAR_PRIMERO: &str = "Clic en el primer punto de la cota.";
pub const INSTRUCCION_ACOTAR_SEGUNDO: &str =
    "Clic en el segundo punto. Flechas: bloquear a un eje (→ rojo, ← verde, ↑ azul).";
pub const INSTRUCCION_ACOTAR_DESPLAZAR: &str =
    "Mové el mouse para correr la cota y hacé clic, o escribí cuánto se corre y Enter.";
pub const MENSAJE_CINTA_GUIA: &str = "Cinta métrica: deja guías.";
pub const MENSAJE_CINTA_MEDIR: &str = "Cinta métrica: solo mide.";
pub const MENSAJE_DISTANCIA: &str = "Distancia:";
pub const MENSAJE_GUIA_A: &str = "Guía a";
pub const MENSAJE_GUIA_SOBRE_ARISTA: &str =
    "La guía quedaría sobre la arista: alejá el mouse o escribí la distancia.";
pub const MENSAJE_COTA_CREADA: &str =
    "Cota agregada. Se elige con Seleccionar y se borra con Supr.";
pub const MENSAJE_SIN_GUIAS: &str = "No hay guías para borrar.";
pub const ERROR_UNA_DISTANCIA: &str = "Escribí un solo valor: la distancia, por ejemplo 340.";
pub const ERROR_DISTANCIA_POSITIVA: &str = "La distancia tiene que ser mayor que 0.";
pub const ERROR_CINTA_SOLO_MIDE: &str = "Así la Cinta solo mide. Para dejar una guía a una \
distancia, empezá con un clic en una arista (sin Ctrl).";
pub const ERROR_GUIA: &str = "No se pudo dejar la guía: falta su dirección.";

// --- Snaps (rótulo junto al mouse) ---
pub const SNAP_PUNTO_FINAL: &str = "Punto final";
pub const SNAP_PUNTO_MEDIO: &str = "Punto medio";
pub const SNAP_CENTRO_CARA: &str = "Centro de cara";
pub const SNAP_EN_ARISTA: &str = "En arista";
pub const SNAP_EN_GUIA: &str = "En guía";
pub const SNAP_CRUCE: &str = "Cruce";
pub const SNAP_EN_CARA: &str = "En cara";
pub const SNAP_EN_PISO: &str = "En el piso";
pub const SNAP_EJE_ROJO: &str = "Sobre eje rojo";
pub const SNAP_EJE_VERDE: &str = "Sobre eje verde";
pub const SNAP_EJE_AZUL: &str = "Sobre eje azul";
pub const SNAP_PARALELO: &str = "Paralelo a la arista";
pub const SNAP_BLOQUEADO: &str = "(bloqueado)";
pub const SNAP_ENCASTRE: &str = "Encastre: cara contra cara";

// --- Acciones (lo que aparece en Editar → Deshacer) ---
pub const ACCION_PIEZA_NUEVA: &str = "Pieza nueva";
pub const ACCION_BORRAR: &str = "Borrar";
pub const ACCION_MOVER: &str = "Mover";
pub const ACCION_ACOTAR: &str = "Acotar";
pub const ACCION_GUIA: &str = "Guía";
pub const ACCION_BORRAR_ANOTACION: &str = "Borrar cota o guía";
pub const ACCION_BORRAR_GUIAS: &str = "Borrar guías";
pub const ACCION_COPIAR: &str = "Copiar";
pub const ACCION_ARREGLO: &str = "Arreglo de copias";
pub const ACCION_ROTAR: &str = "Rotar";
pub const ACCION_OCULTAR: &str = "Ocultar";
pub const ACCION_AISLAR: &str = "Aislar";
pub const ACCION_BLOQUEAR: &str = "Bloquear";
pub const ACCION_DESBLOQUEAR: &str = "Desbloquear";
pub const ACCION_HACER_UNICA: &str = "Hacer única";
pub const ACCION_ALINEAR: &str = "Alinear";
pub const ACCION_DISTRIBUIR: &str = "Distribuir";
pub const ACCION_ESPEJAR: &str = "Espejar";
pub const ACCION_ESPEJAR_COPIA: &str = "Copia en espejo";
pub const ACCION_INSERTAR_PLANTILLA: &str = "Insertar plantilla";
pub const ACCION_INSERTAR_BIBLIOTECA: &str = "Insertar de la biblioteca";
pub const ACCION_MOSTRAR_TODO: &str = "Mostrar todo";
pub const ACCION_CREAR_GRUPO: &str = "Crear grupo";
pub const ACCION_CREAR_COMPONENTE: &str = "Crear componente";
pub const ACCION_DESAGRUPAR: &str = "Desagrupar";
pub const ACCION_CAMBIAR_MEDIDAS: &str = "Cambiar medidas";
pub const ACCION_CAMBIAR_MATERIAL: &str = "Cambiar material";
pub const ACCION_CAMBIAR_VETA: &str = "Cambiar veta";
pub const ACCION_CAMBIAR_TAPACANTO: &str = "Cambiar tapacanto";
pub const ACCION_CAMBIAR_TIPO: &str = "Cambiar tipo";
pub const ACCION_CAMBIAR_NOTAS: &str = "Cambiar notas";
pub const ACCION_RENOMBRAR: &str = "Renombrar";
pub const ACCION_MOSTRAR: &str = "Mostrar";
pub const ACCION_DUPLICAR_MATERIAL: &str = "Duplicar material";
pub const ACCION_EDITAR_MATERIAL: &str = "Editar material";
pub const ACCION_BORRAR_MATERIAL: &str = "Borrar material";
pub const ACCION_CREAR_UNION: &str = "Unir piezas";
pub const ACCION_EDITAR_UNION: &str = "Cambiar unión";
pub const ACCION_BORRAR_UNION: &str = "Borrar unión";

// --- Mensajes de la barra de estado ---
pub const MENSAJE_DESHECHO: &str = "Deshecho:";
pub const MENSAJE_REHECHO: &str = "Rehecho:";
pub const MENSAJE_NADA_PARA_DESHACER: &str = "No hay nada para deshacer.";
pub const MENSAJE_NADA_PARA_REHACER: &str = "No hay nada para rehacer.";
pub const MENSAJE_NADA_SELECCIONADO: &str = "No hay nada seleccionado.";
pub const MENSAJE_PIEZA_CREADA: &str = "Pieza creada:";
pub const MENSAJE_RECTANGULO_VACIO: &str =
    "El rectángulo no tiene superficie: mové el mouse o escribí largo;ancho.";
pub const MENSAJE_ESPESOR_VACIO: &str =
    "Falta el espesor: mové el mouse o escribilo y apretá Enter.";
pub const MENSAJE_PRIMERO_ESQUINA: &str =
    "Primero hacé clic en la primera esquina; después podés escribir las medidas.";
pub const MENSAJE_MEDIDA_SIN_HERRAMIENTA: &str =
    "Para escribir medidas, elegí una herramienta (por ejemplo Pieza nueva, P).";
pub const MENSAJE_NADA_PARA_MOVER: &str =
    "Seleccioná algo o señalá una pieza con el mouse antes de hacer clic.";
pub const MENSAJE_SIN_DIRECCION: &str =
    "Primero mové el mouse hacia donde va; después escribí la distancia.";
pub const MENSAJE_MOVIDO: &str = "Movido:";
pub const MENSAJE_CORREGIR_DISTANCIA: &str = "Escribí otra distancia para corregir.";
pub const MENSAJE_COPIADO: &str = "Copiado. Escribí x4 para 4 copias seguidas, o /4 para repartir \
4 en el mismo espacio.";
pub const MENSAJE_ARREGLO: &str = "Copias hechas:";
pub const MENSAJE_ROTADO: &str = "Rotado:";
pub const MENSAJE_CORREGIR_ANGULO: &str = "Escribí otro ángulo para corregir.";
pub const MENSAJE_ARREGLO_SIN_COPIA: &str =
    "x4 y /4 se usan justo después de copiar (Ctrl mientras movés o rotás).";
pub const MENSAJE_ESCALAR: &str = "Las piezas no se estiran: para cambiar el tamaño, cambiá las \
medidas (Pieza con medidas o, en la próxima entrega, el panel Propiedades).";
pub const MENSAJE_EDITANDO_GRUPO: &str = "Editando el grupo";
pub const MENSAJE_EDITANDO_COMPONENTE: &str = "Editando el componente";
pub const MENSAJE_COMPONENTE_TODAS: &str = "Los cambios se aplican a todas sus copias.";
pub const MENSAJE_SALIR_GRUPO: &str = "Esc o clic afuera para salir.";
pub const MENSAJE_NADA_OCULTO: &str = "No hay piezas ocultas.";
pub const MENSAJE_BLOQUEADAS: &str =
    "Bloqueada: no se puede mover ni borrar hasta que la desbloquees (Editar → Desbloquear).";
pub const MENSAJE_DESBLOQUEADAS: &str = "Desbloqueada.";
pub const MENSAJE_YA_BLOQUEADAS: &str = "Lo elegido ya está bloqueado.";
pub const MENSAJE_NADA_BLOQUEADO: &str = "Lo elegido no está bloqueado.";
pub const MENSAJE_ALINEADAS: &str = "Alineado.";
pub const MENSAJE_YA_ALINEADAS: &str = "Ya estaba alineado.";
pub const MENSAJE_YA_DISTRIBUIDAS: &str = "Ya estaba repartido parejo.";
pub const MENSAJE_ESPEJADO: &str = "Espejado.";
pub const MENSAJE_ESPEJADO_COPIA: &str = "Copia en espejo hecha (queda elegida).";
pub const MENSAJE_UNIONES_REPARTIDAS: &str =
    "Las uniones ubicadas a mano volvieron a repartirse parejo: revisalas.";
pub const ERROR_HACER_UNICA: &str =
    "Elegí una copia de un componente que tenga otras copias (con el grupo cerrado).";
pub const ERROR_ALINEAR_POCAS: &str = "Para alinear, elegí dos cosas o más.";
pub const ERROR_DISTRIBUIR_POCAS: &str =
    "Para distribuir, elegí tres cosas o más: las dos de las puntas quedan quietas.";
pub const ERROR_DISTRIBUIR_NO_ENTRAN: &str =
    "No entran: entre las dos puntas no hay lugar para lo de adentro sin que se pise.";
pub const ERROR_ESPEJO_COMPONENTE: &str = "Un componente no se puede espejar (sus copias \
     comparten las piezas). Hacelo único y desagrupalo, o espejá las piezas sueltas.";

/// Aviso cuando se quiere mover o borrar algo bloqueado.
pub fn error_bloqueadas(n: usize) -> String {
    if n == 1 {
        "Hay una pieza bloqueada: desbloqueala primero (Editar → Desbloquear).".to_owned()
    } else {
        format!("Hay {n} piezas bloqueadas: desbloquealas primero (Editar → Desbloquear).")
    }
}

pub fn mensaje_hecha_unica(n: usize) -> String {
    if n == 1 {
        "La copia ahora es independiente.".to_owned()
    } else {
        format!("{n} copias ahora son independientes.")
    }
}

pub fn mensaje_distribuidas(separacion: f64) -> String {
    format!(
        "Repartido parejo: {} mm entre una y otra.",
        nucleo::medida::formatear(separacion, 1)
    )
}
pub const MENSAJE_GRUPO_CREADO: &str = "Grupo creado. Doble clic para editarlo por dentro.";
pub const MENSAJE_COMPONENTE_CREADO: &str = "Componente creado. Copialo con Mover + Ctrl: \
editar una copia cambia todas.";
pub const MENSAJE_EJE_BLOQUEADO: &str = "Bloqueado sobre el eje";
pub const MENSAJE_EJE_LIBRE: &str = "Eje libre.";

// --- Medidas ---
pub const MEDIDA_LARGO: &str = "Largo";
pub const MEDIDA_ANCHO: &str = "Ancho";
pub const MEDIDA_ESPESOR: &str = "Espesor";
pub const UNIDAD_MM: &str = " mm";
pub const UNIDAD_GRADOS: &str = " °";
pub const PROPIEDAD_MATERIAL: &str = "Material";
pub const AYUDA_DIALOGO_PIEZA: &str =
    "La pieza se crea acostada en el piso, al lado de las que ya hay.";

// --- Categorías de materiales ---
pub const CATEGORIA_DURA: &str = "MADERAS DURAS";
pub const CATEGORIA_SEMIDURA: &str = "MADERAS SEMIDURAS";
pub const CATEGORIA_BLANDA: &str = "MADERAS BLANDAS";
pub const CATEGORIA_TABLERO: &str = "TABLEROS";

// --- Acerca de ---
pub const ACERCA_DE_DESCRIPCION: &str = "App gratuita y de código abierto para diseñar muebles de carpintería, pensada para escuelas técnicas.";
pub const ACERCA_DE_VERSION: &str = "Versión";
pub const BOTON_CERRAR: &str = "Cerrar";
pub const BOTON_CREAR: &str = "Crear";
pub const BOTON_CANCELAR: &str = "Cancelar";

// --- Errores ---
pub const ERROR_ARRANQUE: &str = "Garlopa no pudo arrancar.";
pub const ERROR_ARRANQUE_AYUDA: &str = "Puede ser un problema con la placa de video o sus controladores. \
Probá actualizar los controladores de video. Si sigue fallando, abrí Garlopa con la variable \
WGPU_BACKEND=gl para usar el modo de compatibilidad.";
pub const ERROR_DETALLE: &str = "Detalle técnico:";
pub const ERROR_VISOR_SIN_GPU: &str = "No se pudo usar la placa de video para el visor 3D.";
pub const ERROR_CATALOGO: &str = "No se pudo cargar el catálogo de materiales:";
pub const ERROR_PERFIL_TALLER: &str = "No se pudo leer el perfil de taller guardado; armalo de nuevo en Herramientas → Perfil de taller.";
pub const ERROR_DATOS_HERRAJES: &str =
    "No se pudieron cargar los datos de herrajes y ensambles (no habrá medidas propuestas):";
pub const ERROR_COMANDO: &str = "No se pudo hacer el cambio:";
pub const ERROR_MEDIDA: &str = "No entendí la medida:";
pub const ERROR_MEDIDA_VACIA: &str = "falta un valor.";
pub const ERROR_MEDIDA_NO_NUMERO: &str = "no es un número:";
pub const ERROR_MEDIDA_UNIDAD: &str = "la unidad no se reconoce (usá mm, cm, m o \"):";
pub const ERROR_MEDIDA_CANTIDAD: &str =
    "la cantidad tiene que ser un número entero mayor que cero.";
pub const ERROR_MEDIDA_ARREGLO_SIN_COPIA: &str =
    "x4 y /4 sirven para repetir copias, con la herramienta Mover.";
pub const ERROR_MEDIDA_LARGO_ANCHO: &str =
    "Escribí largo y ancho separados con punto y coma, por ejemplo 600;400.";
pub const ERROR_MEDIDA_ESPESOR: &str = "Escribí un solo valor: el espesor, por ejemplo 18.";
pub const ERROR_MEDIDAS_INVALIDAS: &str = "Las medidas tienen que ser mayores que cero.";
pub const ERROR_DISTANCIA: &str = "Escribí un solo valor: la distancia, por ejemplo 450.";
pub const ERROR_ANGULO: &str = "Escribí un solo valor: el ángulo en grados, por ejemplo 90.";
pub const ERROR_GRUPO_ANIDADO: &str = "Por ahora un grupo no puede tener otro grupo adentro: \
elegí piezas sueltas o desagrupá primero.";
pub const ERROR_COPIAR_EN_COMPONENTE: &str = "Por ahora no se puede copiar adentro de un \
componente: salí (Esc) y copiá el componente entero.";
pub const ERROR_SIN_GRUPOS: &str = "La selección no tiene grupos para desagrupar.";
pub const ERROR_ENTRAR_GRUPO: &str = "Seleccioná un grupo (o hacé doble clic en él) para editarlo.";
pub const ERROR_GIRO_NULO: &str = "El punto de referencia no puede ser el centro de giro.";
pub const ERROR_YA_NO_SE_PUEDE_CORREGIR: &str =
    "Ya no se puede corregir: hubo otro cambio después.";

// --- Panel Propiedades ---
pub const PROP_NOMBRE: &str = "Nombre";
pub const PROP_TIPO: &str = "Tipo";
pub const PROP_MEDIDAS: &str = "Medidas";
pub const PROP_ESPESORES_COMERCIALES: &str = "Espesores comerciales:";
pub const PROP_ESPESOR_TABLA: &str = "cepillada da de";
pub const PROP_VETA: &str = "Veta";
pub const PROP_TAPACANTOS: &str = "Tapacantos";
pub const PROP_NOTAS: &str = "Notas";
pub const PROP_VOLUMEN: &str = "Volumen";
pub const PROP_PESO: &str = "Peso aproximado";
pub const PROP_PESO_AYUDA: &str =
    "Calculado con la densidad del material. Es orientativo: cada partida de madera es distinta.";
pub const PROP_VARIAS: &str = "piezas seleccionadas";
pub const PROP_EN_GRUPO: &str = "En el grupo";
pub const PROP_EN_COMPONENTE: &str = "En el componente";
pub const PROP_COMPONENTE_AYUDA: &str = "Los cambios se aplican a todas las copias del componente.";
pub const PROP_MEDIDA_AYUDA: &str =
    "Escribí la medida y apretá Enter. Acepta mm, cm, m y pulgadas.";
pub const PROP_MATERIAL_VARIOS: &str = "(varios)";
pub const UNIDAD_DM3: &str = " dm³";
pub const UNIDAD_KG: &str = " kg";
pub const TIPO_TABLA: &str = "Tabla";
pub const TIPO_LISTON: &str = "Listón";
pub const TIPO_PLACA: &str = "Placa";
pub const TIPO_TARUGO: &str = "Tarugo o espiga";
pub const TIPO_TORNEADA: &str = "Torneada (cilindro)";
pub const VETA_LARGO: &str = "A lo largo";
pub const VETA_ANCHO: &str = "A lo ancho";
pub const VETA_SIN: &str = "Sin veta";
pub const CANTO_LARGO_1: &str = "Largo 1";
pub const CANTO_LARGO_2: &str = "Largo 2";
pub const CANTO_ANCHO_1: &str = "Ancho 1";
pub const CANTO_ANCHO_2: &str = "Ancho 2";
pub const TAPACANTO_NINGUNO: &str = "Ninguno";
pub const TAPACANTO_PVC045: &str = "PVC 0,45 mm";
pub const TAPACANTO_PVC2: &str = "PVC 2 mm";
pub const TAPACANTO_CHAPA: &str = "Chapa de madera";

// --- Aviso de medida no comercial ---
pub const AVISO_COMERCIAL: &str = "Medida no comercial:";
pub const AVISO_PLACA_LARGA: &str = "más larga que una placa de";
pub const AVISO_PLACA_ANCHA: &str = "más ancha que una placa de";
pub const AVISO_NO_HAY: &str = "no hay";
pub const AVISO_DE: &str = "de";
pub const AVISO_HAY: &str = "hay";
pub const AVISO_TABLA_LARGA: &str = "más larga que la tabla más larga";
pub const AVISO_TABLA_ANCHA: &str = "más ancha que una tabla de";
pub const AVISO_TABLA_GRUESA: &str = "más gruesa que una tabla de";
pub const AVISO_CEPILLADA_HASTA: &str = "cepillada (hasta";
pub const AVISO_Y: &str = "y";
pub const AVISO_FUENTE: &str =
    "Medidas orientativas de docs/MADERAS.md: confirmalas con el aserradero o el corralón.";

// --- Panel Árbol de piezas ---
pub const ICONO_GRUPO: &str = "📦";
pub const ICONO_COMPONENTE: &str = "🔗";
pub const ICONO_VISIBLE: &str = "👁";
pub const ICONO_BLOQUEADA: &str = "🔒";
pub const PROP_BLOQUEADA: &str = "bloqueada";
pub const ARBOL_BLOQUEADA: &str = "Bloqueada (Editar → Desbloquear)";
pub const ARBOL_OCULTAR: &str = "Ocultar";
pub const ARBOL_MOSTRAR: &str = "Mostrar";
pub const ARBOL_AYUDA: &str = "Clic: seleccionar (Ctrl suma). Doble clic: renombrar.";
pub const ARBOL_EDITAR_GRUPO: &str = "Editar por dentro";
pub const ARBOL_PIEZAS: &str = "piezas";
pub const SIN_NOMBRE: &str = "(sin nombre)";

// --- Panel Materiales ---
pub const MAT_CATEGORIA: &str = "Categoría";
pub const MAT_TODAS: &str = "Todas";
pub const MAT_USO: &str = "Uso";
pub const MAT_INTERIOR: &str = "Interior";
pub const MAT_EXTERIOR: &str = "Exterior";
pub const MAT_APTA: &str = "Apta para";
pub const MAT_COMPARAR: &str = "Comparar";
pub const MAT_COMPARAR_AYUDA: &str = "Marcá hasta 3 materiales para compararlos lado a lado.";
pub const MAT_VER_COMPARACION: &str = "Ver comparación";
pub const MAT_COMPARACION: &str = "Comparación de materiales";
pub const MAT_NINGUNO: &str = "Ningún material cumple con los filtros.";
pub const MAT_ELEGI: &str = "Elegí un material de la lista para ver su ficha.";
pub const MAT_DATOS_INCOMPLETOS: &str =
    "Datos incompletos: algunos valores no tienen una fuente confiable y quedan sin dato.";
pub const MAT_SIN_DATO: &str = "sin dato";
pub const MAT_DENSIDAD: &str = "Densidad";
pub const MAT_JANKA: &str = "Dureza Janka";
pub const MAT_MOE: &str = "Módulo de elasticidad (MOE)";
pub const MAT_MOR: &str = "Resistencia a la flexión (MOR)";
pub const MAT_CONTRACCION_T: &str = "Contracción tangencial";
pub const MAT_CONTRACCION_R: &str = "Contracción radial";
pub const MAT_EXTERIOR_SI: &str = "Apta para exterior";
pub const MAT_EXTERIOR_NO: &str = "Solo interior";
pub const MAT_TRABAJABILIDAD: &str = "Trabajabilidad";
pub const MAT_ENCOLADO: &str = "Encolado";
pub const MAT_ORIGEN: &str = "Origen";
pub const MAT_USOS: &str = "Usos";
pub const MAT_USALA: &str = "Usala cuando";
pub const MAT_EVITALA: &str = "Evitala cuando";
pub const MAT_AL_TRABAJARLA: &str = "Al trabajarla";
pub const MAT_PLACAS: &str = "Placas";
pub const MAT_ESPESORES: &str = "Espesores";
pub const MAT_FUENTE: &str = "Fuente:";
pub const MAT_PRIMARIA: &str = "primaria";
pub const MAT_SECUNDARIA: &str = "secundaria";
pub const MAT_NOTA: &str = "Nota:";
pub const MAT_RANGO: &str = "Rango:";
pub const MAT_USAR: &str = "Usar en piezas nuevas";
pub const MAT_APLICAR: &str = "Aplicar a la selección";
pub const MAT_DUPLICAR: &str = "Duplicar para editar";
pub const MAT_BORRAR: &str = "Borrar";
pub const MAT_GUARDAR: &str = "Guardar cambios";
pub const MAT_PROPIO: &str = "Material propio: viaja dentro del proyecto.";
pub const MAT_PROPIOS: &str = "MATERIALES PROPIOS";
pub const MAT_DATO_USUARIO: &str = "Dato cargado por el usuario";
pub const MAT_COLOR: &str = "Color";
pub const MAT_ORIENTATIVO: &str =
    "Los valores son orientativos: cambian con cada partida de madera y con la humedad.";
pub const MATERIAL_COPIA: &str = "copia";
pub const UNIDAD_KG_M3: &str = " kg/m³";
pub const UNIDAD_N: &str = " N";
pub const UNIDAD_MPA: &str = " MPa";
pub const UNIDAD_PCT: &str = " %";

/// Nombre para mostrar de un valor de `apta_para` del catálogo.
pub fn apta_para(clave: &str) -> &str {
    match clave {
        "cajon" => "Cajón",
        "estante" => "Estante",
        "estructura" => "Estructura",
        "exterior" => "Exterior",
        "fondo" => "Fondo",
        "mesa" => "Mesa",
        "pintado" => "Para pintar",
        "piso" => "Piso",
        "placard" => "Placard",
        "silla" => "Silla",
        "talla" => "Talla",
        "torneria" => "Tornería",
        otro => otro,
    }
}

/// Nombre para mostrar de los valores de texto del catálogo (trabajabilidad, encolado,
/// origen, figura).
pub fn valor_catalogo(clave: &str) -> &str {
    match clave {
        "facil" => "Fácil",
        "media" => "Media",
        "dificil" => "Difícil",
        "bueno" => "Bueno",
        "regular" => "Regular",
        "importada" => "Importada",
        "nativa" => "Nativa",
        "plantacion" => "De plantación",
        "recta" => "Recta",
        "entrelazada" => "Entrelazada",
        "jaspeada" => "Jaspeada",
        "ondulada" => "Ondulada",
        otro => otro,
    }
}

/// Texto de la pregunta antes de perder cambios.
pub fn pregunta_guardar(nombre: &str) -> String {
    format!("«{nombre}» tiene cambios sin guardar. Si no los guardás, se pierden.")
}

/// Texto del diálogo de recuperación al arrancar.
pub fn texto_recuperar(nombre: &str, antiguedad: std::time::Duration) -> String {
    format!(
        "Garlopa se cerró sin guardar los cambios. Hay una copia automática de «{nombre}» de {}.\n\n\
         Si la recuperás, revisala y guardala con otro nombre si hace falta.",
        hace(antiguedad)
    )
}

/// "hace 3 minutos", "hace 2 horas", "hace 4 días".
pub fn hace(d: std::time::Duration) -> String {
    let minutos = d.as_secs() / 60;
    match minutos {
        0 => "hace menos de un minuto".into(),
        1 => "hace 1 minuto".into(),
        2..60 => format!("hace {minutos} minutos"),
        60..120 => "hace 1 hora".into(),
        120..1440 => format!("hace {} horas", minutos / 60),
        1440..2880 => "hace 1 día".into(),
        _ => format!("hace {} días", minutos / 1440),
    }
}

// --- Despiece y lista de compras (Fase 3) ---
pub const PESTANA_DESPIECE: &str = "Despiece";
pub const PESTANA_SIMULACION: &str = "Simulación";
pub const ERROR_DATOS_INSUMOS: &str =
    "No se pudieron cargar los datos de insumos (cola, tapacantos, sobremedidas):";
pub const ERROR_EXPORTAR: &str = "No se pudo exportar:";
pub const ACCION_OPCIONES_DESPIECE: &str = "Cambiar opciones del despiece";

pub const DESPIECE_VER_DESPIECE: &str = "Despiece";
pub const DESPIECE_VER_COMPRAS: &str = "Compras";
pub const DESPIECE_OPCIONES: &str = "Opciones";
pub const DESPIECE_EXPORTAR_CSV: &str = "Exportar CSV…";
pub const DESPIECE_EXPORTAR_PDF: &str = "Exportar PDF…";
pub const DESPIECE_TITULO_EXPORTAR: &str = "Exportar despiece y compras";
pub const DESPIECE_ARCHIVO: &str = "despiece";
pub const FILTRO_CSV: &str = "Planilla CSV";
pub const FILTRO_PDF: &str = "Documento PDF";

// Planos (Archivo → Exportar planos…)
pub const ARCHIVO_EXPORTAR_PLANOS: &str = "Planos (PDF o DXF)…";
pub const PLANOS_TITULO: &str = "Exportar planos";
pub const PLANOS_FORMATO: &str = "Formato";
pub const PLANOS_ESCALA: &str = "Escala";
pub const PLANOS_ESCALA_AUTOMATICA: &str = "Automática";
pub const PLANOS_ISOMETRICA: &str = "Dibujar la isométrica";
pub const PLANOS_ROTULO: &str = "Rótulo";
pub const PLANOS_CAMPO_TITULO: &str = "Título";
pub const PLANOS_CAMPO_ESCUELA: &str = "Escuela";
pub const PLANOS_CAMPO_CURSO: &str = "Curso";
pub const PLANOS_CAMPO_ALUMNO: &str = "Alumno";
pub const PLANOS_CAMPO_PROFESOR: &str = "Profesor";
pub const PLANOS_CAMPO_FECHA: &str = "Fecha";
pub const PLANOS_CAMPO_TOLERANCIA: &str = "Tolerancia";
pub const PLANOS_PISTA_TITULO: &str = "el nombre del proyecto";
pub const PLANOS_PISTA_FECHA: &str = "la de hoy";
pub const PLANOS_PISTA_TOLERANCIA: &str = "por ejemplo ±0,5";
pub const PLANOS_CALCULANDO: &str = "Dibujando las vistas…";
pub const PLANOS_EXPORTANDO: &str = "Escribiendo el PDF…";
pub const PLANOS_EXPORTAR_PDF: &str = "Exportar PDF…";
pub const PLANOS_CERRAR: &str = "Cerrar";
pub const PLANOS_NO_ENTRA: &str = "Con esta escala las vistas no entran en la lámina. Elegí una escala más chica o un formato más grande.";
pub const PLANOS_AYUDA: &str = "Frente, planta y lateral izquierda en método E (ISO-E), con las líneas ocultas y las cotas generales. Las cotas que dibujaste con Acotar entran en la vista donde se ven de frente. Los datos del rótulo se guardan con el proyecto.";
pub const PLANOS_ARCHIVO: &str = "planos";
pub const PLANOS_TITULO_EXPORTAR: &str = "Guardar los planos";
pub const PLANOS_LAMINA_UNICA: &str = "1/1";
pub const ACCION_CAMBIAR_PLANOS: &str = "Cambiar los datos de los planos";
pub const PLANOS_POR_PIEZA: &str = "Una lámina por pieza";
pub const PLANOS_POR_PIEZA_AYUDA: &str = "Suma una lámina por cada pieza distinta del despiece: la cara A, los cantos y la cara B con sus mecanizados, acotados desde la esquina de abajo a la izquierda de cada cara, y una tabla de mecanizados.";
pub const PLANOS_EXPORTAR_DXF: &str = "Exportar DXF…";
pub const PLANOS_DXF_AYUDA: &str = "Las vistas de la primera lámina en DXF, con las piezas a tamaño real (1:1) y una capa por tipo de línea.";
pub const PLANOS_LAMINA_ANTERIOR: &str = "◀";
pub const PLANOS_LAMINA_SIGUIENTE: &str = "▶";
pub const PLANOS_ARCHIVO_DXF: &str = "vistas";
pub const PLANOS_TITULO_DXF: &str = "Guardar las vistas en DXF";
pub const FILTRO_DXF: &str = "Dibujo DXF";
pub const LAMINA_CARAS: [&str; 6] = [
    "Cara A", "Cara B", "Canto L1", "Canto L2", "Canto A1", "Canto A2",
];
pub const LAMINA_COLUMNA_CARA: &str = "Cara";
pub const LAMINA_COLUMNA_MECANIZADO: &str = "Mecanizado";
pub const LAMINA_COLUMNA_CANTIDAD: &str = "Cant.";
pub const LAMINA_PASANTE: &str = "pasante";
pub const LAMINA_AVELLANADO: &str = "Avellanado";
pub const LAMINA_RANURA: &str = "Ranura";
pub const LAMINA_CORTE: &str = "Corte inclinado";
pub const LAMINA_VETA: &str = "Veta";
pub const LAMINA_NOTA_TAPACANTO: &str = "Tapacanto:";
pub const LAMINA_NOTA_VETA: &str = "Veta:";

// Archivo → Exportar
pub const MENU_EXPORTAR: &str = "Exportar";
pub const EXPORTAR_PIEZAS_DXF: &str = "Piezas en DXF…";
pub const EXPORTAR_STL: &str = "Modelo en STL…";
pub const EXPORTAR_OBJ: &str = "Modelo en OBJ…";
pub const EXPORTAR_CORTES_PDF: &str = "Diagramas de corte (PDF)…";
pub const EXPORTAR_CORTES_AYUDA: &str = "Acomoda las piezas del despiece: las de placa en placas enteras, con cortes de guillotina, y las de macizo a lo largo de tablas comerciales. Una hoja por placa y una por sección de tabla.";
pub const EXPORTAR_TITULO_CORTES: &str = "Guardar los diagramas de corte";
pub const EXPORTAR_ARCHIVO_CORTES: &str = "cortes";
pub const EXPORTAR_SIN_CORTES: &str = "No hay piezas de placa ni de madera maciza para cortar.";
pub const EXPORTAR_TITULO_CARPETA_DXF: &str = "Elegir la carpeta para los DXF de las piezas";
pub const EXPORTAR_TITULO_STL: &str = "Guardar el modelo en STL";
pub const EXPORTAR_TITULO_OBJ: &str = "Guardar el modelo en OBJ";
pub const EXPORTAR_ARCHIVO_MODELO: &str = "modelo";
pub const FILTRO_STL: &str = "Modelo STL";
pub const FILTRO_OBJ: &str = "Modelo OBJ";
pub const EXPORTAR_SIN_PIEZAS: &str = "No hay piezas visibles para exportar.";
pub const EXPORTAR_TRABAJANDO: &str = "Exportando…";
pub const ERROR_DATOS_DIBUJO: &str = "No se pudieron leer los datos de dibujo técnico:";
pub const ERROR_PLANOS: &str = "No se pudieron armar los planos:";
pub const DESPIECE_VACIO: &str =
    "Todavía no hay piezas: dibujá alguna y acá aparece la lista de corte.";
pub const DESPIECE_USAR_DATO: &str = "↺";
pub const DESPIECE_USAR_DATO_AYUDA: &str = "Volver al valor de los datos de Garlopa";
pub const DESPIECE_DE_LOS_DATOS: &str = "de los datos";
pub const DESPIECE_SIN_DATO: &str = "sin dato: poné el tuyo";
pub const OPCION_SOBREMEDIDA_LARGO: &str = "Sobremedida del macizo, a lo largo:";
pub const OPCION_SOBREMEDIDA_ANCHO: &str = "Sobremedida del macizo, a lo ancho:";
pub const OPCION_HOJA_PLACA: &str = "Hoja de sierra para placa:";
pub const OPCION_HOJA_MACIZO: &str = "Hoja de sierra para macizo:";
pub const OPCION_DESCONTAR_TAPACANTO: &str = "Cortar las placas sin el espesor del tapacanto";
pub const OPCION_DESCONTAR_TAPACANTO_AYUDA: &str =
    "Así, con el canto pegado, la pieza queda a la medida del dibujo.";

pub const INFORME_MEDIDAS: &str = "Medidas en mm (largo × ancho × espesor).";
pub const INFORME_PIE: &str = "Garlopa · página {pagina} de {total}";
pub const DESPIECE_TITULO: &str = "Despiece (lista de corte)";
pub const DESPIECE_SIN_TAPACANTO: &str = "—";
pub const DESPIECE_SIN_OPERACIONES: &str = "—";
pub const COL_PIEZA: &str = "Pieza";
pub const COL_CANTIDAD: &str = "Cant.";
pub const COL_MATERIAL: &str = "Material";
pub const COL_TERMINADO: &str = "Terminada";
pub const COL_CORTE: &str = "Corte";
pub const COL_VETA: &str = "Veta";
pub const COL_TAPACANTO: &str = "Tapacanto";
pub const COL_OPERACIONES: &str = "Mecanizados";
pub const COL_SECCION: &str = "Sección";
pub const COL_LARGO: &str = "Largo";
pub const COL_PIES_TABLARES: &str = "Pies tablares";
pub const COL_ESPESOR: &str = "Espesor";
pub const COL_PLACA: &str = "Placa";
pub const COL_AREA_PIEZAS: &str = "Piezas";
pub const COL_APROVECHAMIENTO: &str = "Aprovechamiento";
pub const COL_HERRAJE: &str = "Herraje";
pub const COL_MEDIDA: &str = "Medida";
pub const COL_INSUMO: &str = "Insumo";
pub const COL_DETALLE: &str = "Detalle";

pub const COMPRAS_MACIZO: &str = "Madera maciza";
pub const COMPRAS_PLACAS: &str = "Placas";
pub const COMPRAS_HERRAJES: &str = "Herrajes";
pub const COMPRAS_TIRADORES: &str = "Tiradores";
pub const COL_MODELO: &str = "Modelo";
pub const COMPRAS_INSUMOS: &str = "Tapacanto y cola";
pub const NOTA_ESTIMADO_MACIZO: &str = "Estimado: cada pieza en la tabla comercial más angosta que la contiene, y los largos acomodados de mayor a menor con la hoja de sierra. No se aprovecha el ancho sobrante (para eso, el optimizador de cortes de la Fase 8). Medidas comerciales orientativas: confirmalas en el aserradero.";
pub const NOTA_ESTIMADO_PLACAS: &str = "Estimado: las piezas acomodadas en franjas a lo largo de la placa, como en una escuadradora, respetando la veta. Un optimizador de cortes puede ahorrar algo.";
pub const NOTA_HERRAJES: &str =
    "Los tornillos de fijación de bisagras, correderas y placas no están contados.";
pub const NOTA_INSUMOS: &str = "Tapacanto con el sobrante para refilar cada canto. Cola estimada sobre la superficie de contacto de las uniones encoladas (los herrajes desarmables, los tornillos solos y el fondo en su ranura van sin cola).";
pub const INSUMO_COLA: &str = "Cola vinílica";
pub const SIN_DATO: &str = "sin dato";

pub const HERRAJE_TARUGO: &str = "Tarugo de madera";
pub const HERRAJE_TORNILLO: &str = "Tornillo";
pub const HERRAJE_TORNILLO_OCULTO: &str = "Tornillo para tornillo oculto";
pub const HERRAJE_SOPORTE_ESTANTE: &str = "Soporte de estante";
pub const HERRAJE_PERNO_MINIFIX: &str = "Perno de minifix";
pub const HERRAJE_EXCENTRICA: &str = "Excéntrica de minifix";
pub const HERRAJE_BISAGRA: &str = "Bisagra de cazoleta";
pub const HERRAJE_CORREDERA: &str = "Corredera telescópica";
pub const HERRAJE_GALLETA: &str = "Galleta";
pub const HERRAJE_ESTAQUILLA: &str = "Estaquilla";
pub const HERRAJE_LENGUETA: &str = "Lengüeta suelta";
/// Materiales de los herrajes en el MTL del OBJ.
pub const MATERIAL_HERRAJE_MADERA: &str = "Madera de herrajes";
pub const MATERIAL_HERRAJE_METAL: &str = "Metal";
pub const MATERIAL_HERRAJE_ZAMAK: &str = "Zamak";

pub const FALTA_SOBREMEDIDA_LARGO: &str =
    "Falta el dato de sobremedida a lo largo para el macizo: se usó 0. Poné la tuya en Opciones.";
pub const FALTA_SOBREMEDIDA_ANCHO: &str =
    "Falta el dato de sobremedida a lo ancho para el macizo: se usó 0. Poné la tuya en Opciones.";
pub const FALTA_HOJA_PLACA: &str =
    "Falta el espesor de la hoja de sierra para placa: se usó 0. Poné el de tu sierra en Opciones.";
pub const FALTA_HOJA_MACIZO: &str = "Falta el espesor de la hoja de sierra para macizo: se usó 0. Poné el de tu sierra en Opciones.";
pub const FALTA_CONSUMO_COLA: &str =
    "Falta el consumo de cola por metro cuadrado: mirá el envase de la cola que uses.";

fn plural<'a>(n: impl Into<u64>, singular: &'a str, plural: &'a str) -> &'a str {
    if n.into() == 1 { singular } else { plural }
}

pub fn tapacanto_en(tipo: &str, largos: usize, cortos: usize) -> String {
    let mut partes = Vec::new();
    if largos > 0 {
        partes.push(format!(
            "{largos} {}",
            plural(largos as u64, "largo", "largos")
        ));
    }
    if cortos > 0 {
        partes.push(format!(
            "{cortos} {}",
            plural(cortos as u64, "corto", "cortos")
        ));
    }
    format!("{tipo}: {}", partes.join(" y "))
}

pub fn agujeros(n: u32, diametro: &str, profundidad: &str) -> String {
    format!(
        "{n} {} Ø{diametro} × {profundidad}",
        plural(n, "agujero", "agujeros")
    )
}

pub fn agujeros_pasantes(n: u32, diametro: &str) -> String {
    format!(
        "{n} {} Ø{diametro}",
        plural(n, "agujero pasante", "agujeros pasantes")
    )
}

pub fn avellanados(n: u32) -> String {
    format!("{n} {}", plural(n, "avellanado", "avellanados"))
}

pub fn ranuras(n: u32, ancho: &str, profundidad: &str) -> String {
    format!(
        "{n} {} {ancho} × {profundidad}",
        plural(n, "ranura", "ranuras")
    )
}

pub fn rebajes(n: u32, ancho: &str, profundidad: &str) -> String {
    format!(
        "{n} {} {ancho} × {profundidad}",
        plural(n, "rebaje", "rebajes")
    )
}

pub fn cajas(n: u32, largo: &str, ancho: &str, profundidad: &str) -> String {
    format!(
        "{n} {} {largo} × {ancho} × {profundidad} de hondo",
        plural(n, "caja", "cajas")
    )
}

pub fn cortes_inclinados(n: u32) -> String {
    format!(
        "{n} {} (colas o ingletes)",
        plural(n, "corte inclinado", "cortes inclinados")
    )
}

pub fn falta_espesor_tapacanto(tipo: &str) -> String {
    format!("Falta el espesor del tapacanto {tipo}: las placas se cortan sin descontarlo.")
}

pub fn falta_sobrante_tapacanto(tipo: &str) -> String {
    format!("Falta el sobrante por canto del tapacanto {tipo}: se contó el largo justo.")
}

pub fn con_tablas_encoladas(corte: &str, n: u32, ancho: &str) -> String {
    format!("{corte}, en {n} tablas encoladas de {ancho} de ancho")
}

pub fn con_espejo(nombres: &str, n: usize) -> String {
    format!("{nombres} ({n} en espejo)")
}

pub fn nota_corte(sobremedida_largo: &str, sobremedida_ancho: &str, descontar: bool) -> String {
    let placas = if descontar {
        "En placas, la medida de corte es la terminada menos el espesor del tapacanto."
    } else {
        "En placas, se corta a la medida terminada."
    };
    format!(
        "{placas} En macizo, es en bruto: {sobremedida_largo} mm de más a lo largo, {sobremedida_ancho} mm a lo ancho, y el espesor de la tabla comercial (entre paréntesis). «En espejo»: la pieza se corta igual pero se perfora del otro lado."
    )
}

pub fn sin_material(nombres: &str) -> String {
    format!("Estas piezas tienen un material que no se encontró y no están en la lista: {nombres}.")
}

pub fn no_entran(nombres: &str) -> String {
    format!("No salen de ninguna tabla o placa comercial (son más grandes): {nombres}.")
}

/// «Tirador de barra, 128 mm entre agujeros» o «Pomo».
pub fn nombre_tirador(tipo: nucleo::TipoTirador, entre_agujeros: f64) -> String {
    use nucleo::TipoTirador;
    match tipo {
        TipoTirador::Barra => format!(
            "Tirador de barra, {} entre agujeros",
            mm_texto(entre_agujeros)
        ),
        TipoTirador::Perfil => format!("Tirador de perfil, {}", mm_texto(entre_agujeros)),
        TipoTirador::Pomo => "Pomo".to_owned(),
    }
}

pub fn codo(n: u32) -> String {
    format!("codo {n}")
}

pub fn total_de(material: &str) -> String {
    format!("Total de {material}")
}

pub fn pies_piezas_y_tablas(piezas: &str, tablas: &str) -> String {
    format!("piezas {piezas} · tablas {tablas}")
}

pub fn correderas_pares(n: u32) -> String {
    let pares = n.div_ceil(2);
    format!("{n} ({pares} {})", plural(pares, "par", "pares"))
}

pub fn en_cantos(n: u32) -> String {
    format!("en {n} {}", plural(n, "canto", "cantos"))
}

pub fn area_encolada(m2: &str) -> String {
    format!("sobre {m2} m² encolados")
}

pub fn informe_titulo(proyecto: &str) -> String {
    format!("Despiece y compras: {proyecto}")
}

pub fn informe_fecha(fecha: &str) -> String {
    format!("Fecha: {fecha}")
}

pub fn exportado_en(ruta: &str) -> String {
    format!("Exportado en {ruta}")
}

pub fn planos_escala_usada(escala: &str) -> String {
    format!("Escala {escala}")
}

pub fn lamina_cantidad(n: usize, en_espejo: usize) -> String {
    if en_espejo > 0 {
        format!("Cantidad: {n} ({en_espejo} en espejo)")
    } else {
        format!("Cantidad: {n}")
    }
}

pub fn exportadas_piezas_dxf(n: usize, carpeta: &str) -> String {
    format!(
        "{n} {} en {carpeta}",
        plural(n as u32, "DXF exportado", "DXF exportados")
    )
}

// --- Simulación (Fase 4) ---
pub const ERROR_DATOS_SIMULACION: &str = "No se pudieron leer los datos de la simulación:";
pub const INSTRUCCION_CARGAS: &str = "Clic en una pieza para cargarla en toda su superficie; \
     Ctrl + clic para una carga en un punto. El preset se elige en el panel Simulación.";
pub const INSTRUCCION_CARGAS_PESO: &str = "Escribí el peso en kg y Enter. Esc cancela.";
pub const MEDIDAS_PESO: &str = "Peso (kg):";
pub const MENSAJE_CARGAS_PRIMERO_PIEZA: &str = "Primero hacé clic en la pieza que querés cargar.";
pub const ERROR_CARGA_KG: &str = "El peso tiene que ser mayor que cero.";
pub const ERROR_PRESET_SIN_DATO: &str =
    "Ese preset todavía no tiene un valor con fuente: escribí los kg a mano.";
pub const ACCION_CARGAR: &str = "Cargar pieza";
pub const ACCION_CAMBIAR_CARGA: &str = "Cambiar carga";
pub const ACCION_BORRAR_CARGA: &str = "Borrar carga";
pub const SIMULACION_ORIENTATIVA: &str = "Resultados orientativos";
pub const SIMULACION_ORIENTATIVA_DETALLE: &str = "Son estimaciones con teoría de vigas y \
     datos de tablas: la madera real varía mucho. Sirven para comparar y para darse cuenta de \
     un problema; no reemplazan el cálculo de un profesional.";
pub const SIMULACION_PRESET: &str = "Carga para la herramienta Cargas (K)";
pub const SIMULACION_PRESET_A_MANO: &str = "Escribir los kg";
pub const SIMULACION_SIN_PRESETS: &str =
    "Todavía no hay presets con fuente: escribí los kg después de hacer clic en la pieza.";
pub const SIMULACION_SIN_CARGAS: &str = "No hay cargas. Elegí la herramienta Cargas (K) y \
     hacé clic en un estante para ver cuánto flexa.";
pub const SIMULACION_CALCULANDO: &str = "Calculando…";
pub const SIMULACION_SIN_CALCULAR: &str = "No se pudo calcular";
pub const SIMULACION_ELEGIR_PIEZA: &str = "Elegir la pieza en el visor";
pub const SIMULACION_FLECHA: &str = "Flecha";
pub const SIMULACION_LUZ: &str = "Luz";
pub const SIMULACION_SEGURIDAD: &str = "Factor de seguridad";
pub const SIMULACION_CARGA_MAXIMA: &str = "Aguanta hasta";
pub const PARAM_APERTURA: &str = "Apertura";
pub const PARAM_APERTURA_AYUDA: &str = "Hasta dónde se abre la puerta: el ángulo del modelo de \
     bisagra (datos de Blum). La herramienta Probar y los choques lo usan.";
pub const APERTURA_SIN_ELEGIR: &str = "90° (sin elegir)";
pub const SIMULACION_FLEXION: &str = "Flexión de estantes";
pub const VUELCO_TITULO: &str = "Vuelco del mueble";
pub const VUELCO_ABIERTOS: &str = "Cajones y puertas abiertos";
pub const VUELCO_ABIERTOS_AYUDA: &str = "Los cajones salen todo lo que da la corredera y las \
     puertas giran 90° sobre sus bisagras (como en el ensayo ASTM F2057-23). Solo para el \
     cálculo: el modelo no cambia.";
pub const VUELCO_CARGA_CAJON: &str = "Carga en el cajón abierto";
pub const VUELCO_CARGA_CAJON_AYUDA: &str = "El peso del ensayo ASTM F2057-23 (27,2 kg, ver \
     data/simulacion.json) colgado del frente del cajón abierto que más lo hace volcar. Abre \
     todos los cajones y puertas, como el ensayo.";
pub const VUELCO_FUERZA: &str = "Fuerza horizontal arriba";
pub const VUELCO_FUERZA_AYUDA: &str = "Alguien que se apoya o tira: la fuerza del ensayo \
     ASTM F2057-23 (44,5 N) en el borde de arriba, a no más de 1422 mm del piso, hacia el \
     lado más desfavorable.";
pub const VUELCO_CARGAS_USO: &str = "Con las cargas de uso";
pub const VUELCO_CARGAS_USO_AYUDA: &str =
    "Suma el peso de las cargas puestas con la herramienta Cargas (K).";
pub const VUELCO_VACIO: &str = "Sin escenarios marcados: se calcula el mueble vacío y cerrado.";
pub const VUELCO_NO_VUELCA: &str = "No vuelca";
pub const VUELCO_VUELCA: &str = "Vuelca";
pub const VUELCO_ANCLADO: &str = "Anclado a la pared: no vuelca";
pub const VUELCO_MASA: &str = "Peso";
pub const VUELCO_MARGEN: &str = "Margen hasta el borde";
pub const VUELCO_FUERZA_QUE_VUELCA: &str = "Fuerza que lo vuelca";
pub const VUELCO_ANGULO: &str = "Ángulo crítico";
pub const VUELCO_AGREGAR_ANCLAJE: &str = "Agregar anclaje a la pared";
pub const VUELCO_AGREGAR_ANCLAJE_AYUDA: &str = "Pone un anclaje atrás y arriba del mueble: \
     un fleje o escuadra antivuelco, con tarugo y tornillo a la pared.";
pub const VUELCO_VER_COMO: &str = "Ver cómo vuelca";
pub const VUELCO_VER_COMO_AYUDA: &str = "Una animación del mueble cayendo (con rapier, como un \
     solo cuerpo rígido). Es solo para mirar: el resultado es el de arriba.";
pub const VUELCO_DETENER: &str = "Detener";
pub const VUELCO_SACAR_ANCLAJE: &str = "Sacar el anclaje";
pub const ACCION_ANCLAR: &str = "Anclar a la pared";
pub const ACCION_SACAR_ANCLAJE: &str = "Sacar anclaje";
pub const CARGA: &str = "Carga";
pub const CARGA_REPARTIDA: &str = "repartida";
pub const CARGA_PUNTUAL: &str = "en un punto";
pub const CARGA_SOSTENIDA: &str = "Sostenida";
pub const CARGA_SOSTENIDA_AYUDA: &str = "Queda puesta mucho tiempo (libros en un estante): \
     con los meses, la madera se sigue curvando (fluencia).";
pub const CARGA_BORRAR: &str = "Borrar la carga";

// --- Resistencia de uniones (Fase 5) ---
pub const RESISTENCIA_TITULO: &str = "Uniones";
pub const RESISTENCIA_AYUDA: &str = "Cuánto peso le llega a cada unión (de las cargas, de los \
     cajones y de las puertas) y cuánto aguanta según el fabricante. Verde: no pasa de lo \
     que declara el fabricante; rojo: lo pasa.";
pub const RESISTENCIA_NINGUNA: &str = "Ninguna unión sostiene peso. Poné cargas con la \
     herramienta Cargas (K), o agregá cajones con correderas y puertas con bisagras.";
pub const RESISTENCIA_SIN_UNIONES: &str = "El proyecto no tiene uniones.";
pub const RESISTENCIA_POR_CONTACTO: &str =
    "La pieza se apoya en la otra: el peso pasa por contacto y la unión casi no trabaja.";
pub const RESISTENCIA_VER: &str = "Ver";
pub const RESISTENCIA_VER_AYUDA: &str = "Selecciona las dos piezas de la unión.";
pub const RESISTENCIA_DECLARADA_AYUDA: &str = "Lo que declara el fabricante ya trae su margen: \
     por eso no hay amarillo. Soportes: Häfele; correderas: Accuride; bisagras: Blum (ver \
     docs/FUENTES_HERRAJES.md y FUENTES_SIMULACION.md).";

/// «3 uniones no sostienen peso.»
pub fn resistencia_sin_carga(n: usize) -> String {
    if n == 1 {
        "1 unión no sostiene peso.".to_owned()
    } else {
        format!("{n} uniones no sostienen peso.")
    }
}

/// El renglón de una unión: «Sistema 32: Lateral – Estante».
pub fn resistencia_titulo(union: &str, a: &str, b: &str) -> String {
    format!("{union}: {a} – {b}")
}

/// Lo que sostiene una unión (`n` en N) y de qué.
pub fn resistencia_sostiene(n: f64, de: &str) -> String {
    format!(
        "Sostiene {} ({} N) de {de}.",
        kg(n / simulacion::flexion::GRAVEDAD),
        decimal(n, 0)
    )
}

/// Lo que aguanta y cuánto usa.
pub fn resistencia_aguanta(capacidad_n: f64, uso: f64) -> String {
    format!(
        "Aguanta {} según el fabricante: usa el {} %.",
        kg(capacidad_n / simulacion::flexion::GRAVEDAD),
        decimal(uso * 100.0, 0)
    )
}

pub const RESISTENCIA_SIN_DATO: &str =
    "No hay un dato con fuente de cuánto aguanta esta unión de costado (al corte).";

/// No se pudo pesar la puerta o el cajón.
pub fn resistencia_sin_peso(de: &str) -> String {
    format!("No se pudo pesar {de}: a una pieza le falta la densidad del material.")
}

pub fn decimal(valor: f64, decimales: usize) -> String {
    nucleo::medida::formatear(valor, decimales)
}

pub fn exageracion(valor: f64) -> String {
    format!("×{}", decimal(valor, if valor < 10.0 { 1 } else { 0 }))
}

pub fn mm_texto(valor: f64) -> String {
    format!("{} mm", decimal(valor, 0))
}

pub fn kg(valor: f64) -> String {
    format!("{} kg", decimal(valor, if valor < 10.0 { 1 } else { 0 }))
}

pub fn carga_en_visor(valor: f64) -> String {
    kg(valor)
}

pub fn factor_seguridad(f: f64) -> String {
    if f.is_finite() {
        decimal(f, 1)
    } else {
        "—".to_owned()
    }
}

/// «2,3 mm (L/350)».
pub fn flecha(flecha: f64, luz: f64) -> String {
    if flecha > 1e-9 {
        format!("{} mm (L/{})", decimal(flecha, 1), decimal(luz / flecha, 0))
    } else {
        "0 mm".to_owned()
    }
}

pub fn preset_con_valor(
    nombre: &str,
    valor: f64,
    tipo: nucleo::datos_simulacion::TipoPreset,
) -> String {
    use nucleo::datos_simulacion::TipoPreset;
    let unidad = match tipo {
        TipoPreset::DistribuidaPorMetro => "kg/m",
        TipoPreset::DistribuidaPorM2 => "kg/m²",
        TipoPreset::Puntual => "kg",
    };
    format!("{nombre} ({} {unidad})", decimal(valor, 1))
}

pub fn semaforo(s: simulacion::flexion::Semaforo) -> &'static str {
    use simulacion::flexion::Semaforo;
    match s {
        Semaforo::Verde => "Aguanta bien",
        Semaforo::Amarillo => "Aguanta, pero se nota",
        Semaforo::Rojo => "No aguanta",
    }
}

pub fn sin_calcular(m: simulacion::flexion::SinCalcular) -> &'static str {
    use simulacion::flexion::SinCalcular;
    match m {
        SinCalcular::NoHorizontal => {
            "La pieza no está acostada: por ahora solo se calcula la flexión de piezas \
             horizontales."
        }
        SinCalcular::SinApoyos => {
            "No tiene uniones que la sostengan de los dos lados. Uní la pieza a sus apoyos \
             (laterales, patas, travesaños) para calcularla."
        }
        SinCalcular::SinDatos => {
            "El material no tiene el MOE en el catálogo: no se puede calcular."
        }
        SinCalcular::ContraLaVeta => {
            "La luz va contra la veta y el catálogo no tiene el MOE en esa dirección. \
             Revisá la veta de la pieza."
        }
    }
}

pub fn aviso_flexion(a: simulacion::flexion::Aviso) -> &'static str {
    use simulacion::flexion::Aviso;
    match a {
        Aviso::SinFluencia => {
            "Falta el dato de fluencia de este material: con los meses la flecha puede ser mayor."
        }
        Aviso::SinMor => "Falta el MOR del material: no se calculó si se rompe.",
        Aviso::SinPesoPropio => "Falta la densidad del material: no se sumó el peso de la pieza.",
        Aviso::RanuraComoApoyoSimple => {
            "La ranura encolada se calculó como un apoyo simple (del lado seguro): la flecha \
             real puede ser algo menor."
        }
    }
}

/// La explicación en palabras, como pide la especificación (6): qué pasa y qué hacer.
pub fn explicacion_flexion(nombre: &str, c: &simulacion::flexion::Calculo) -> String {
    use simulacion::flexion::{FLECHA_VERDE, SEGURIDAD_AMARILLA, Semaforo, Sugerencia};
    let mut texto = format!(
        "«{nombre}» flexa {} mm con {}",
        decimal(c.flecha, 1),
        kg(c.carga_kg)
    );
    texto.push_str(match c.semaforo {
        Semaforo::Verde => ": no se nota.",
        Semaforo::Amarillo => ": se va a notar, pero aguanta.",
        Semaforo::Rojo => ": no aguanta bien.",
    });
    if c.semaforo != Semaforo::Verde {
        texto.push_str(&format!(
            " Para que no se note, la flecha tendría que quedar en {} mm o menos.",
            decimal(c.luz / FLECHA_VERDE, 1)
        ));
    }
    if c.factor_seguridad.is_some_and(|f| f < SEGURIDAD_AMARILLA) {
        texto.push_str(" Con este peso queda cerca de romperse.");
    }
    if c.con_fluencia && c.flecha > c.flecha_inicial + 0.05 {
        texto.push_str(&format!(
            " Recién cargado flexa {} mm; con los meses, la fluencia lo lleva a {} mm.",
            decimal(c.flecha_inicial, 1),
            decimal(c.flecha, 1)
        ));
    }
    let sugerencias: Vec<String> = c
        .sugerencias
        .iter()
        .map(|s| match s {
            Sugerencia::Espesor(h) => format!("subí el espesor a {} mm", decimal(*h, 1)),
            Sugerencia::ApoyoAlMedio => "agregá un apoyo en el medio".to_owned(),
        })
        .collect();
    if let Some((primera, resto)) = sugerencias.split_first() {
        let mut s = primera.clone();
        for r in resto {
            s.push_str(" o ");
            s.push_str(r);
        }
        let mut letras = s.chars();
        let mayuscula: String = letras
            .next()
            .map(|c| c.to_uppercase().collect::<String>())
            .unwrap_or_default();
        texto.push_str(&format!(" {mayuscula}{}.", letras.as_str()));
    } else if c.semaforo != Semaforo::Verde {
        texto.push_str(" Probá con una pieza más gruesa, un material más rígido o un apoyo más.");
    }
    if let Some(maxima) = c.carga_maxima_kg
        && c.semaforo != Semaforo::Rojo
    {
        texto.push_str(&format!(
            " Aguanta hasta unos {} antes de pasar a rojo.",
            kg(maxima)
        ));
    }
    texto
}

pub fn grados(valor: f64) -> String {
    format!("{}°", decimal(valor, 1))
}

/// «120 mm» o «35 mm afuera».
pub fn margen_vuelco(margen: f64) -> String {
    if margen >= 0.0 {
        mm_texto(margen)
    } else {
        format!("{} afuera", mm_texto(-margen))
    }
}

/// «85 N (8,7 kg) a 1200 mm del piso».
pub fn fuerza_vuelco(n: f64, altura: f64) -> String {
    if n <= 0.0 {
        return "—".to_owned();
    }
    format!(
        "{} N ({}) a {} del piso",
        decimal(n, 0),
        kg(n / simulacion::flexion::GRAVEDAD),
        mm_texto(altura)
    )
}

pub fn vuelco_sin_calcular(m: simulacion::vuelco::SinCalcular) -> &'static str {
    use simulacion::vuelco::SinCalcular;
    match m {
        SinCalcular::SinPiezas => "No hay piezas visibles.",
        SinCalcular::SinMasa => {
            "Ningún material de las piezas tiene la densidad en el catálogo: no se puede \
             calcular el peso."
        }
        SinCalcular::SinApoyo => {
            "Lo que toca el piso no forma una base: revisá que el mueble se apoye en el piso."
        }
    }
}

pub fn aviso_vuelco(a: simulacion::vuelco::Aviso) -> String {
    use simulacion::vuelco::Aviso;
    match a {
        Aviso::SinDensidad(n) => {
            format!("{n} pieza(s) sin densidad en el catálogo: no se contó su peso.")
        }
        Aviso::SinDatoCargaCajon => {
            "Falta el dato de la carga del cajón: ese escenario no se sumó.".to_owned()
        }
        Aviso::SinDatoFuerza => {
            "Falta el dato de la fuerza horizontal: ese escenario no se sumó.".to_owned()
        }
        Aviso::SinCajones => {
            "No hay cajones con correderas: la carga del cajón no se sumó.".to_owned()
        }
        Aviso::PuertaNoVertical(n) => format!(
            "{n} puerta(s) con bisagras que no son verticales (rebatibles): no se abrieron."
        ),
        Aviso::MovilTrabado(n) => {
            format!("{n} cajón(es) o puerta(s) unidos con uniones fijas al mueble: no se abrieron.")
        }
        Aviso::MasBajoQueElEnsayo(mm) => format!(
            "El mueble mide menos de {}: el ensayo ASTM F2057-23 no se le aplica, pero igual \
             sirve de referencia.",
            mm_texto(mm)
        ),
    }
}

/// La explicación del vuelco en palabras: qué pasa y qué hacer.
pub fn explicacion_vuelco(
    r: &simulacion::vuelco::Resultado,
    e: simulacion::vuelco::Escenarios,
) -> String {
    use simulacion::vuelco::Estado;
    let mut escenarios = Vec::new();
    if e.abiertos || e.carga_cajon {
        escenarios.push("los cajones y puertas abiertos");
    }
    if e.carga_cajon && r.carga_cajon.is_some() {
        escenarios.push("peso en un cajón");
    }
    if e.fuerza_arriba {
        escenarios.push("alguien que tira de arriba");
    }
    if e.cargas_uso {
        escenarios.push("las cargas de uso");
    }
    let con = match escenarios.split_last() {
        None => "Vacío y cerrado".to_owned(),
        Some((ultimo, [])) => format!("Con {ultimo}"),
        Some((ultimo, resto)) => format!("Con {} y {ultimo}", resto.join(", ")),
    };
    let vuelca = r.margen < 0.0;
    match (r.estado, vuelca) {
        (Estado::Anclado, true) => format!(
            "{con}, sin el anclaje volcaría ({} del borde de apoyo). El anclaje lo sostiene: \
             revisá que vaya a una pared firme, con tarugos y tornillos adecuados.",
            margen_vuelco(r.margen)
        ),
        (Estado::Anclado, false) => format!(
            "Está anclado a la pared. {con} no volcaría igual: le quedan {} hasta el borde.",
            mm_texto(r.margen)
        ),
        (_, true) => format!(
            "{con}, el mueble vuelca: su centro de masa queda {} del borde de apoyo. \
             Anclalo a la pared con un fleje o escuadra antivuelco.",
            margen_vuelco(r.margen)
        ),
        (_, false) => format!(
            "{con}, no vuelca: al centro de masa le quedan {} hasta el borde de apoyo. Para \
             volcarlo habría que tirar de arriba con {} o inclinarlo {}.",
            mm_texto(r.margen),
            fuerza_vuelco(r.fuerza_vuelco_n, r.altura_fuerza),
            grados(r.angulo_critico)
        ),
    }
}

/// «tirador de Frente del cajón».
/// El nombre de una parte de la habitación en los mensajes de choque.
pub fn parte_habitacion(parte: nucleo::habitacion::Parte) -> &'static str {
    use nucleo::habitacion::{Lado, Parte};
    match parte {
        Parte::Pared(Lado::Fondo) => "la pared del fondo",
        Parte::Pared(Lado::Izquierda) => "la pared izquierda",
        Parte::Pared(Lado::Derecha) => "la pared derecha",
        Parte::Pared(Lado::Frente) => "la pared del frente",
        Parte::Zocalo(Lado::Fondo) => "el zócalo del fondo",
        Parte::Zocalo(Lado::Izquierda) => "el zócalo de la izquierda",
        Parte::Zocalo(Lado::Derecha) => "el zócalo de la derecha",
        Parte::Zocalo(Lado::Frente) => "el zócalo del frente",
        Parte::Piso => "el piso",
    }
}

pub const ANCLAJE_SIN_PARED: &str =
    "El anclaje no tiene una pared detrás: corré la habitación o el mueble (Ver → Habitación…).";

pub fn anclaje_lejos(pared: &str, mm: f64) -> String {
    format!(
        "El anclaje está a {} mm de {pared}: para atornillarlo, el mueble tiene que quedar contra la pared.",
        nucleo::medida::formatear(mm, 0)
    )
}

pub fn anclaje_en(pared: &str) -> String {
    format!("Anclado a {pared}.")
}

pub fn tirador_de(pieza: &str) -> String {
    format!("tirador de {pieza}")
}

/// «Puerta izquierda choca con tirador de Frente del cajón a los 146,6°» (o «a los 112,5 mm»
/// en un cajón). Con `su_tirador`, lo que choca es el tirador del móvil.
pub fn mensaje_choque(
    movil: &str,
    su_tirador: bool,
    contra: &[String],
    valor: f64,
    es_cajon: bool,
) -> String {
    let donde = if es_cajon {
        format!("a los {} mm", nucleo::medida::formatear(valor, 1))
    } else {
        format!("a los {}°", nucleo::medida::formatear(valor, 1))
    };
    let contra = match contra {
        [] => String::new(),
        [uno] => uno.clone(),
        [inicio @ .., ultimo] => format!("{} y {ultimo}", inicio.join(", ")),
    };
    let quien = if su_tirador {
        format!("El tirador de {movil}")
    } else {
        movil.to_owned()
    };
    format!("{quien} choca con {contra} {donde}")
}

pub fn mensaje_plantilla_insertada(nombre: &str) -> String {
    format!("«{nombre}» armado: sus piezas son normales y se editan como cualquier otra.")
}

// Asistente de plantillas (Fase 7).
pub const PLANTILLA_TITULO_NUEVO: &str = "Nuevo desde plantilla";
pub const PLANTILLA_TITULO_INSERTAR: &str = "Insertar plantilla";
pub const PLANTILLA_NINGUNA: &str = "Todavía no hay plantillas incluidas.";
pub const PLANTILLA_SIN_VALOR: &str = "* Medida sin valor por defecto: no encontramos una fuente confiable, así que la tenés que escribir vos.";
pub const PLANTILLA_SIN_FUENTE: &str = "Sin fuente: escribí la medida que uses en tu taller.";
pub const PLANTILLA_RESTABLECER: &str = "Volver a los valores por defecto";
pub const PLANTILLA_OPCIONAL: &str = "(opcional)";
pub const PLANTILLA_NO_ENTRA_ANCHO: &str =
    "Con ese ancho no queda lugar entre los laterales (o entre las patas).";
pub const PLANTILLA_NO_ENTRA_ALTO: &str = "Con ese alto no entran las piezas: revisá el alto, los espesores y las alturas de los travesaños.";
pub const PLANTILLA_NO_ENTRA_PROFUNDIDAD: &str =
    "Con esa profundidad no queda lugar para el fondo.";
pub const PLANTILLA_NO_ENTRA_PUERTAS: &str = "Con esa luz las puertas quedan sin ancho.";
pub const PLANTILLA_NO_ENTRA_DEMASIADO_ANCHO: &str =
    "Con ese ancho harían falta más de dos puertas: armá dos módulos, uno al lado del otro.";
pub const PLANTILLA_NO_ENTRA_CAJONES: &str = "Con esas medidas los cajones quedan más bajos que la corredera, o sin lugar: probá con menos cajones o más alto.";
pub const PLANTILLA_NO_ENTRA_BARRAL: &str =
    "El barral tiene que quedar entre el piso y el techo del placard.";
pub const PLANTILLA_NO_ENTRA_CABECERA: &str =
    "La cabecera tiene que ser más alta que el borde de los laterales.";
pub const PLANTILLA_NO_ENTRA_ESPIGA: &str = "La espiga no entra en la pata: el retiro más el espesor del faldón (o del travesaño) no puede pasar la sección de la pata, y la tabla que la recibe tiene que tener lugar para la caja.";
pub const PLANTILLA_NO_ENTRA_ESTANTES: &str =
    "Los estantes no entran entre la base y el techo: probá con menos estantes o menos separación.";

pub fn plantilla_datos_rotos(detalle: &str) -> String {
    format!("No se pudieron leer las plantillas: {detalle}")
}

pub fn plantilla_no_es_numero(nombre: &str) -> String {
    format!("«{nombre}» tiene que ser un número.")
}

pub fn plantilla_falta(nombre: &str) -> String {
    format!("Falta escribir «{nombre}».")
}

pub fn plantilla_fuera_de_rango(nombre: &str, min: Option<&str>, max: Option<&str>) -> String {
    match (min, max) {
        (Some(a), Some(b)) => format!("«{nombre}» tiene que estar entre {a} y {b}."),
        (Some(a), None) => format!("«{nombre}» tiene que ser {a} o más."),
        (None, Some(b)) => format!("«{nombre}» tiene que ser {b} o menos."),
        (None, None) => format!("«{nombre}» está fuera de rango."),
    }
}

pub fn plantilla_no_entero(nombre: &str) -> String {
    format!("«{nombre}» tiene que ser un número entero, sin coma.")
}

pub fn plantilla_sin_herraje(union: &str) -> String {
    format!("Faltan los datos del herraje para la unión «{union}».")
}

pub fn plantilla_sin_armar(id: &str) -> String {
    format!("La plantilla «{id}» todavía no se sabe armar.")
}

pub fn plantilla_rango(min: &str, max: &str) -> String {
    format!("Entre {min} y {max}.")
}

pub fn plantilla_minimo(min: &str) -> String {
    format!("Desde {min}.")
}

pub fn plantilla_maximo(max: &str) -> String {
    format!("Hasta {max}.")
}

pub fn plantilla_fuente(fuente: &str, tipo: Option<&str>) -> String {
    match tipo {
        Some(t) => format!("Fuente ({t}): {fuente}"),
        None => format!("Fuente: {fuente}"),
    }
}

pub fn mensaje_biblioteca_guardado(nombre: &str) -> String {
    format!(
        "«{nombre}» se guardó en la biblioteca. Lo encontrás en Archivo → Insertar de la biblioteca."
    )
}

pub fn mensaje_biblioteca_insertado(nombre: &str) -> String {
    format!("«{nombre}» insertado: sus piezas son normales y se editan como cualquier otra.")
}

/// Título de una hoja de cortes: tablero y espesor.
pub fn titulo_cortes(material: &str, espesor: &str) -> String {
    format!("{material} · {espesor} mm")
}

/// Subtítulo de una hoja de cortes.
pub fn subtitulo_cortes(
    n: usize,
    total: usize,
    placa: [&str; 2],
    hoja: &str,
    aprovechamiento: f64,
) -> String {
    format!(
        "Placa {n} de {total} · {} × {} mm · hoja de sierra {hoja} mm · aprovechamiento de la placa {:.0} % · medidas de corte en mm, acomodo orientativo",
        placa[0],
        placa[1],
        aprovechamiento * 100.0
    )
}

/// Aviso al terminar de escribir los diagramas de corte.
pub fn exportados_cortes(placas: usize, tablas: usize, no_entran: usize, ruta: &str) -> String {
    let mut partes = Vec::new();
    if placas > 0 {
        partes.push(if placas == 1 {
            "1 placa".to_owned()
        } else {
            format!("{placas} placas")
        });
    }
    if tablas > 0 {
        partes.push(if tablas == 1 {
            "1 tabla".to_owned()
        } else {
            format!("{tablas} tablas")
        });
    }
    let base = format!(
        "Diagramas de corte ({}) guardados en {ruta}.",
        partes.join(" y ")
    );
    if no_entran == 0 {
        base
    } else {
        format!(
            "{base} {no_entran} pieza(s) no salen de ninguna placa ni tabla comercial y no están dibujadas."
        )
    }
}

/// Título de una hoja de tablas: madera y sección comercial.
pub fn titulo_tablas(material: &str, seccion: &str) -> String {
    format!("{material} · {seccion}")
}

/// Subtítulo de una hoja de tablas.
pub fn subtitulo_tablas(tablas: usize, metros: &str, hoja: &str) -> String {
    format!(
        "{tablas} tabla(s), {metros} m en total · hoja de sierra {hoja} mm · medidas en bruto (largo × ancho) en mm; a lo ancho, sin escala · acomodo orientativo"
    )
}

/// Rótulo de una tabla en el diagrama.
pub fn rotulo_tabla(n: usize, metros: &str) -> String {
    format!("Tabla {n} · {metros} m")
}

// --- Instrucciones de armado (panel Armado) ---

pub const PESTANA_ARMADO: &str = "Armado";
pub const ARMADO_AYUDA: &str = "Pasos de las instrucciones de armado. Elegí piezas en el visor y armá los pasos; los herrajes salen solos de las uniones que se completan en cada paso.";
pub const ARMADO_NUEVO: &str = "Paso nuevo con lo elegido";
pub const ARMADO_NUEVO_AYUDA: &str = "Crea un paso, después del que estás mirando, con las piezas elegidas (si estaban en otro paso, se mudan).";
pub const ARMADO_SIN_SELECCION: &str = "Elegí primero las piezas del paso.";
pub const ARMADO_EXPORTAR: &str = "Exportar PDF…";
pub const ARMADO_ELEGIR_SUELTAS: &str = "Elegirlas";
pub const ARMADO_VACIO: &str = "Todavía no hay pasos.";
pub const ARMADO_TEXTO_PISTA: &str = "Qué hay que hacer en este paso";
pub const ARMADO_AGREGAR: &str = "Agregar lo elegido";
pub const ARMADO_AGREGAR_AYUDA: &str =
    "Suma las piezas elegidas a este paso (si estaban en otro, se mudan).";
pub const ARMADO_QUITAR: &str = "Quitar lo elegido";
pub const ARMADO_SUBIR: &str = "Subir el paso";
pub const ARMADO_BAJAR: &str = "Bajar el paso";
pub const ARMADO_BORRAR: &str = "Borrar el paso";
pub const ARMADO_PIEZAS: &str = "Piezas";
pub const ARMADO_SIN_PIEZAS: &str = "Este paso no tiene piezas.";
pub const ARMADO_UNIONES: &str = "Uniones y herrajes";
pub const ARMADO_PIE: &str =
    "Imagen orientativa: lo nuevo, en línea gruesa y separado; lo armado antes, en línea fina.";
pub const ACCION_ARMADO: &str = "Cambiar las instrucciones de armado";
pub const EXPORTAR_ARMADO_PDF: &str = "Instrucciones de armado (PDF)…";
pub const EXPORTAR_TITULO_ARMADO: &str = "Guardar las instrucciones de armado";
pub const EXPORTAR_ARCHIVO_ARMADO: &str = "armado";
pub const EXPORTAR_SIN_PASOS: &str =
    "Todavía no hay pasos de armado: armalos en el panel Armado (Ver → Paneles).";

pub fn armado_sin_paso(n: usize) -> String {
    if n == 1 {
        "1 pieza todavía no está en ningún paso.".to_owned()
    } else {
        format!("{n} piezas todavía no están en ningún paso.")
    }
}

pub fn armado_resumen(n: usize, piezas: usize, texto: &str) -> String {
    let texto: String = texto.chars().take(40).collect();
    format!("{n}. ({piezas}) {texto}")
}

pub fn armado_titulo_paso(n: usize, total: usize) -> String {
    format!("Paso {n} de {total}")
}

pub fn armado_union(union: &str, a: &str, b: &str) -> String {
    format!("{union}: {a} con {b}")
}

pub fn exportadas_instrucciones(pasos: usize, ruta: &str) -> String {
    if pasos == 1 {
        format!("Instrucciones de armado (1 paso) guardadas en {ruta}.")
    } else {
        format!("Instrucciones de armado ({pasos} pasos) guardadas en {ruta}.")
    }
}

// --- Historial de versiones ---

pub const ARCHIVO_VERSIONES: &str = "Historial de versiones…";
pub const VERSIONES_TITULO: &str = "Historial de versiones";
pub const VERSIONES_AYUDA: &str = "Guardá una versión con un comentario para volver a ella cuando quieras. Además, cada vez que guardás el proyecto queda una versión automática (se conservan las últimas 10). Las versiones viajan dentro del archivo.";
pub const VERSIONES_PISTA: &str = "Comentario (por ejemplo: «antes de cambiar las puertas»)";
pub const VERSIONES_GUARDAR: &str = "Guardar versión";
pub const VERSIONES_VACIO: &str = "Todavía no hay versiones: se crean al guardar el proyecto.";
pub const VERSIONES_RESTAURAR: &str = "Restaurar";
pub const VERSION_AUTOMATICA: &str = "Automática (al guardar)";
pub const VERSION_SIN_COMENTARIO: &str = "Sin comentario";
pub const ERROR_VERSION: &str = "No se pudo guardar o restaurar la versión";

pub fn version_piezas(n: usize) -> String {
    if n == 1 {
        "1 pieza".to_owned()
    } else {
        format!("{n} piezas")
    }
}

pub fn version_antes_de_restaurar(n: u32) -> String {
    format!("Antes de restaurar la versión {n}")
}

pub fn version_confirmar(n: u32) -> String {
    format!(
        "¿Restaurar la versión {n}? Lo de ahora queda guardado como versión, pero no se puede deshacer con Ctrl+Z."
    )
}

pub fn version_restaurada(n: u32) -> String {
    format!("Se restauró la versión {n}. Guardá el proyecto para que quede así.")
}

// --- Paquete enriquecido ---

pub const EXPORTAR_PAQUETE: &str = "Entrega (ZIP con todos los documentos)…";
pub const EXPORTAR_PAQUETE_AYUDA: &str = "Guarda un ZIP con una carpeta con los documentos del proyecto: despiece y compras, planos, cortes, instrucciones de armado, resultados de simulación y el proyecto .garlopa para abrirlo en la app. Para entregar a un profe o compartir.";
pub const EXPORTAR_TITULO_PAQUETE: &str = "Guardar la entrega";
pub const FILTRO_ZIP: &str = "Archivo ZIP";
pub const EXPORTAR_ARCHIVO_PAQUETE: &str = "entrega";
pub const PAQUETE_SIMULANDO: &str =
    "La simulación todavía se está calculando. Esperá unos segundos y volvé a exportar la entrega.";
pub const PAQUETE_FLEXION: &str = "Flexión de las piezas cargadas";
pub const PAQUETE_VUELCO: &str = "Vuelco";
pub const PAQUETE_UNIONES: &str = "Resistencia de las uniones";
pub const PAQUETE_CHOQUES: &str = "Choques al abrir puertas y cajones";
pub const PAQUETE_PIEZA: &str = "Pieza";
pub const PAQUETE_ESTADO: &str = "Estado";
pub const PAQUETE_UNION: &str = "Unión";
pub const PAQUETE_DETALLE: &str = "Qué sostiene y cuánto aguanta";
pub const PAQUETE_DATO: &str = "Dato";
pub const PAQUETE_VALOR: &str = "Valor";
pub const PAQUETE_QUE_CHOCA: &str = "Qué choca y cuándo";
pub const PAQUETE_SIN_CARGAS: &str = "No hay cargas en el modelo.";
pub const PAQUETE_SIN_UNIONES: &str = "Ninguna unión sostiene carga.";

pub fn paquete_titulo_simulacion(proyecto: &str) -> String {
    format!("Resultados de simulación: {proyecto}")
}

pub fn carpeta_entrega(proyecto: &str) -> String {
    format!("{proyecto} - entrega")
}

pub fn exportado_paquete(documentos: &[String], ruta: &str) -> String {
    format!(
        "Entrega guardada en {ruta}, con {} archivos: {}.",
        documentos.len(),
        documentos.join(", ")
    )
}

// --- Referencias importadas (OBJ, STL) ---

pub const ARCHIVO_REFERENCIAS: &str = "Referencias para calcar (OBJ, STL)…";
pub const REFERENCIAS_TITULO: &str = "Referencias para calcar";
pub const REFERENCIAS_AYUDA: &str = "Importá un modelo OBJ o STL (de SketchUp, Blender, Thingiverse…) para dibujar encima: se ve en el visor y los snaps se pegan a sus vértices, pero no se edita ni cuenta para el despiece, los planos ni la simulación. Viaja dentro del proyecto.";
pub const REFERENCIAS_TITULO_IMPORTAR: &str = "Importar una referencia";
pub const REFERENCIAS_FILTRO: &str = "Modelo OBJ o STL";
pub const REFERENCIAS_IMPORTAR: &str = "Importar un OBJ o STL…";
pub const REFERENCIAS_UNIDADES: &str = "El archivo está en:";
pub const UNIDAD_ARCHIVO_MM: &str = "mm";
pub const UNIDAD_ARCHIVO_CM: &str = "cm";
pub const UNIDAD_ARCHIVO_M: &str = "metros";
pub const UNIDAD_ARCHIVO_PULGADA: &str = "pulgadas";
pub const REFERENCIAS_Y_ARRIBA: &str = "Tiene la Y hacia arriba";
pub const REFERENCIAS_Y_ARRIBA_AYUDA: &str = "Blender, Fusion y la mayoría de los OBJ ponen la altura en Y; Garlopa (como SketchUp) la pone en Z. Si el modelo queda acostado, cambiá esta opción.";
pub const REFERENCIAS_AGREGAR: &str = "Agregar al proyecto";
pub const REFERENCIAS_VACIO: &str = "El proyecto no tiene referencias.";
pub const REFERENCIAS_VER: &str = "Verla en el visor";
pub const REFERENCIAS_POSICION: &str = "Esquina:";
pub const REFERENCIAS_QUITAR: &str = "Quitar";
pub const ACCION_REFERENCIA: &str = "Cambiar las referencias";

pub fn referencia_triangulos(n: usize) -> String {
    format!("{n} triángulos")
}

pub fn referencia_medidas(m: [f64; 3]) -> String {
    format!(
        "Queda de {} × {} × {} mm (largo × ancho × alto).",
        m[0].round(),
        m[1].round(),
        m[2].round()
    )
}

pub fn referencia_agregada(nombre: &str) -> String {
    format!("«{nombre}» se agregó como referencia, a la derecha de lo que ya hay.")
}

pub fn error_importar(nombre: &str, e: &str) -> String {
    format!("No se pudo importar «{nombre}»: {e}.")
}

// --- Actualizaciones ---
pub const AYUDA_BUSCAR_ACTUALIZACIONES: &str = "Buscar actualizaciones";
pub const PREF_BUSCAR_ACTUALIZACIONES: &str = "Avisar al abrir si hay una versión nueva";
pub const PREF_BUSCAR_ACTUALIZACIONES_AYUDA: &str = "Al abrir, Garlopa se fija en internet (en GitHub) si hay una versión nueva. Sin conexión no pasa nada. También se puede buscar desde Ayuda → Buscar actualizaciones.";
pub const ACTUALIZAR_TITULO: &str = "Hay una versión nueva";
pub const ACTUALIZAR_BUSCANDO: &str = "Buscando actualizaciones…";
pub const ACTUALIZAR_AL_DIA: &str = "Tenés la última versión.";
pub const ACTUALIZAR_CAMBIOS: &str = "Qué cambió";
pub const ACTUALIZAR_ARREGLOS: &str = "Qué se arregló";
pub const ACTUALIZAR_AHORA: &str = "Actualizar ahora";
pub const ACTUALIZAR_AHORA_AYUDA: &str = "Baja la versión nueva, verifica que llegó entera y la instala. Garlopa se cierra y vuelve a abrirse sola.";
pub const ACTUALIZAR_BAJAR_DEB: &str = "Bajar el .deb";
pub const ACTUALIZAR_PAGINA: &str = "Abrir la página de descarga";
pub const ACTUALIZAR_MAS_TARDE: &str = "Más tarde";
pub const ACTUALIZAR_SALTEAR: &str = "No avisar de esta versión";
pub const ACTUALIZAR_SALTEAR_AYUDA: &str = "No vuelve a avisar de esta versión al abrir. Igual se puede instalar desde Ayuda → Buscar actualizaciones.";
pub const ACTUALIZAR_GUARDAR_ANTES: &str =
    "Guardá el proyecto antes de actualizar: Garlopa se va a cerrar.";
pub const ACTUALIZAR_BAJANDO: &str = "Bajando la versión nueva…";
pub const ACTUALIZAR_INSTALANDO: &str =
    "Instalando: Garlopa se cierra y vuelve a abrirse sola cuando termine.";
pub const ACTUALIZAR_DEB_LISTO: &str = "Se bajó el instalador. Para instalarlo, abrí una terminal y escribí el comando de abajo (pide la contraseña de administrador), o abrilo con doble clic desde la carpeta.";
pub const ACTUALIZAR_COPIAR_COMANDO: &str = "Copiar el comando";
pub const ACTUALIZAR_MANUAL: &str = "Esta copia de Garlopa no se instaló con el instalador, así que no se puede actualizar sola: bajá la versión nueva desde la página.";
pub const ACTUALIZAR_SIN_ARCHIVO: &str =
    "Esta versión no trae instalador para este sistema: bajala desde la página.";
pub const ACTUALIZAR_CANCELADA: &str = "Se canceló la descarga.";
pub const ACTUALIZAR_ERROR_RED: &str =
    "No se pudo conectar con GitHub. Revisá la conexión a internet";
pub const ACTUALIZAR_ERROR_TIEMPO: &str =
    "GitHub tardó demasiado en responder. Probá de nuevo más tarde.";
pub const ACTUALIZAR_ERROR_SIN_PUBLICAR: &str = "Todavía no hay versiones publicadas.";
pub const ACTUALIZAR_ERROR_DATOS: &str =
    "Los datos de la versión nueva están mal armados. Bajala desde la página.";
pub const ACTUALIZAR_ERROR_VERIFICAR: &str = "El instalador no llegó entero o no es el publicado (no coincide su verificación). No se instaló nada: probá de nuevo.";
pub const ACTUALIZAR_ERROR_DISCO: &str = "No se pudo guardar el instalador en el disco";
pub const ACTUALIZAR_ERROR_INSTALAR: &str = "No se pudo abrir el instalador";
pub const ACTUALIZAR_ERROR_INTERNO: &str = "La búsqueda se cortó sin terminar. Probá de nuevo.";

pub fn actualizar_versiones(nueva: &str, actual: &str) -> String {
    format!("Garlopa {nueva} ya está disponible. Tenés la {actual}.")
}

pub fn actualizar_publicada(fecha: &str) -> String {
    format!("Publicada el {fecha}.")
}

pub fn actualizar_bajado(bajado: f32, total: f32) -> String {
    format!("{bajado:.1} de {total:.1} MB")
}

pub fn actualizar_deb_en(ruta: &str) -> String {
    format!("Quedó en: {ruta}")
}

pub fn actualizar_error(e: &str) -> String {
    format!("No se pudo actualizar: {e}")
}

// --- Render con Blender ---
pub const VER_RENDER_BLENDER: &str = "Render con Blender (Cycles)…";
pub const VER_RENDER_BLENDER_AYUDA: &str = "Una imagen fotorrealista del mueble, con el Blender que tengas instalado. Para PCs con buena placa de video.";
pub const EXPORTAR_BLENDER: &str = "Escena para Blender…";
pub const EXPORTAR_BLENDER_AYUDA: &str = "Una carpeta con la escena y un script que la arma en Blender (con la madera, la luz y la cámara del visor), para retocarla o renderizarla en otra PC.";
pub const EXPORTAR_TITULO_CARPETA_BLENDER: &str = "Elegí dónde guardar la escena para Blender";
pub const RENDER_TITULO: &str = "Render con Blender (Cycles)";
pub const RENDER_EXPLICACION: &str = "Blender arma la escena con la madera de cada pieza y la renderiza con Cycles, en segundo plano. Con placa de video tarda segundos; solo con el procesador, unos minutos.";
pub const RENDER_SIN_BLENDER: &str = "No se encontró Blender en esta PC. Es gratis: bajalo de blender.org (anda la 3.6 o más nueva) y volvé a buscarlo. En Ubuntu también: sudo snap install blender --classic.";
pub const RENDER_BAJAR_BLENDER: &str = "Ir a blender.org";
pub const RENDER_BUSCAR_OTRA_VEZ: &str = "Buscar de nuevo";
pub const RENDER_TAMANO: &str = "Tamaño";
pub const RENDER_TAMANO_HD: &str = "1280 × 720 (HD)";
pub const RENDER_TAMANO_FULL_HD: &str = "1920 × 1080 (Full HD)";
pub const RENDER_TAMANO_CUADRADA: &str = "1080 × 1080 (cuadrada)";
pub const RENDER_TAMANO_4K: &str = "3840 × 2160 (4K)";
pub const RENDER_CALIDAD: &str = "Calidad";
pub const RENDER_CALIDAD_BORRADOR: &str = "Borrador";
pub const RENDER_CALIDAD_NORMAL: &str = "Normal";
pub const RENDER_CALIDAD_ALTA: &str = "Alta";
pub const RENDER_CALIDAD_AYUDA: &str =
    "Cuántas muestras calcula Cycles por píxel (32, 128 o 512): más, menos granulado y más lento.";
pub const RENDER_FONDO: &str = "Fondo";
pub const RENDER_FONDO_BLANCO: &str = "Blanco";
pub const RENDER_FONDO_GRIS: &str = "Gris";
pub const RENDER_FONDO_TRANSPARENTE: &str = "Transparente";
pub const RENDER_CAMARA: &str =
    "Se usa la cámara del visor tal como está ahora: acomodala antes de renderizar.";
pub const RENDER_RENDERIZAR: &str = "Renderizar";
pub const RENDER_EXPORTAR: &str = "Exportar para Blender…";
pub const RENDER_EXPORTAR_AYUDA: &str = EXPORTAR_BLENDER_AYUDA;
pub const RENDER_TRABAJANDO: &str = "Renderizando con Blender…";
pub const RENDER_PREPARANDO: &str = "Preparando la escena…";
pub const RENDER_CON_PROCESADOR: &str =
    "Con el procesador (no se encontró una placa de video que Cycles pueda usar).";
pub const RENDER_GUARDAR: &str = "Guardar imagen…";
pub const RENDER_OTRA_VEZ: &str = "Cambiar opciones";
pub const RENDER_VOLVER: &str = "Volver";
pub const RENDER_DETALLE: &str = "Lo que dijo Blender";
pub const RENDER_CANCELADO: &str = "Se canceló el render.";
pub const RENDER_ERROR_ESCENA: &str = "No se pudo preparar la escena";
pub const RENDER_ERROR_ABRIR: &str = "No se pudo abrir Blender";
pub const RENDER_ERROR_BLENDER: &str = "Blender terminó con un error. Mirá abajo lo que dijo, o probá con «Exportar para Blender» y abrila a mano";
pub const RENDER_ERROR_IMAGEN: &str = "No se pudo leer la imagen que hizo Blender";
pub const RENDER_ERROR_GUARDAR: &str = "No se pudo guardar la imagen";
pub const FILTRO_PNG: &str = "Imagen PNG";

pub fn render_blender_en(ruta: &str) -> String {
    format!("Blender: {ruta}")
}

pub fn render_con_placa(placa: &str) -> String {
    format!("Con la placa de video ({placa}).")
}

pub fn render_tiempo(segundos: u64) -> String {
    format!("Lleva {}:{:02}.", segundos / 60, segundos % 60)
}

pub fn render_listo(segundos: u64) -> String {
    format!(
        "Listo en {}:{:02}. La imagen es orientativa: la madera real varía.",
        segundos / 60,
        segundos % 60
    )
}
