//! Todos los textos de la interfaz, en un único lugar.
//!
//! Nada de cadenas visibles sueltas en el resto del código: así, el día que se traduzca la
//! app, alcanza con reemplazar este módulo (o cargarlo desde un archivo).

pub const NOMBRE_APP: &str = "Garlopa";
pub const TITULO_VENTANA: &str = "Garlopa: diseño de muebles";

// --- Menús ---
pub const MENU_ARCHIVO: &str = "Archivo";
pub const MENU_EDITAR: &str = "Editar";
pub const MENU_VER: &str = "Ver";
pub const MENU_AYUDA: &str = "Ayuda";

pub const ARCHIVO_NUEVO: &str = "Nuevo";
pub const ARCHIVO_ABRIR: &str = "Abrir…";
pub const ARCHIVO_GUARDAR: &str = "Guardar";
pub const ARCHIVO_GUARDAR_COMO: &str = "Guardar como…";
pub const ARCHIVO_SALIR: &str = "Salir";

pub const EDITAR_DESHACER: &str = "Deshacer";
pub const EDITAR_REHACER: &str = "Rehacer";

pub const VER_TEMA: &str = "Tema";
pub const VER_VISTAS: &str = "Vistas";
pub const VER_PERSPECTIVA: &str = "Perspectiva";
pub const VER_ZOOM_TODO: &str = "Zoom a todo";
pub const VER_RENDIMIENTO: &str = "Rendimiento";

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
pub const REND_RESOLUCION: &str = "Resolución del visor";
pub const REND_ANTIALIASING: &str = "Antialiasing";
pub const REND_PLACA: &str = "Placa de video";
pub const REND_BACKEND: &str = "Backend";

// --- Temas ---
pub const TEMA_OSCURO: &str = "Oscuro";
pub const TEMA_CLARO_SKETCHUP: &str = "Claro (tipo SketchUp)";

pub const AYUDA_ACERCA_DE: &str = "Acerca de Garlopa";

// --- Atajos que se muestran en los menús ---
pub const ATAJO_NUEVO: &str = "Ctrl+N";
pub const ATAJO_ABRIR: &str = "Ctrl+O";
pub const ATAJO_GUARDAR: &str = "Ctrl+S";
pub const ATAJO_DESHACER: &str = "Ctrl+Z";
pub const ATAJO_REHACER: &str = "Ctrl+Y";
pub const ATAJO_ZOOM_TODO: &str = "Shift+Z";
pub const ATAJO_RENDIMIENTO: &str = "F12";

// --- Pestañas ---
pub const PESTANA_VISOR: &str = "Visor 3D";
pub const PESTANA_PROPIEDADES: &str = "Propiedades";
pub const PESTANA_ARBOL: &str = "Árbol de piezas";
pub const PESTANA_MATERIALES: &str = "Materiales";

pub const PROPIEDADES_VACIO: &str = "Seleccioná una pieza para ver y editar sus propiedades.";
pub const ARBOL_VACIO: &str = "Todavía no hay piezas en el proyecto.";
pub const MATERIALES_VACIO: &str = "El catálogo de maderas y tableros llega en la Fase 1.";

// --- Barra de herramientas ---
pub const HERRAMIENTAS_VISTAS: &str = "Vistas:";

// --- Barra de estado ---
pub const ESTADO_HERRAMIENTA: &str = "Herramienta:";
pub const HERRAMIENTA_NINGUNA: &str = "ninguna";
pub const ESTADO_INSTRUCCION_INICIAL: &str = "Bienvenido a Garlopa.";
pub const ESTADO_MEDIDAS: &str = "Medidas:";

// --- Acerca de ---
pub const ACERCA_DE_DESCRIPCION: &str = "App gratuita y de código abierto para diseñar muebles de carpintería, pensada para escuelas técnicas.";
pub const ACERCA_DE_VERSION: &str = "Versión";
pub const BOTON_CERRAR: &str = "Cerrar";

// --- Errores ---
pub const ERROR_ARRANQUE: &str = "Garlopa no pudo arrancar.";
pub const ERROR_ARRANQUE_AYUDA: &str = "Puede ser un problema con la placa de video o sus controladores. \
Probá actualizar los controladores de video. Si sigue fallando, abrí Garlopa con la variable \
WGPU_BACKEND=gl para usar el modo de compatibilidad.";
pub const ERROR_DETALLE: &str = "Detalle técnico:";
pub const ERROR_VISOR_SIN_GPU: &str = "No se pudo usar la placa de video para el visor 3D.";
